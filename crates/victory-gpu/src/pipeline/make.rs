//! Host pipelines are made by workers, not by the title thread that first
//! records a draw with them. Translating a shader and the host driver's
//! compile take from milliseconds to seconds each (structurisation of the
//! biggest compute programs ~0.4 s, some driver compiles 3.4 s), and
//! the title's first world frame wants over 1,200 new pipelines: made
//! on its recording threads, that frame took more than 30 s and the
//! title's GPU watchdog ended the run (decision 0007, "Pipelines made off
//! the title's threads").
//!
//! A first use queues the pipeline and waits for it within a budget per
//! frame, so the cheap ones (menus, one-off passes such as a colour-grading
//! bake) are there at once as before; past the budget a draw or dispatch
//! whose pipeline is not ready is dropped, as an untranslated one is.
//!
//! The default budget is half a second per title frame. A pass the title
//! runs only once and whose pipeline takes longer is lost. Passes over the
//! screen (no vertex input, no depth) have workers and a longer budget of
//! their own ([`screen_budget`]): the title fills its lighting tables with
//! such draws once, at the world's first frame, and behind a world's worth of
//! pipelines they were dropped; that run had no lamps and no diffuse light to
//! its end (run textures-d2, the first after a new translation; upstream
//! 18e57db8 found the same).

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::Shader;
use super::host::{GraphicsState, HostPipeline};

/// One-time bake / LUT pixel shaders (ported from larp `draw.rs` LARP12 / #335):
/// if dropped once, character skin, decoration blends, or environment BRDF /
/// hair LUT targets stay zeroed for the rest of the session. Always treated as
/// [`Pending::lasting`] so they wait in full rather than timing out on the
/// non-lasting graphics budget.
pub(crate) const BAKE_PIXEL_SHADERS: [&str; 12] = [
    // PS_BakeDecorations_*
    "c0a7fe77b1862e10",
    "0d1575a396dfe513",
    "b7cfd8dda91ebb6b",
    "280967ad158cee0b",
    // PS_DecorationBlend_*
    "fcee612943c008e0",
    "d126bcae5d5d8d26",
    // One-time env BRDF / area light / hair phase LUT integration passes
    "a467d848ace5810d",
    "8992ac65c3b6b5eb",
    "f9b6e2728e0628b0",
    "1b86ffadd1d70850",
    "8919e24c5ce2816a",
    "2a0d503ba0532798",
];

/// What a host pipeline is made from, and the host pipeline once made.
pub(crate) struct Pending {
    shaders: Vec<Arc<Shader>>,
    pub(crate) graphics: Option<Box<GraphicsState>>,
    queue_state: AtomicU8,
    /// Taken by a worker from [`Queue::slow`].
    was_slow: AtomicBool,
    /// Part of the boot-time used-set preparation batch (`super::prep`).
    in_prep: AtomicBool,
    /// Counted in [`WANTED`]: a draw or dispatch asked for it before it was made.
    wanted: AtomicBool,
    made: OnceLock<Option<HostPipeline>>,
    /// What identifies it across runs (shader containers and state), and
    /// whether a draw or dispatch has requested it yet.
    key: String,
    used: AtomicBool,
    /// A pass over the screen ([`GraphicsState::screen_pass`]).
    screen: bool,
    /// One of the title's culling programs ([`Pending::culls`]).
    culls: OnceLock<bool>,
}

// SAFETY: D3D12 objects are free-threaded; the graphics state (whose input
// elements point into its own names) is only read after creation.
unsafe impl Send for Pending {}
// SAFETY: as above.
unsafe impl Sync for Pending {}

impl Pending {
    pub(crate) fn new(shaders: Vec<Arc<Shader>>, graphics: Option<Box<GraphicsState>>) -> Pending {
        let mut key = blake3::Hasher::new();
        for s in &shaders {
            key.update(s.stage.as_bytes());
            key.update(s.hash.as_bytes());
        }
        key.update(graphics.as_ref().map(|g| g.describe()).unwrap_or_default().as_bytes());
        Pending {
            screen: graphics.as_ref().is_some_and(|g| g.screen_pass()),
            shaders,
            graphics,
            queue_state: AtomicU8::new(NOT_QUEUED),
            was_slow: AtomicBool::new(false),
            in_prep: AtomicBool::new(false),
            wanted: AtomicBool::new(false),
            made: OnceLock::new(),
            key: key.finalize().to_hex()[..32].to_owned(),
            used: AtomicBool::new(false),
            culls: OnceLock::new(),
        }
    }

    /// One of the title's culling programs (`CS_Tree_/Prop_/Grass_/Slod_BatchCull`,
    /// `CS_BatchCullMeshlets`, the depth pyramid and the counts' resets, by the
    /// names in their containers): a dropped one leaves stale counts and trees
    /// and objects go (MiniXS `LARP_CULL_FIRST`). Always waited for in full.
    pub(crate) fn culls(&self) -> bool {
        *self.culls.get_or_init(|| {
            const NAMES: [&[u8]; 6] = [b"BatchCull", b"CullMeshlets", b"DepthPyramid", b"HiZ", b"Hzb", b"ResetCount"];
            self.shaders
                .iter()
                .any(|s| NAMES.iter().any(|n| s.container.windows(n.len()).any(|w| w == *n)))
        })
    }

    /// Whether this is a compute pipeline.
    pub(crate) fn computes(&self) -> bool {
        matches!(self.shaders.as_slice(), [only] if only.stage == "compute")
    }

    /// Whether dropping this pipeline's draw or dispatch would lose state
    /// persisted across passes/frames (all compute pipelines, screen passes,
    /// indirect-light/probe shaders, and the 12 one-time [`BAKE_PIXEL_SHADERS`]).
    pub(crate) fn lasting(&self) -> bool {
        self.computes()
            || self.screen
            || self.shaders.iter().any(|s| {
                BAKE_PIXEL_SHADERS.contains(&s.hash.as_str())
                    || s.ambient.is_some()
                    || s.probe.is_some()
            })
    }

    pub(super) fn key(&self) -> &str {
        &self.key
    }

    fn make(&self) {
        // Not through `OnceLock::get_or_init`: a worker the driver's compiler
        // crashed under stays inside the call for good (see [`guard_start`]),
        // and anyone else asking would wait for it forever.
        if self.made.get().is_none() {
            let made = if is_bad_key(&self.key) {
                SKIPPED_BAD.fetch_add(1, Ordering::Relaxed);
                tracing::warn!(key = self.key, shaders = ?self.shaders, "not made: the driver's compiler crashed on it before");
                None
            } else {
                let _building = crate::timeline::span("pipeline: build a host pipeline");
                let began = Instant::now();
                let made = HostPipeline::new(&self.shaders, self.graphics.as_deref());
                super::library::note_time(&self.key, began.elapsed().as_millis() as u64);
                made
            };
            let _ = self.made.set(made);
        }
        wanted_done(self);
        let (lock, done) = &DONE;
        let _held = lock.lock().unwrap_or_else(|e| e.into_inner());
        done.notify_all();
    }
}

/// Pipelines not made for being on the list of those the driver's compiler
/// crashes on.
static SKIPPED_BAD: AtomicU64 = AtomicU64::new(0);

/// The keys of the pipelines the driver's compiler crashed on
/// (`warm-bad.txt` beside the pipeline library, one key to a line, then
/// anything; `#` begins a comment), loaded on first use. `VICTORY_WARM_BAD=0`
/// leaves the file unread.
static BAD_KEYS: Mutex<Option<std::collections::HashSet<String>>> = Mutex::new(None);

fn bad_keys<R>(f: impl FnOnce(&mut std::collections::HashSet<String>) -> R) -> R {
    let mut keys = BAD_KEYS.lock().unwrap_or_else(|e| e.into_inner());
    let keys = keys.get_or_insert_with(|| {
        if std::env::var_os("VICTORY_WARM_BAD").is_some_and(|v| v == "0") {
            return Default::default();
        }
        let listed = super::library::folder()
            .and_then(|d| std::fs::read_to_string(d.join("warm-bad.txt")).ok())
            .unwrap_or_default();
        // v0.3.3.1 (12-08): `victory warm` writes "<key> hung for N s" when a
        // compile outlasts its timeout on a busy machine. That is a slow
        // compile, not a crash: CS_ScreenProbes_ActivateRays (39f0e9aeb156a61c)
        // takes 2-3 min on Polaris, Prepare marked it, and the runs then left
        // it out for good (dark rooms, black faces in v0.3.3). Only real
        // crashes keep a pipeline out; a slow one is made in the background.
        listed
            .lines()
            .filter(|l| !l.trim_start().starts_with('#') && !l.contains(" hung for "))
            .filter_map(|l| l.split_whitespace().next())
            .map(str::to_owned)
            .collect()
    });
    f(keys)
}

fn is_bad_key(key: &str) -> bool {
    bad_keys(|keys| keys.contains(key))
}

/// Whether the driver's compiler crashes are caught
/// (`VICTORY_COMPILER_GUARD=0`: not).
fn guard_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_COMPILER_GUARD").is_none_or(|v| v != "0"))
}

/// Worker threads that can be told apart by the guard, over the run.
const MAX_SLOTS: usize = 128;
/// Per worker slot: its compile crashed (set in the handler), where.
static CRASHED: [AtomicBool; MAX_SLOTS] = [const { AtomicBool::new(false) }; MAX_SLOTS];
static FAULT_ADDR: [AtomicU64; MAX_SLOTS] = [const { AtomicU64::new(0) }; MAX_SLOTS];
static FAULT_RIP: [AtomicU64; MAX_SLOTS] = [const { AtomicU64::new(0) }; MAX_SLOTS];
static NEXT_SLOT: AtomicUsize = AtomicUsize::new(0);
/// The event the handler signals (a Win32 handle).
static CRASH_EVENT: AtomicUsize = AtomicUsize::new(0);
/// What each slot's worker is making, and whether it takes passes over the
/// screen alone. Never locked by the handler.
static ACTIVE_JOBS: Mutex<Vec<Option<(Arc<Pending>, bool)>>> = Mutex::new(Vec::new());

thread_local! {
    /// This worker's slot (`usize::MAX`: none).
    static WORKER_SLOT: std::cell::Cell<usize> = const { std::cell::Cell::new(usize::MAX) };
    /// Whether this thread is inside the compile of a pipeline.
    static COMPILING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A worker's compile of `p`: noted for the guard while it lasts.
struct Compile {
    slot: usize,
}

impl Compile {
    fn begin(slot: usize, p: &Arc<Pending>, screens_only: bool) -> Compile {
        if slot < MAX_SLOTS && guard_on() {
            let mut jobs = ACTIVE_JOBS.lock().unwrap_or_else(|e| e.into_inner());
            if jobs.len() < MAX_SLOTS {
                jobs.resize(MAX_SLOTS, None);
            }
            jobs[slot] = Some((p.clone(), screens_only));
            COMPILING.set(true);
        }
        Compile { slot }
    }
}

impl Drop for Compile {
    fn drop(&mut self) {
        if COMPILING.replace(false) && self.slot < MAX_SLOTS {
            let mut jobs = ACTIVE_JOBS.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(job) = jobs.get_mut(self.slot) {
                *job = None;
            }
        }
    }
}

/// Installs the handler for the driver's compiler crashing (AMD's does on an
/// RX 9070 XT, and not on the same pipelines in every run: an access of the
/// first pages in `amdxc64.dll`) and the thread that deals with what it
/// left. The handler does the least there is: it notes where, signals, and
/// leaves the worker asleep for good. No allocation, no lock, no file: the
/// crash may have been under any of them. The watcher puts the pipeline on
/// the list of those left out (`warm-bad.txt`), says it is not made, gives
/// the worker's place in the counts back and starts another worker.
fn guard_start() {
    use windows_sys::Win32::System::Diagnostics::Debug::AddVectoredExceptionHandler;
    use windows_sys::Win32::System::Threading::CreateEventW;
    static ONCE: std::sync::Once = std::sync::Once::new();
    if !guard_on() {
        return;
    }
    ONCE.call_once(|| {
        // SAFETY: an unnamed auto-reset event, no security attributes.
        let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) };
        if event.is_null() {
            tracing::warn!("no event for the driver's compiler crashes: they are not caught");
            return;
        }
        CRASH_EVENT.store(event as usize, Ordering::Release);
        let spawned = std::thread::Builder::new().name("victory-pipeline-watch".into()).spawn(watch);
        if let Err(e) = spawned {
            tracing::warn!(error = %e, "no thread for the driver's compiler crashes: they are not caught");
            return;
        }
        // SAFETY: a handler that lives as long as the process.
        unsafe {
            AddVectoredExceptionHandler(1, Some(compiler_crashed));
        }
        tracing::info!("the driver's compiler crashing on a worker is caught (VICTORY_COMPILER_GUARD=0: not)");
    });
}

/// The handler: a worker inside a compile read or wrote one of the first
/// pages. See [`guard_start`].
unsafe extern "system" fn compiler_crashed(
    info: *mut windows_sys::Win32::System::Diagnostics::Debug::EXCEPTION_POINTERS,
) -> i32 {
    use windows_sys::Win32::System::Threading::{SetEvent, Sleep};
    const ACCESS_VIOLATION: i32 = 0xc000_0005_u32 as i32;
    const CONTINUE_SEARCH: i32 = 0;
    // SAFETY: the system passes a live record.
    let record = unsafe { &*(*info).ExceptionRecord };
    if record.ExceptionCode != ACCESS_VIOLATION || record.NumberParameters < 2 || record.ExceptionInformation[1] >= 0x10000 {
        return CONTINUE_SEARCH;
    }
    if !COMPILING.try_with(|c| c.get()).unwrap_or(false) {
        return CONTINUE_SEARCH;
    }
    let slot = WORKER_SLOT.try_with(|s| s.get()).unwrap_or(usize::MAX);
    if slot >= MAX_SLOTS {
        return CONTINUE_SEARCH;
    }
    let _ = COMPILING.try_with(|c| c.set(false));
    FAULT_ADDR[slot].store(record.ExceptionInformation[1] as u64, Ordering::Relaxed);
    #[cfg(target_arch = "x86_64")]
    // SAFETY: the system passes a live context.
    FAULT_RIP[slot].store(unsafe { (*(*info).ContextRecord).Rip }, Ordering::Relaxed);
    CRASHED[slot].store(true, Ordering::Release);
    let event = CRASH_EVENT.load(Ordering::Acquire);
    if event != 0 {
        // SAFETY: the event lives as long as the process.
        unsafe { SetEvent(event as windows_sys::Win32::Foundation::HANDLE) };
    }
    loop {
        // SAFETY: a plain sleep.
        unsafe { Sleep(u32::MAX - 1) };
    }
}

/// The thread that deals with the workers the compiler crashed under.
fn watch() {
    use windows_sys::Win32::System::Threading::{INFINITE, WaitForSingleObject};
    loop {
        let event = CRASH_EVENT.load(Ordering::Acquire);
        // SAFETY: the event lives as long as the process.
        unsafe { WaitForSingleObject(event as windows_sys::Win32::Foundation::HANDLE, INFINITE) };
        for slot in 0..MAX_SLOTS {
            if CRASHED[slot].swap(false, Ordering::AcqRel) {
                lost(slot);
            }
        }
    }
}

/// The worker at `slot` is gone with the pipeline it was making.
fn lost(slot: usize) {
    let job = {
        let mut jobs = ACTIVE_JOBS.lock().unwrap_or_else(|e| e.into_inner());
        jobs.get_mut(slot).and_then(Option::take)
    };
    let Some((p, screens_only)) = job else {
        return;
    };
    tracing::error!(
        key = p.key,
        shaders = ?p.shaders,
        rip = format_args!("{:#x}", FAULT_RIP[slot].load(Ordering::Relaxed)),
        address = format_args!("{:#x}", FAULT_ADDR[slot].load(Ordering::Relaxed)),
        "the driver's compiler crashed making a pipeline: it is left out, the worker is replaced"
    );
    let known = bad_keys(|keys| !keys.insert(p.key.clone()));
    if !known && let Some(dir) = super::library::folder() {
        use std::io::Write;
        let file = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("warm-bad.txt"));
        if let Ok(mut f) = file {
            let _ = writeln!(f, "{} ended the compiler in a run: {:?}", p.key, p.shaders);
        }
    }
    let _ = p.made.set(None);
    finish_prep(&p);
    wanted_done(&p);
    if p.was_slow.swap(false, Ordering::Relaxed) {
        let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        queue.slow_now = queue.slow_now.saturating_sub(1);
        AVAILABLE.notify_all();
    }
    {
        let (lock, done) = &DONE;
        let _held = lock.lock().unwrap_or_else(|e| e.into_inner());
        done.notify_all();
    }
    if WAITING.fetch_sub(1, Ordering::Relaxed) == 1 {
        drained();
    }
    if !spawn_worker(screens_only) {
        tracing::warn!("no worker to take the place of the one the compiler crashed under");
    }
}

/// Why a pipeline has no host pipeline: its shaders that failed translation,
/// else `"host refused PSO: ..."` or `"being made"`; `None` if it has one.
pub(crate) fn missing(p: &Pending) -> Option<String> {
    match p.made.get() {
        Some(Some(_)) => None,
        None => Some(format!("being made: {}", hashes(p))),
        Some(None) => {
            let failed: Vec<String> = p
                .shaders
                .iter()
                .filter(|s| matches!(s.translated.get(), Some(None)))
                .map(|s| format!("{} {}", s.stage, s.hash))
                .collect();
            Some(if failed.is_empty() {
                let all: Vec<String> = p
                    .shaders
                    .iter()
                    .map(|s| format!("{} {}", s.stage, s.hash))
                    .collect();
                format!("host refused PSO: {}", all.join(" + "))
            } else {
                format!("translate failed: {}", failed.join(" + "))
            })
        }
    }
}

/// The hashes of the shaders `p` is made of.
pub(crate) fn hashes(p: &Pending) -> String {
    let hashes: Vec<&str> = p.shaders.iter().map(|s| s.hash.as_str()).collect();
    hashes.join("+")
}

/// Signalled whenever a worker has made a pipeline.
static DONE: (Mutex<()>, Condvar) = (Mutex::new(()), Condvar::new());

/// Waiting set while the title runs: the line `@pipewait=<ms>` of the skip
/// file (0 to 20,000; `u64::MAX`: none given, the variable's budget holds).
/// Longer: fewer draws left out for a pipeline not made yet (missing faces,
/// hair, objects), a hitch in their place; shorter: the other way round.
static LIVE_WAIT_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);

/// Live override for the non-lasting graphics wait budget (`@nonlasting_wait=<ms>`
/// in `skip.txt`; `u64::MAX` = unset, `0` = disabled / fall back to legacy path).
static LIVE_NONLASTING_WAIT_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);

/// Default per-frame wait budget (ms) for non-lasting graphics pipelines on
/// non-DXR / emulated-mesh hosts (ported from larp LARP12 `LARP_PIPELINE_WAIT_MS=50`).
const DEFAULT_NON_LASTING_WAIT_MS: u64 = 50;

/// Live `@lasting_wait=<ms>` (`u64::MAX` = unset: `VICTORY_LASTING_LIVE_WAIT_MS`).
static LIVE_LASTING_MS: AtomicU64 = AtomicU64::new(u64::MAX);

/// In the world, what a compute or screen pipeline not made yet is waited for
/// (`@lasting_wait=<ms>`, `VICTORY_LASTING_LIVE_WAIT_MS`, default 50 ms; 10000
/// = as before). The full [`lasting_wait_budget`] froze the world 4-11 s for
/// each compute pipeline the AMD driver compiled (run 230641); past this the
/// dispatch is left out until the pipeline is made. One-time bakes (bake
/// pixel shaders, ambient and probe shaders), the boot wait and the first
/// [`boot_frames`] world frames keep the full wait.
fn lasting_budget_now(p: &Pending, frame: u64) -> Duration {
    let full = lasting_wait_budget();
    let live = LIVE_LASTING_MS.load(Ordering::Relaxed);
    let cap = if live != u64::MAX {
        Duration::from_millis(live)
    } else {
        static ENV: OnceLock<Duration> = OnceLock::new();
        *ENV.get_or_init(|| {
            Duration::from_millis(
                std::env::var("VICTORY_LASTING_LIVE_WAIT_MS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(50),
            )
        })
    };
    if cap >= full
        || p.culls()
        || super::prep::state() == super::prep::PrepState::Waiting
        || p.shaders.iter().any(|s| {
            BAKE_PIXEL_SHADERS.contains(&s.hash.as_str()) || s.ambient.is_some() || s.probe.is_some()
        })
    {
        return full;
    }
    let in_world = world_frame_offset(frame, WAITING.load(Ordering::Relaxed)).is_some_and(|wf| wf >= boot_frames());
    if in_world { cap } else { full }
}

/// Takes the lines `@pipewait=<ms>`, `@nonlasting_wait=<ms>` and `@lasting_wait=<ms>` of the skip file.
pub(crate) fn read_live_wait(text: &str) {
    let lw = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("@lasting_wait=")?.trim().parse::<f64>().ok())
        .filter(|ms| ms.is_finite() && (0.0..=20_000.0).contains(ms))
        .map_or(u64::MAX, |ms| ms.round() as u64);
    if LIVE_LASTING_MS.swap(lw, Ordering::Relaxed) != lw && lw != u64::MAX {
        tracing::info!(millis = lw, "world wait for compute and screen pipelines (@lasting_wait)");
    }
    let ms = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("@pipewait=")?.trim().parse::<f64>().ok())
        .filter(|ms| ms.is_finite() && (0.0..=20_000.0).contains(ms))
        .map_or(u64::MAX, |ms| ms.round() as u64);
    let old = LIVE_WAIT_MS.swap(ms, std::sync::atomic::Ordering::Relaxed);
    if old != ms && ms != u64::MAX {
        tracing::info!(millis = ms, "host pipeline wait budget per frame (@pipewait)");
    }
    let nl = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("@nonlasting_wait=")?.trim().parse::<f64>().ok())
        .filter(|ms| ms.is_finite() && (0.0..=20_000.0).contains(ms))
        .map_or(u64::MAX, |ms| ms.round() as u64);
    let old_nl = LIVE_NONLASTING_WAIT_MS.swap(nl, std::sync::atomic::Ordering::Relaxed);
    if old_nl != nl && nl != u64::MAX {
        tracing::info!(
            millis = nl,
            "non-lasting graphics pipeline wait budget per frame (@nonlasting_wait; 0 = legacy)"
        );
    }
}

/// Whether larp-style lasting/non-lasting pipeline wait budgeting is active
/// (`VICTORY_LASTING_PIPEWAIT`, default ON on emulated-mesh / Polaris hosts;
/// `0` / `off` reverts to legacy `pso_fast_wait` / `@pipewait` budgets).
fn lasting_pipewait_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        if let Ok(raw) = std::env::var("VICTORY_LASTING_PIPEWAIT") {
            let on = !matches!(raw.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no");
            tracing::info!(on, "pipelines: lasting/non-lasting wait split (VICTORY_LASTING_PIPEWAIT)");
            return on;
        }
        let on = victory_shader::emit::emulate_mesh();
        if on {
            tracing::info!(
                default_ms = DEFAULT_NON_LASTING_WAIT_MS,
                "pipelines: non-lasting graphics wait budget active (VICTORY_LASTING_PIPEWAIT=0 disables, VICTORY_NONLASTING_WAIT_MS overrides)"
            );
        }
        on
    })
}

fn parse_non_lasting_budget(live: u64, env_raw: Option<&str>, enabled: bool) -> Option<Duration> {
    if !enabled {
        return None;
    }
    if live != u64::MAX {
        return (live > 0).then(|| Duration::from_millis(live));
    }
    match env_raw.map(str::trim) {
        Some(s) if matches!(s.to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no") => None,
        Some(s) => s.parse::<u64>().ok().filter(|&ms| ms > 0).map(Duration::from_millis),
        None => Some(Duration::from_millis(DEFAULT_NON_LASTING_WAIT_MS)),
    }
}

/// Resolved per-frame wait budget for non-lasting graphics pipelines when
/// [`lasting_pipewait_on`] is active (`None` = fall back to legacy budgets).
fn non_lasting_wait_budget() -> Option<Duration> {
    let live = LIVE_NONLASTING_WAIT_MS.load(Ordering::Relaxed);
    static ENV: OnceLock<Option<String>> = OnceLock::new();
    let env_raw = ENV.get_or_init(|| std::env::var("VICTORY_NONLASTING_WAIT_MS").ok()).as_deref();
    parse_non_lasting_budget(live, env_raw, lasting_pipewait_on())
}

/// Full wait budget for [`Pending::lasting`] pipelines (compute, screen passes,
/// bake/LUT pixel shaders) under [`lasting_pipewait_on`] (`VICTORY_LASTING_WAIT_MS`,
/// default 10 s — below the title's 30 s watchdog).
fn lasting_wait_budget() -> Duration {
    static BUDGET: OnceLock<Duration> = OnceLock::new();
    *BUDGET.get_or_init(|| {
        let millis = std::env::var("VICTORY_LASTING_WAIT_MS")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(10_000);
        Duration::from_millis(millis)
    })
}

/// Waiting allowed per title frame, over all threads.
fn wait_budget() -> Duration {
    let live = LIVE_WAIT_MS.load(std::sync::atomic::Ordering::Relaxed);
    if live != u64::MAX {
        return Duration::from_millis(live);
    }
    static BUDGET: OnceLock<Duration> = OnceLock::new();
    *BUDGET.get_or_init(|| {
        let millis = std::env::var("VICTORY_PIPELINE_WAIT_MS")
            .ok()
            .and_then(|value| value.trim().parse::<u64>().ok())
            .unwrap_or(500);
        tracing::info!(millis, "host pipeline wait budget per frame");
        Duration::from_millis(millis)
    })
}

/// Whether steady-state live pipeline wait caps (Hydra `94d147a`) are enabled
/// (`@pso_fast_wait=1` or `VICTORY_PSO_FAST_WAIT=1`, default OFF).
fn pso_fast_wait_on() -> bool {
    crate::live_off!(crate::switch::LiveFlag::PsoFastWait, "VICTORY_PSO_FAST_WAIT")
}

/// Waiting allowed per title frame for ordinary raster/mesh pipelines
/// (`p.graphics.is_some() && !p.screen`) when `@pso_fast_wait=1` is enabled
/// (`VICTORY_RASTER_WAIT_MS`, default 4 ms).
fn raster_wait_budget() -> Duration {
    static BUDGET: OnceLock<Duration> = OnceLock::new();
    *BUDGET.get_or_init(|| {
        let millis = std::env::var("VICTORY_RASTER_WAIT_MS")
            .ok()
            .and_then(|value| value.trim().parse::<u64>().ok())
            .unwrap_or(4);
        Duration::from_millis(millis).min(wait_budget())
    })
}

/// As [`wait_budget`], for passes over the screen (`VICTORY_SCREEN_WAIT_MS`,
/// 10 s; 0: like the others). Below the title's 30 s watchdog.
fn screen_budget() -> Duration {
    static BUDGET: OnceLock<Duration> = OnceLock::new();
    *BUDGET.get_or_init(|| {
        let millis = std::env::var("VICTORY_SCREEN_WAIT_MS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(10_000);
        Duration::from_millis(millis)
    })
}

/// Number of initial world frames that keep the full boot wait budgets for
/// compute (`500 ms`) and screen (`10 s`) pipelines before switching to live
/// caps under `@pso_fast_wait=1` (`VICTORY_PIPELINE_BOOT_FRAMES`, default `180`;
/// `0` disables steady-state capping).
fn boot_frames() -> u64 {
    static FRAMES: OnceLock<u64> = OnceLock::new();
    *FRAMES.get_or_init(|| {
        std::env::var("VICTORY_PIPELINE_BOOT_FRAMES")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(180)
    })
}

/// Steady-state compute pipeline wait budget after [`boot_frames`] under
/// `@pso_fast_wait=1` (`VICTORY_COMPUTE_LIVE_WAIT_MS`, default `12 ms`; `0`
/// keeps full [`wait_budget`]).
fn compute_live_budget() -> Duration {
    static BUDGET: OnceLock<Duration> = OnceLock::new();
    *BUDGET.get_or_init(|| {
        let millis = std::env::var("VICTORY_COMPUTE_LIVE_WAIT_MS")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(12);
        if millis == 0 {
            wait_budget()
        } else {
            Duration::from_millis(millis).min(wait_budget())
        }
    })
}

/// Steady-state screen pipeline wait budget after [`boot_frames`] under
/// `@pso_fast_wait=1` (`VICTORY_SCREEN_LIVE_WAIT_MS`, default `24 ms`; `0`
/// keeps full [`screen_budget`]).
fn screen_live_budget() -> Duration {
    static BUDGET: OnceLock<Duration> = OnceLock::new();
    *BUDGET.get_or_init(|| {
        let millis = std::env::var("VICTORY_SCREEN_LIVE_WAIT_MS")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(24);
        if millis == 0 {
            screen_budget()
        } else {
            Duration::from_millis(millis).min(screen_budget())
        }
    })
}

/// First presented frame that sees a real world pipeline burst (`WAITING >= 16`),
/// so 1,000+ menu/loading frames at 30 fps do not exhaust `VICTORY_PIPELINE_BOOT_FRAMES`
/// before the world's first frame arrives.
static WORLD_START_FRAME: AtomicU64 = AtomicU64::new(u64::MAX);

fn world_frame_offset(frame: u64, waiting: u64) -> Option<u64> {
    let mut start = WORLD_START_FRAME.load(Ordering::Relaxed);
    if start == u64::MAX && waiting >= 16 {
        match WORLD_START_FRAME.compare_exchange(u64::MAX, frame, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => {
                start = frame;
                tracing::info!(frame, waiting, "world pipeline boot window started");
            }
            Err(prev) => start = prev,
        }
    }
    (start != u64::MAX).then(|| frame.saturating_sub(start))
}

fn effective_wait_slot_and_budget(
    fast_wait: bool,
    screen: bool,
    raster: bool,
    scene_input: bool,
    world_frame: Option<u64>,
    waiting: u64,
    boot: u64,
    compute_boot: Duration,
    compute_live: Duration,
    screen_boot: Duration,
    screen_live: Duration,
    raster_budget: Duration,
) -> (usize, Duration) {
    if !fast_wait {
        return if screen { (1, screen_boot) } else { (0, compute_boot) };
    }
    let live = boot > 0 && world_frame.is_some_and(|wf| wf >= boot) && !scene_input;
    if screen {
        // Keep the full screen-pass budget during world boot AND whenever a large
        // burst of pipelines (> 50) is compiling so one-off lighting/exposure bakes
        // are never dropped permanently.
        let cap = live && waiting <= 50;
        (1usize, if cap { screen_live } else { screen_boot })
    } else if raster {
        if live {
            (2usize, raster_budget)
        } else {
            (0usize, compute_boot)
        }
    } else {
        (0usize, if live { compute_live } else { compute_boot })
    }
}

/// Whether passes over the screen go before the others.
fn screens_first() -> bool {
    !screen_budget().is_zero()
}

/// Pipelines queued and not made yet.
static WAITING: AtomicU64 = AtomicU64::new(0);

/// Pipelines queued and not made yet (for the frame line).
pub(crate) fn waiting() -> u64 {
    WAITING.load(Ordering::Relaxed)
}

/// Pipelines a draw or dispatch has asked for that are not made yet: the
/// only ones the picture waits on. [`WAITING`] also holds the background
/// guesses (early and slow lists) no draw has asked for; on the RX 580 a few
/// hundred slow ones stay there for an hour at the lowest priority, which kept
/// the in-game "shaders loading" banner up forever with nothing missing.
static WANTED: AtomicU64 = AtomicU64::new(0);

/// Pipelines the picture is waiting on right now (see [`WANTED`]).
pub(crate) fn wanted() -> u64 {
    WANTED.load(Ordering::Relaxed)
}

fn note_wanted(p: &Pending) {
    if p.made.get().is_some() || p.wanted.swap(true, Ordering::SeqCst) {
        return;
    }
    WANTED.fetch_add(1, Ordering::SeqCst);
    // Made between the check and the flag (its worker already looked at the
    // flag): take it back here.
    if p.made.get().is_some() {
        wanted_done(p);
    }
}

/// After `p` is made (or given up): no longer waited on.
fn wanted_done(p: &Pending) {
    if p.wanted.swap(false, Ordering::SeqCst) {
        WANTED.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The host pipeline if it is made (or is made within the frame's budget);
/// queues it on first use.
pub(crate) fn ready(p: &Arc<Pending>) -> Option<&HostPipeline> {
    // A still-pending pipeline was requested by the title too. Prewarm it
    // on the next launch, even if this run never got to use it.
    if !p.used.load(Ordering::Relaxed) && !p.used.swap(true, Ordering::Relaxed) {
        super::library::note_used(&p.key);
    }
    if p.made.get().is_none() {
        start(p, REQUESTED);
        wait(p, crate::frame::current());
    }
    p.made.get()?.as_ref()
}

/// Makes `p` on this thread if it is not made yet (waiting for a worker
/// that is making it); whether it has a host pipeline.
pub(crate) fn now(p: &Arc<Pending>) -> bool {
    p.make();
    p.made.get().is_some_and(|made| made.is_some())
}

/// Pipelines deduplicated by 32-hex key so pipelines precompiled at boot
/// ([`start_boot_warm`]) are returned directly when the title creates them.
static SHARED: Mutex<Option<HashMap<String, Arc<Pending>>>> = Mutex::new(None);

/// Returns the shared [`Pending`] for `p`'s key (creating it on first sight).
pub(crate) fn shared(p: Pending) -> Arc<Pending> {
    let mut map = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    map.get_or_insert_with(HashMap::new)
        .entry(p.key.clone())
        .or_insert_with(|| Arc::new(p))
        .clone()
}

/// Wakes all pipeline workers (called when background prep is unpaused or
/// resumed from the Mod Menu).
pub(crate) fn wake_workers() {
    AVAILABLE.notify_all();
}

/// Starts boot-time precompilation of the used pipeline set (`early-pipelines.txt`
/// intersected with `known-pipelines.bin`), holding title input via `super::prep`
/// until finished or skipped by the user (Enter / A). Called once on the title's
/// first pipeline creation.
pub(crate) fn start_boot_warm() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if !super::prep::boot_warm_enabled() {
            return;
        }
        let Some(dir) = super::library::folder() else {
            return;
        };
        let wanted = super::library::used_keys();
        if wanted.is_empty() {
            tracing::info!("pipelines: no early-pipelines.txt entries yet; skipping boot warm");
            return;
        }
        if let Some(mb) = super::prep::check_dxcache_cap() {
            tracing::warn!(
                dxcache_mb = mb,
                cap_mb = super::prep::dxcache_cap_mb(),
                "pipelines: AMD DxCache already at/above cap; skipping boot precompile to prevent eviction"
            );
            super::prep::controller().mark_dxcache_capped(mb);
            super::prep::write_status_file(true);
            return;
        }
        let controller = super::prep::controller();
        controller.begin_waiting();
        super::prep::write_status_file(true);
        let spawned = std::thread::Builder::new()
            .name("victory-pipelines-boot".into())
            .spawn(move || {
                let began = Instant::now();
                let mut queued = 0u64;
                let mut skipped_bad = 0u64;
                let mut skipped_list = 0u64;
                let mut already_made = 0u64;
                let (loaded, missing_shader) = super::known::load_used(&dir, &wanted, |key, shaders, graphics| {
                    if controller.dxcache_capped() {
                        return false;
                    }
                    if shaders.is_empty() || is_bad_key(key) {
                        skipped_bad += 1;
                        return true;
                    }
                    if super::any_shader_skipped_always(&shaders) {
                        skipped_list += 1;
                        return true;
                    }
                    let p = shared(Pending::new(shaders, graphics));
                    if p.made.get().is_some() {
                        already_made += 1;
                        return true;
                    }
                    if !p.in_prep.swap(true, Ordering::AcqRel) {
                        controller.add_total(1);
                        super::library::EARLY.fetch_add(1, Ordering::Relaxed);
                        start(&p, EARLY);
                        queued += 1;
                    }
                    true
                });
                wait_title_quiet();
                let dxcache_mb = super::prep::measure_amd_dxcache_mb().unwrap_or(0);
                controller.set_dxcache_mb(dxcache_mb);
                tracing::info!(
                    total = controller.snapshot().total,
                    secs = began.elapsed().as_secs(),
                    wanted = wanted.len(),
                    matched_known = loaded,
                    queued,
                    already_made,
                    skipped_bad,
                    skipped_list,
                    missing_shader,
                    dxcache_mb,
                    ms = began.elapsed().as_millis() as u64,
                    "pipelines: boot-time used-set precompile queued"
                );
                controller.finish_listing();
                super::prep::write_status_file(true);
            });
        if let Err(e) = spawned {
            tracing::warn!(error = %e, "pipelines: could not spawn boot-warm thread");
            controller.finish_listing();
            super::prep::write_status_file(true);
        }
    });
}

/// Records completion of a boot-warm pipeline and enforces the AMD DxCache cap.
fn finish_prep(p: &Pending) {
    if !p.in_prep.swap(false, Ordering::AcqRel) {
        return;
    }
    let c = super::prep::controller();
    c.note_finished();
    static CHECKS: AtomicU64 = AtomicU64::new(0);
    if CHECKS.fetch_add(1, Ordering::Relaxed).is_multiple_of(256)
        && !c.dxcache_capped()
        && let Some(mb) = super::prep::check_dxcache_cap()
    {
        tracing::warn!(
            dxcache_mb = mb,
            cap_mb = super::prep::dxcache_cap_mb(),
            "pipelines: AMD DxCache reached cap during boot warm; halting remaining background precompile"
        );
        c.mark_dxcache_capped(mb);
    }
    super::prep::write_status_file(false);
}

/// When the title last created a pipeline (`crate::host::now_ms`).
static TITLE_CREATED_AT: AtomicU64 = AtomicU64::new(0);

/// `VICTORY_BOOT_WAIT_CREATED` (default on): the boot wait also counts listed
/// pipelines the title creates while it loads. A first run has no
/// `known-pipelines.bin` (the title's code, never shipped), so the wait had
/// nothing to count and every one of them was compiled in the world (4-11 s
/// freezes on compute pipelines, run 230641).
fn boot_wait_created() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_BOOT_WAIT_CREATED").is_none_or(|v| v != "0"))
}

/// At the title's creation of a pipeline: starts it at once if an earlier
/// run drew with it (during loading, so the world's first frames find it).
pub(crate) fn early(p: &Arc<Pending>) {
    TITLE_CREATED_AT.store(crate::host::now_ms(), Ordering::Relaxed);
    let c = super::prep::controller();
    if p.made.get().is_none()
        && !p.shaders.is_empty()
        && !c.dxcache_capped()
        && super::library::wanted_early(&p.key)
    {
        if boot_wait_created()
            && c.holding_input()
            && !c.listing_done()
            && !is_bad_key(&p.key)
            && !super::any_shader_skipped_always(&p.shaders)
            && !p.in_prep.swap(true, Ordering::AcqRel)
        {
            c.add_total(1);
            // Made between the check above and here: count it as finished.
            if p.made.get().is_some() {
                finish_prep(p);
            }
        }
        super::library::EARLY.fetch_add(1, Ordering::Relaxed);
        start(p, EARLY);
    }
}

/// Holds the boot wait's listing open until the title has created no
/// pipeline for `VICTORY_BOOT_QUIET_MS` (default 20 s; at most 5 min), so the
/// listed ones it creates while loading are all counted. 5 s closed it after
/// 901 of ~5,000 (first-run test 233257: the compiling workers slow the
/// title's loading, which creates them in bursts).
fn wait_title_quiet() {
    if !boot_wait_created() {
        return;
    }
    let quiet = std::env::var("VICTORY_BOOT_QUIET_MS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(20_000u64);
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(300)
        && super::prep::state() == super::prep::PrepState::Waiting
        && crate::host::now_ms().saturating_sub(TITLE_CREATED_AT.load(Ordering::Relaxed)) < quiet
    {
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// Whether the frame's budget is one for all threads together: a thread
/// that waits takes what is left of it and gives back what it did not
/// use. Counted only when a wait had ended, the budget was one per thread:
/// each of the title's five recording threads began its first wait of a
/// frame with nothing counted yet and waited the whole half second, 2.5 s
/// of waiting in every frame in which pipelines were being made (runs
/// 34-49: "2504 ms waiting for pipelines" in each such frame).
/// On by default; `VICTORY_PIPELINE_WAIT_SHARED=0` counts as before.
fn shared_budget() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_PIPELINE_WAIT_SHARED").is_none_or(|v| v != "0"))
}

/// Waits for `p` while frame `frame` has budget left.
fn wait(p: &Pending, frame: u64) {
    let screen = p.screen && screens_first();
    let lasting = p.lasting();
    let (slot, budget) = if let Some(nl_budget) = non_lasting_wait_budget() {
        if lasting {
            (1usize, lasting_budget_now(p, frame))
        } else {
            (2usize, nl_budget)
        }
    } else {
        let raster = !screen && p.graphics.is_some();
        let scene_input = p.shaders.iter().any(|s| s.ambient.is_some() || s.probe.is_some());
        let waiting_now = WAITING.load(Ordering::Relaxed);
        let world_frame = world_frame_offset(frame, waiting_now);
        effective_wait_slot_and_budget(
            pso_fast_wait_on(),
            screen,
            raster,
            scene_input,
            world_frame,
            waiting_now,
            boot_frames(),
            wait_budget(),
            compute_live_budget(),
            screen_budget(),
            screen_live_budget(),
            raster_wait_budget(),
        )
    };
    if budget.is_zero() {
        return;
    }
    // The frame the budget belongs to, and what was waited of it (or is
    // taken by a thread waiting now): [0] compute, [1] screen, [2] raster.
    static SPENT: [Mutex<(u64, Duration)>; 3] = [const { Mutex::new((u64::MAX, Duration::ZERO)) }; 3];
    let spent_of = &SPENT[slot];
    let shared = shared_budget();
    let left = {
        let mut spent = spent_of.lock().unwrap_or_else(|e| e.into_inner());
        if spent.0 != frame {
            *spent = (frame, Duration::ZERO);
        }
        let left = budget.saturating_sub(spent.1);
        if shared {
            spent.1 += left;
        }
        left
    };
    if left.is_zero() {
        return;
    }
    let waiting = crate::timeline::span("pipeline: first use waits for a host pipeline");
    let started = Instant::now();
    let (lock, done) = &DONE;
    let mut held = lock.lock().unwrap_or_else(|e| e.into_inner());
    while p.made.get().is_none() {
        let rest = left.saturating_sub(started.elapsed());
        if rest.is_zero() {
            break;
        }
        held = crate::prep_parts::rec_wait(crate::prep_parts::Part::RecWaitPso, || {
            done.wait_timeout(held, rest).unwrap_or_else(|e| e.into_inner()).0
        });
    }
    drop(held);
    let waited = started.elapsed().min(left);
    waiting.end();
    if screen && waited > Duration::from_millis(500) {
        tracing::info!(
            ms = waited.as_millis() as u64,
            made = p.made.get().is_some(),
            shaders = ?p.shaders,
            "a pass over the screen was waited for (VICTORY_SCREEN_WAIT_MS=0: dropped past half a second a frame)"
        );
    }
    {
        let mut spent = spent_of.lock().unwrap_or_else(|e| e.into_inner());
        // A frame that began meanwhile has its own budget.
        if spent.0 == frame {
            if shared {
                spent.1 = spent.1.saturating_sub(left - waited);
            } else {
                spent.1 += waited;
            }
        }
    }
    #[cfg(feature = "diagnostics")]
    crate::copystat::add(
        crate::copystat::C::PipelineWaitUs,
        started.elapsed().as_micros() as u64,
    );
}

const NOT_QUEUED: u8 = 0;
const EARLY: u8 = 1;
const REQUESTED: u8 = 2;
const MAKING: u8 = 3;

/// How many workers may make pipelines at once that are known to take long
/// and that no draw has asked for: a quarter of them. On a fresh cache (a
/// change of the translator or the driver) the early list begins with
/// programs that take tens of seconds each: all 16 workers were in them
/// through the whole of the title's loading, 97 pipelines made in 20 s, and
/// the first minute and a half of the world ran at 0.5 to 1.6 s a frame,
/// dropping up to 2,900 draws a frame (run shaders-1).
/// `VICTORY_PIPELINE_SLOW=0`: in the order the title creates them, as before.
fn asked_workers() -> Option<usize> {
    std::env::var("VICTORY_PIPELINE_WORKERS")
        .ok()
        .and_then(|v| v.trim().parse().ok())
}

fn slow_limit() -> usize {
    static LIMIT: OnceLock<usize> = OnceLock::new();
    *LIMIT.get_or_init(|| {
        if std::env::var_os("VICTORY_PIPELINE_SLOW").is_some_and(|v| v == "0") {
            usize::MAX
        } else {
            (worker_count(asked_workers(), std::thread::available_parallelism().map_or(2, |n| n.get())) / 4).max(1)
        }
    })
}

struct Queue {
    /// Requested passes over the screen: before all others, and the only ones
    /// [`SCREEN_WORKERS`] take.
    screen: VecDeque<Arc<Pending>>,
    early: VecDeque<Arc<Pending>>,
    /// Those of the early ones known to take long, and how many of them are
    /// being made ([`slow_limit`]).
    slow: VecDeque<Arc<Pending>>,
    slow_now: usize,
    requested: VecDeque<Arc<Pending>>,
    /// Whether the last [`Queue::pop`] took a pipeline a draw waits for (a
    /// screen pass or a requested one), not background work.
    last_urgent: bool,
}

impl Queue {
    const fn new() -> Self {
        Self {
            screen: VecDeque::new(),
            early: VecDeque::new(),
            slow: VecDeque::new(),
            slow_now: 0,
            last_urgent: false,
            requested: VecDeque::new(),
        }
    }

    /// Queues an unrequested pipeline or promotes one queued at creation.
    /// Returns whether it is new to the queue, or `None` if nothing changed.
    fn push(&mut self, p: &Arc<Pending>, priority: u8) -> Option<bool> {
        self.push_as(p, priority, slow_limit() != usize::MAX && super::library::slow(&p.key))
    }

    fn push_as(&mut self, p: &Arc<Pending>, priority: u8, slow: bool) -> Option<bool> {
        let prev = p.queue_state.load(Ordering::Relaxed);
        if prev >= priority {
            return None;
        }
        p.queue_state.store(priority, Ordering::Relaxed);
        if priority == REQUESTED && (p.screen || (lasting_pipewait_on() && p.lasting())) && screens_first() {
            self.screen.push_back(p.clone());
        } else if priority == REQUESTED {
            self.requested.push_back(p.clone());
        } else if slow {
            self.slow.push_back(p.clone());
        } else {
            self.early.push_back(p.clone());
        }
        Some(prev == NOT_QUEUED)
    }

    fn pop(&mut self, screens_only: bool, slow_limit: usize, allow_bg: bool) -> Option<Arc<Pending>> {
        // An early entry can have been promoted and claimed already.
        let unclaimed = |list: &mut VecDeque<Arc<Pending>>| {
            std::iter::from_fn(|| list.pop_front()).find(|p| p.queue_state.load(Ordering::Relaxed) == EARLY)
        };
        let mut p = self.screen.pop_front();
        self.last_urgent = p.is_some();
        if p.is_none() && !screens_only {
            p = self.requested.pop_front();
            self.last_urgent = p.is_some();
            if p.is_none() && allow_bg {
                p = unclaimed(&mut self.early);
                if p.is_none() && self.slow_now < slow_limit {
                    p = unclaimed(&mut self.slow);
                    if let Some(p) = &p {
                        p.was_slow.store(true, Ordering::Relaxed);
                        self.slow_now += 1;
                    }
                }
            }
        }
        let p = p?;
        p.queue_state.store(MAKING, Ordering::Relaxed);
        Some(p)
    }
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue::new());
static AVAILABLE: Condvar = Condvar::new();

/// Start or promote work for a draw without waiting behind the entire early
/// list. Queue changes and worker claims happen under the same lock.
fn start(p: &Arc<Pending>, priority: u8) {
    if priority == REQUESTED {
        // Also when a background worker is already making it: a draw waits.
        note_wanted(p);
    }
    if p.queue_state.load(Ordering::Relaxed) >= priority {
        return;
    }
    if !workers() {
        if p.queue_state.swap(MAKING, Ordering::Relaxed) == NOT_QUEUED {
            p.make();
        }
        wanted_done(p);
        return;
    }
    let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(new) = queue.push(p, priority) {
        if new {
            PEAK.fetch_max(WAITING.fetch_add(1, Ordering::Relaxed) + 1, Ordering::Relaxed);
        }
        // (One woken could be a worker that takes passes over the screen
        // alone: it would leave the pipeline to nobody.)
        AVAILABLE.notify_all();
    }
}

/// Workers that make passes over the screen alone, besides the others.
const SCREEN_WORKERS: usize = 2;

/// Whether the boot progress screen lets go once only pipelines known to be
/// slow are left (`VICTORY_BOOT_SKIP_SLOW=0`: it waits for every one, as
/// before).
///
/// 12-09 (RX 580, i5-9600K): of 4,907 boot pipelines the first ~2,900 came
/// in about a minute; the ~2,000 left were all on the slow list (2,610
/// entries, median 2.8 s each, the AMD driver compiling them again although
/// the library loaded them) and took 10-12 more minutes at ~20 a minute,
/// with the CPU at 56-60 % and the title idle: every launch. They go on in
/// the background (one at a time, lowest priority), and a draw that needs
/// one asks for it first ([`next`]: requested work runs at normal priority).
fn boot_skip_slow() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_BOOT_SKIP_SLOW").is_none_or(|v| v != "0"))
}

/// The next pipeline to make and whether a draw waits for it (a screen
/// pass or a requested one, made at the wait priority even in play).
fn next(screens_only: bool) -> (Arc<Pending>, bool) {
    let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        let waiting_boot = super::prep::state() == super::prep::PrepState::Waiting;
        if waiting_boot
            && !screens_only
            && boot_skip_slow()
            && !queue.slow.is_empty()
            && queue.screen.is_empty()
            && queue.requested.is_empty()
            && queue.early.iter().all(|p| p.queue_state.load(Ordering::Relaxed) != EARLY)
            && super::prep::controller().snapshot().listing_done
            && super::prep::controller().release_for_slow(queue.slow.len())
        {
            AVAILABLE.notify_all();
            continue;
        }
        let allow_bg = super::prep::controller().workers_may_take_background();
        let limit = if waiting_boot { usize::MAX } else { slow_limit() };
        if let Some(p) = queue.pop(screens_only, limit, allow_bg) {
            return (p, queue.last_urgent);
        }
        queue = AVAILABLE.wait(queue).unwrap_or_else(|e| e.into_inner());
    }
}

/// How many workers make pipelines: `asked` (`VICTORY_PIPELINE_WORKERS`, 1 to
/// 64), else two thirds of the logical processors, 2 to 16. They run below the
/// title's own threads, and a cold cache queues hundreds at once.
fn worker_count(asked: Option<usize>, processors: usize) -> usize {
    match asked {
        Some(n) => n.clamp(1, 64),
        None => (processors * 2 / 3).clamp(2, 16),
    }
}

/// Starts the workers ([`worker_count`]) on first use.
fn workers() -> bool {
    static RUNNING: OnceLock<bool> = OnceLock::new();
    *RUNNING.get_or_init(|| {
        let mut running = false;
        let workers = worker_count(
            asked_workers(),
            std::thread::available_parallelism().map_or(2, |n| n.get()),
        );
        let screens = if screens_first() {
            std::env::var("VICTORY_PIPELINE_SCREEN_WORKERS")
                .ok()
                .and_then(|v| v.trim().parse::<usize>().ok())
                .unwrap_or(SCREEN_WORKERS)
                .min(8)
        } else {
            0
        };
        tracing::info!(workers, screens, "pipeline workers");
        guard_start();
        for i in 0..workers + screens {
            if spawn_worker(i >= workers) {
                running = true;
            }
        }
        running
    })
}

/// Whether a non-screen worker making a pipeline a draw waits for runs at
/// [`wait_priority`] (`VICTORY_URGENT_BOOST=0`: lowest, as before).
fn urgent_boost() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_URGENT_BOOST").is_none_or(|v| v != "0"))
}

/// The priority of the non-screen workers while the progress screen holds
/// input (`VICTORY_PIPELINE_WAIT_PRIORITY`: -1, 0 default, 1).
fn wait_priority() -> windows::Win32::System::Threading::THREAD_PRIORITY {
    use windows::Win32::System::Threading::*;
    static P: OnceLock<i32> = OnceLock::new();
    match *P.get_or_init(|| {
        std::env::var("VICTORY_PIPELINE_WAIT_PRIORITY").ok().and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(0).clamp(-1, 1)
    }) {
        -1 => THREAD_PRIORITY_BELOW_NORMAL,
        1 => THREAD_PRIORITY_ABOVE_NORMAL,
        _ => THREAD_PRIORITY_NORMAL,
    }
}

/// Starts one worker: one for passes over the screen alone, or one of the
/// others.
fn spawn_worker(screens_only: bool) -> bool {
    let slot = NEXT_SLOT.fetch_add(1, Ordering::Relaxed);
    let spawned = std::thread::Builder::new()
        .name(format!("victory-pipelines-{slot}"))
        .spawn(move || {
            WORKER_SLOT.set(slot);
            // Below the title's own threads (loading, recording),
            // and the streaming one, which is below normal itself
            // (`VICTORY_PIPELINE_LOWEST=0`: level with it, as before).
            let lowest = !screens_only && std::env::var_os("VICTORY_PIPELINE_LOWEST").is_none_or(|v| v != "0");
            // SAFETY: a plain call on our own thread.
            unsafe {
                use windows::Win32::System::Threading::*;
                let priority = if lowest { THREAD_PRIORITY_LOWEST } else { THREAD_PRIORITY_BELOW_NORMAL };
                let _ = SetThreadPriority(GetCurrentThread(), priority);
            }
            let mut boosted = false;
            loop {
                let (p, urgent) = next(screens_only);
                // While explicitly waiting on the boot/resume progress screen, boost
                // non-screen workers so precompile finishes ASAP; drop back to LOWEST
                // once gameplay is running or skipped to background.
                //
                // 12-09: the boost was BELOW_NORMAL. Once the title runs (a 6c/6t
                // i5-9600K at 100 %), that is below every title thread: after
                // "Finish preparing pipelines now" translations fell from 2,617 a
                // minute (boot, title idle) to 10-100 a minute, and a resumed wait
                // took 30+ minutes. Now NORMAL, level with the title's own threads
                // (`VICTORY_PIPELINE_WAIT_PRIORITY`: -1 below normal as before,
                // 0 normal, 1 above normal). Input is held then, nobody plays.
                //
                // Also for a pipeline a draw waits for (`urgent`): at LOWEST on a
                // 6c/6t CPU at 100 % it got no core, every draw that needed it
                // waited its budget, and "Skip and play" ran at 0.2 fps
                // (`VICTORY_URGENT_BOOST=0`: lowest, as before).
                if lowest {
                    let want_boost = super::prep::state() == super::prep::PrepState::Waiting
                        || (urgent && urgent_boost());
                    if want_boost != boosted {
                        boosted = want_boost;
                        unsafe {
                            use windows::Win32::System::Threading::*;
                            let priority = if boosted {
                                wait_priority()
                            } else {
                                THREAD_PRIORITY_LOWEST
                            };
                            let _ = SetThreadPriority(GetCurrentThread(), priority);
                        }
                    }
                }
                // If AMD DxCache reached its soft cap, drop unrequested boot-warm jobs
                // without compiling them so we stop evicting hot entries immediately.
                let skip_capped = super::prep::controller().dxcache_capped()
                    && p.in_prep.load(Ordering::Relaxed)
                    && !p.used.load(Ordering::Relaxed);
                if skip_capped {
                    p.queue_state.store(NOT_QUEUED, Ordering::Relaxed);
                    finish_prep(&p);
                } else {
                    {
                        // (If the compiler crashes in here this thread never
                        // returns: `lost` does what follows for it.)
                        let _compile = Compile::begin(slot, &p, screens_only);
                        p.make();
                    }
                    finish_prep(&p);
                }
                wanted_done(&p);
                if p.was_slow.swap(false, Ordering::Relaxed) {
                    let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
                    queue.slow_now = queue.slow_now.saturating_sub(1);
                    AVAILABLE.notify_all();
                }
                if WAITING.fetch_sub(1, Ordering::Relaxed) == 1 {
                    drained();
                } else {
                    super::library::save(false);
                }
            }
        });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "no pipeline worker");
        false
    } else {
        true
    }
}

/// The most pipelines waiting at once since the workers last ran out.
static PEAK: AtomicU64 = AtomicU64::new(0);

/// The workers ran out of work: logged after a batch of 10 or more, and
/// the cache saved (at most every 20 s).
fn drained() {
    use super::library::{EARLY, LOADED, MADE};
    if PEAK.swap(0, Ordering::Relaxed) >= 10 {
        tracing::info!(
            made = MADE.load(Ordering::Relaxed),
            loaded = LOADED.load(Ordering::Relaxed),
            started_early = EARLY.load(Ordering::Relaxed),
            "host pipelines all made"
        );
    }
    super::library::save(false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_count_follows_the_processors_and_the_switch() {
        assert_eq!(worker_count(None, 1), 2);
        assert_eq!(worker_count(None, 24), 16);
        assert_eq!(worker_count(None, 64), 16);
        assert_eq!(worker_count(Some(0), 24), 1);
        assert_eq!(worker_count(Some(20), 24), 20);
    }

    /// A first use queues the pipeline and, within the budget, gets the
    /// worker's answer (here: no host pipeline for no shaders).
    #[test]
    fn first_use_is_made_by_a_worker() {
        let p = Arc::new(Pending::new(Vec::new(), None));
        assert!(ready(&p).is_none());
        assert_ne!(p.queue_state.load(Ordering::Relaxed), NOT_QUEUED);
        let started = Instant::now();
        while p.made.get().is_none() && started.elapsed() < Duration::from_secs(10) {
            std::thread::yield_now();
        }
        assert!(matches!(p.made.get(), Some(None)));
    }

    /// A pipeline the compiler crashed on is not made again: no compile.
    #[test]
    fn a_pipeline_on_the_bad_list_is_not_compiled() {
        let mut p = Pending::new(Vec::new(), None);
        p.key = "bad-pipeline-test".to_owned();
        bad_keys(|keys| keys.insert(p.key.clone()));
        let before = SKIPPED_BAD.load(Ordering::Relaxed);
        p.make();
        assert!(matches!(p.made.get(), Some(None)));
        assert!(SKIPPED_BAD.load(Ordering::Relaxed) > before);
    }

    #[test]
    fn pending_pipeline_is_recorded_for_the_next_launch() {
        let mut p = Pending::new(Vec::new(), None);
        p.key = "pending-pipeline-test".to_owned();
        // Simulate a worker that has taken the job but cannot finish it yet.
        p.queue_state.store(MAKING, Ordering::Relaxed);
        let p = Arc::new(p);

        assert!(!super::super::library::wanted_early(&p.key));
        assert!(ready(&p).is_none());
        assert!(p.made.get().is_none());
        assert!(super::super::library::wanted_early(&p.key));
    }

    #[test]
    fn draws_promote_early_pipelines_without_claiming_them_twice() {
        let earlier = Arc::new(Pending::new(Vec::new(), None));
        let promoted = Arc::new(Pending::new(Vec::new(), None));
        let requested = Arc::new(Pending::new(Vec::new(), None));
        let mut queue = Queue::new();

        assert_eq!(queue.push(&earlier, EARLY), Some(true));
        assert_eq!(queue.push(&promoted, EARLY), Some(true));
        assert_eq!(queue.push(&requested, REQUESTED), Some(true));
        assert_eq!(queue.push(&promoted, REQUESTED), Some(false));
        assert_eq!(queue.push(&promoted, REQUESTED), None);

        assert!(Arc::ptr_eq(&queue.pop(false, 1, true).unwrap(), &requested));
        assert!(Arc::ptr_eq(&queue.pop(false, 1, true).unwrap(), &promoted));
        assert_eq!(queue.push(&promoted, REQUESTED), None);
        assert!(Arc::ptr_eq(&queue.pop(false, 1, true).unwrap(), &earlier));
        assert!(queue.pop(false, 1, true).is_none());
    }

    #[test]
    fn pipelines_known_to_take_long_leave_workers_for_the_others() {
        let new = || Arc::new(Pending::new(Vec::new(), None));
        let (long, longer, asked, quick) = (new(), new(), new(), new());
        let mut queue = Queue::new();
        for p in [&long, &longer, &asked] {
            assert_eq!(queue.push_as(p, EARLY, true), Some(true));
        }
        assert_eq!(queue.push_as(&quick, EARLY, false), Some(true));
        // With background prep paused (`allow_bg = false`), early/slow stay queued.
        assert!(queue.pop(false, 1, false).is_none());
        // The quick one first, then one long one at a time; one a draw asks
        // for waits for nobody.
        assert!(Arc::ptr_eq(&queue.pop(false, 1, true).unwrap(), &quick));
        assert!(Arc::ptr_eq(&queue.pop(false, 1, true).unwrap(), &long));
        assert!(queue.pop(false, 1, true).is_none());
        assert_eq!(queue.push_as(&asked, REQUESTED, true), Some(false));
        // Requested pipelines are popped even when background prep is paused.
        assert!(Arc::ptr_eq(&queue.pop(false, 1, false).unwrap(), &asked));
        assert!(!asked.was_slow.load(Ordering::Relaxed));
        assert!(queue.pop(false, 1, true).is_none());
        queue.slow_now -= 1;
        assert!(Arc::ptr_eq(&queue.pop(false, 1, true).unwrap(), &longer));
        assert!(queue.pop(false, 1, true).is_none());
    }

    /// Passes over the screen go before all others, and workers of their own
    /// take nothing else.
    #[test]
    fn passes_over_the_screen_go_first() {
        let of = |screen| {
            let mut p = Pending::new(Vec::new(), None);
            p.screen = screen;
            Arc::new(p)
        };
        let (world, screen) = (of(false), of(true));
        let mut queue = Queue::new();
        assert_eq!(queue.push(&world, REQUESTED), Some(true));
        assert_eq!(queue.push(&screen, REQUESTED), Some(true));
        assert!(Arc::ptr_eq(&queue.pop(true, 1, true).unwrap(), &screen));
        assert!(queue.pop(true, 1, true).is_none());
        assert!(Arc::ptr_eq(&queue.pop(false, 1, true).unwrap(), &world));
    }

    #[test]
    fn non_lasting_budget_parsing_and_bake_shaders() {
        assert_eq!(parse_non_lasting_budget(u64::MAX, None, false), None);
        assert_eq!(
            parse_non_lasting_budget(u64::MAX, None, true),
            Some(Duration::from_millis(DEFAULT_NON_LASTING_WAIT_MS))
        );
        assert_eq!(parse_non_lasting_budget(u64::MAX, Some("0"), true), None);
        assert_eq!(parse_non_lasting_budget(u64::MAX, Some("off"), true), None);
        assert_eq!(
            parse_non_lasting_budget(u64::MAX, Some("75"), true),
            Some(Duration::from_millis(75))
        );
        // Live @nonlasting_wait overrides env var; 0 disables.
        assert_eq!(
            parse_non_lasting_budget(120, Some("75"), true),
            Some(Duration::from_millis(120))
        );
        assert_eq!(parse_non_lasting_budget(0, Some("75"), true), None);
        assert_eq!(BAKE_PIXEL_SHADERS.len(), 12);
        assert!(BAKE_PIXEL_SHADERS.contains(&"c0a7fe77b1862e10"));
        assert!(BAKE_PIXEL_SHADERS.contains(&"2a0d503ba0532798"));
    }

    #[test]
    fn live_gameplay_caps_compute_and_screen_waits_after_boot() {
        let c_boot = Duration::from_millis(500);
        let c_live = Duration::from_millis(12);
        let s_boot = Duration::from_millis(10_000);
        let s_live = Duration::from_millis(24);
        let r = Duration::from_millis(4);
        // Default OFF keeps stock budgets regardless of world frame.
        assert_eq!(effective_wait_slot_and_budget(false, false, false, false, Some(200), 0, 180, c_boot, c_live, s_boot, s_live, r), (0, c_boot));
        assert_eq!(effective_wait_slot_and_budget(false, true, false, false, Some(200), 0, 180, c_boot, c_live, s_boot, s_live, r), (1, s_boot));
        assert_eq!(effective_wait_slot_and_budget(false, false, true, false, Some(200), 0, 180, c_boot, c_live, s_boot, s_live, r), (0, c_boot));
        // Menu/loading frames (`world_frame = None`) and first 180 world frames keep full boot budgets.
        assert_eq!(effective_wait_slot_and_budget(true, false, false, false, None, 2, 180, c_boot, c_live, s_boot, s_live, r), (0, c_boot));
        assert_eq!(effective_wait_slot_and_budget(true, true, false, false, None, 2, 180, c_boot, c_live, s_boot, s_live, r), (1, s_boot));
        assert_eq!(effective_wait_slot_and_budget(true, false, true, false, None, 2, 180, c_boot, c_live, s_boot, s_live, r), (0, c_boot));
        assert_eq!(effective_wait_slot_and_budget(true, false, false, false, Some(50), 100, 180, c_boot, c_live, s_boot, s_live, r), (0, c_boot));
        assert_eq!(effective_wait_slot_and_budget(true, true, false, false, Some(50), 100, 180, c_boot, c_live, s_boot, s_live, r), (1, s_boot));
        assert_eq!(effective_wait_slot_and_budget(true, false, true, false, Some(50), 100, 180, c_boot, c_live, s_boot, s_live, r), (0, c_boot));
        // Live steady-state caps ordinary compute/screen/raster passes, preserving scene_input.
        assert_eq!(effective_wait_slot_and_budget(true, false, false, false, Some(200), 5, 180, c_boot, c_live, s_boot, s_live, r), (0, c_live));
        assert_eq!(effective_wait_slot_and_budget(true, true, false, false, Some(200), 5, 180, c_boot, c_live, s_boot, s_live, r), (1, s_live));
        assert_eq!(effective_wait_slot_and_budget(true, false, false, true, Some(200), 5, 180, c_boot, c_live, s_boot, s_live, r), (0, c_boot));
        assert_eq!(effective_wait_slot_and_budget(true, false, true, false, Some(200), 5, 180, c_boot, c_live, s_boot, s_live, r), (2, r));
        // Large post-load burst (`waiting > 50`) preserves full screen budget so one-off lighting bakes are never dropped.
        assert_eq!(effective_wait_slot_and_budget(true, true, false, false, Some(200), 80, 180, c_boot, c_live, s_boot, s_live, r), (1, s_boot));
        // boot=0 disables live capping.
        assert_eq!(effective_wait_slot_and_budget(true, false, false, false, Some(200), 5, 0, c_boot, c_live, s_boot, s_live, r), (0, c_boot));
    }
}
