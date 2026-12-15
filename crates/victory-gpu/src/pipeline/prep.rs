//! Portable pipeline preparation controller (`Waiting` / `SkippedBackground` / `Done`).
//!
//! Designed as a self-contained state machine so the exact same controller can
//! be used in both `victory-gpu` and `larp-oldwolf`:
//! - At boot, when used pipelines are queued for precompilation, the controller
//!   enters [`PrepState::Waiting`] and holds title input ([`holding_input`])
//!   while displaying on-screen progress and a `"Skip waiting (Enter / A)"`
//!   prompt.
//! - Pressing Enter / A calls [`request_skip`], transitioning to
//!   [`PrepState::SkippedBackground`]: title input is released immediately,
//!   remaining pipelines continue compiling on low-priority background workers,
//!   and in-world non-lasting draws use the per-frame wait budget.
//! - From the Mod Menu, the player can toggle background preparation
//!   ([`set_background_enabled`]) or choose `"Finish preparing pipelines now"`
//!   ([`request_resume_wait`]), returning to [`PrepState::Waiting`] with the
//!   same progress screen until remaining pipelines finish.
//! - Respects AMD's ~4 GB `DxCache` eviction cap (`VICTORY_DXCACHE_CAP_MB`,
//!   default `3500` MiB; `0` disables) so boot warming never evicts hot ISA
//!   entries on Polaris GPUs.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Portable lifecycle state of the boot / on-demand pipeline preparation controller.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum PrepState {
    /// Not started (no used pipelines to warm, or boot warm disabled).
    Idle = 0,
    /// Holding title input while preparing pipelines with on-screen progress
    /// and a skip prompt.
    Waiting = 1,
    /// User skipped the full wait; title has input and remaining pipelines
    /// compile in the background (when [`background_enabled`] is true).
    SkippedBackground = 2,
    /// All queued preparation pipelines finished (or stopped at the DxCache cap).
    Done = 3,
}

impl PrepState {
    fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Waiting,
            2 => Self::SkippedBackground,
            3 => Self::Done,
            _ => Self::Idle,
        }
    }

    /// Short machine-readable tag written to `pipeprep.txt` for the Mod Menu.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Waiting => "waiting",
            Self::SkippedBackground => "background",
            Self::Done => "done",
        }
    }
}

/// Snapshot of preparation progress for the on-screen overlay and Mod Menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrepSnapshot {
    pub state: PrepState,
    pub made: u64,
    pub total: u64,
    pub pending: u64,
    pub listing_done: bool,
    pub eta_secs: Option<u64>,
    pub bg_enabled: bool,
    pub dxcache_mb: u64,
    pub dxcache_capped: bool,
}

/// Default AMD `DxCache` soft cap in MiB (Polaris evicts around ~4 GB).
pub(crate) const DEFAULT_DXCACHE_CAP_MB: u64 = 3500;

/// Portable state container for one pipeline preparation session.
pub struct Controller {
    state: AtomicU8,
    total: AtomicU64,
    made: AtomicU64,
    listing_done: AtomicBool,
    bg_enabled: AtomicBool,
    dxcache_mb: AtomicU64,
    dxcache_capped: AtomicBool,
    /// Monotonic token of the last `@pipeprep_finish=<N>` / `@pipeprep_skip=<N>` applied.
    last_finish_token: AtomicU64,
    last_skip_token: AtomicU64,
    /// The boot wait was let go once only slow pipelines were left
    /// ([`Controller::release_for_slow`]); a resumed wait is never let go so.
    released_slow: AtomicBool,
    /// Rate anchor for cheap ETA estimation (`(started, made_at_start)`).
    rate: Mutex<Option<(Instant, u64)>>,
    /// Throttle for status-file writes beside `VICTORY_SKIP_FILE`.
    last_status_write: Mutex<Option<Instant>>,
}

impl Controller {
    pub const fn new() -> Self {
        Self {
            state: AtomicU8::new(PrepState::Idle as u8),
            total: AtomicU64::new(0),
            made: AtomicU64::new(0),
            listing_done: AtomicBool::new(false),
            bg_enabled: AtomicBool::new(true),
            dxcache_mb: AtomicU64::new(0),
            dxcache_capped: AtomicBool::new(false),
            last_finish_token: AtomicU64::new(0),
            last_skip_token: AtomicU64::new(0),
            released_slow: AtomicBool::new(false),
            rate: Mutex::new(None),
            last_status_write: Mutex::new(None),
        }
    }

    #[inline]
    pub fn state(&self) -> PrepState {
        PrepState::from_u8(self.state.load(Ordering::Acquire))
    }

    #[inline]
    pub fn holding_input(&self) -> bool {
        self.state() == PrepState::Waiting
    }

    #[inline]
    pub fn listing_done(&self) -> bool {
        self.listing_done.load(Ordering::Acquire)
    }

    #[inline]
    pub fn background_enabled(&self) -> bool {
        self.bg_enabled.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn dxcache_capped(&self) -> bool {
        self.dxcache_capped.load(Ordering::Relaxed)
    }

    /// Starts boot preparation in [`PrepState::Waiting`].
    pub fn begin_waiting(&self) {
        self.total.store(0, Ordering::Relaxed);
        self.made.store(0, Ordering::Relaxed);
        self.listing_done.store(false, Ordering::Release);
        self.dxcache_capped.store(false, Ordering::Relaxed);
        *self.rate.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), 0));
        self.state.store(PrepState::Waiting as u8, Ordering::Release);
    }

    /// Records `n` pipelines added to the preparation batch.
    pub fn add_total(&self, n: u64) {
        if n > 0 {
            self.total.fetch_add(n, Ordering::Relaxed);
        }
    }

    /// Marks the listing pass complete; if zero pipelines were queued or all
    /// already finished, transitions straight to [`PrepState::Done`].
    pub fn finish_listing(&self) {
        self.listing_done.store(true, Ordering::Release);
        self.maybe_complete();
    }

    /// Records one preparation pipeline finished (compiled or loaded from cache).
    pub fn note_finished(&self) {
        self.made.fetch_add(1, Ordering::Relaxed);
        self.maybe_complete();
    }

    /// Marks preparation halted due to the AMD `DxCache` size cap so remaining
    /// unqueued items are skipped and `Waiting` ends cleanly.
    pub fn mark_dxcache_capped(&self, current_mb: u64) {
        self.dxcache_mb.store(current_mb, Ordering::Relaxed);
        self.dxcache_capped.store(true, Ordering::Release);
        self.listing_done.store(true, Ordering::Release);
        self.maybe_complete();
    }

    pub fn set_dxcache_mb(&self, current_mb: u64) {
        self.dxcache_mb.store(current_mb, Ordering::Relaxed);
    }

    fn maybe_complete(&self) {
        if !self.listing_done.load(Ordering::Acquire) {
            return;
        }
        let total = self.total.load(Ordering::Relaxed);
        let made = self.made.load(Ordering::Relaxed);
        if made >= total {
            let prev = self.state();
            if matches!(prev, PrepState::Waiting | PrepState::SkippedBackground)
                && self
                    .state
                    .compare_exchange(prev as u8, PrepState::Done as u8, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
            {
                tracing::info!(
                    made,
                    total,
                    from = prev.as_str(),
                    dxcache_mb = self.dxcache_mb.load(Ordering::Relaxed),
                    capped = self.dxcache_capped.load(Ordering::Relaxed),
                    "pipelines: boot preparation finished"
                );
            }
        }
    }

    /// Player pressed Skip (Enter / A): releases title input immediately while
    /// keeping remaining pipelines compiling in the background.
    /// Returns `true` if the state transitioned from `Waiting` to `SkippedBackground`.
    pub fn request_skip(&self) -> bool {
        if self
            .state
            .compare_exchange(
                PrepState::Waiting as u8,
                PrepState::SkippedBackground as u8,
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .is_ok()
        {
            let snap = self.snapshot();
            tracing::info!(
                made = snap.made,
                total = snap.total,
                pending = snap.pending,
                bg_enabled = snap.bg_enabled,
                "pipelines: boot wait skipped by user; continuing in background"
            );
            return true;
        }
        false
    }

    /// The boot wait lets go of title input once only pipelines on the slow
    /// list are left (`crate::pipeline::make` `next`), once per run: they go
    /// on in the background, as after a skip. Not for a wait resumed from the
    /// Mod Menu (the player asked for all of them). True if it let go.
    pub fn release_for_slow(&self, slow_left: usize) -> bool {
        if self.released_slow.swap(true, Ordering::AcqRel) {
            return false;
        }
        if self
            .state
            .compare_exchange(
                PrepState::Waiting as u8,
                PrepState::SkippedBackground as u8,
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .is_ok()
        {
            let snap = self.snapshot();
            tracing::info!(
                made = snap.made,
                total = snap.total,
                slow_left,
                "pipelines: boot wait let go, only slow pipelines left; they continue in the background (VICTORY_BOOT_SKIP_SLOW=0: wait for all)"
            );
            return true;
        }
        false
    }

    /// Mod Menu action `"Finish preparing pipelines now"`: returns to
    /// [`PrepState::Waiting`] (holding input and showing the progress screen)
    /// if pipelines are still pending. Returns `true` if resumed.
    pub fn request_resume_wait(&self) -> bool {
        let snap = self.snapshot();
        if snap.pending == 0 && snap.listing_done {
            return false;
        }
        // The player asked for all of them: never let go for slow ones now.
        self.released_slow.store(true, Ordering::Release);
        if self
            .state
            .compare_exchange(
                PrepState::SkippedBackground as u8,
                PrepState::Waiting as u8,
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .is_ok()
        {
            // Ensure background workers are unpaused while explicitly waiting.
            self.bg_enabled.store(true, Ordering::Release);
            let made = self.made.load(Ordering::Relaxed);
            *self.rate.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), made));
            tracing::info!(
                made,
                total = snap.total,
                pending = snap.pending,
                "pipelines: resumed full preparation wait from Mod Menu"
            );
            return true;
        }
        false
    }

    /// Toggles whether background preparation workers keep compiling while in
    /// [`PrepState::SkippedBackground`]. Returns `true` if the value changed.
    pub fn set_background_enabled(&self, enabled: bool) -> bool {
        let prev = self.bg_enabled.swap(enabled, Ordering::AcqRel);
        if prev != enabled {
            tracing::info!(
                enabled,
                state = self.state().as_str(),
                "pipelines: background preparation toggled (@pipeprep_bg)"
            );
            return true;
        }
        false
    }

    /// Whether workers should pop background (`EARLY`/`SLOW`) preparation jobs now.
    #[inline]
    pub fn workers_may_take_background(&self) -> bool {
        match self.state() {
            PrepState::Waiting => true,
            PrepState::SkippedBackground => self.background_enabled(),
            PrepState::Idle | PrepState::Done => self.background_enabled(),
        }
    }

    /// Cheap, lock-minimal snapshot for UI and Mod Menu.
    pub fn snapshot(&self) -> PrepSnapshot {
        let state = self.state();
        let total = self.total.load(Ordering::Relaxed);
        let made = self.made.load(Ordering::Relaxed).min(total.max(self.made.load(Ordering::Relaxed)));
        let pending = total.saturating_sub(made);
        let listing_done = self.listing_done.load(Ordering::Acquire);
        let eta_secs = if pending > 0 && (state == PrepState::Waiting || (state == PrepState::SkippedBackground && self.background_enabled())) {
            let anchor = *self.rate.lock().unwrap_or_else(|e| e.into_inner());
            anchor.and_then(|(started, start_made)| {
                let elapsed = started.elapsed().as_secs_f64();
                let delta = made.saturating_sub(start_made);
                if elapsed >= 1.0 && delta >= 8 {
                    let rate = delta as f64 / elapsed;
                    if rate > 0.01 {
                        return Some(((pending as f64 / rate).ceil() as u64).min(9999));
                    }
                }
                None
            })
        } else {
            None
        };
        PrepSnapshot {
            state,
            made,
            total,
            pending,
            listing_done,
            eta_secs,
            bg_enabled: self.background_enabled(),
            dxcache_mb: self.dxcache_mb.load(Ordering::Relaxed),
            dxcache_capped: self.dxcache_capped(),
        }
    }

    /// Applies `@pipeprep_bg=0|1`, `@pipeprep_finish=<token>`, and
    /// `@pipeprep_skip=<token>` directives from `skip.txt`.
    /// Returns `true` if workers should be woken.
    pub fn apply_live_directives(&self, text: &str) -> bool {
        let mut wake = false;
        let mut bg_override: Option<bool> = None;
        let mut finish_token: Option<u64> = None;
        let mut skip_token: Option<u64> = None;
        for line in text.lines() {
            let Some(rest) = line.trim().strip_prefix('@') else { continue };
            let Some((k, v)) = rest.split_once('=') else { continue };
            let k = k.trim();
            let v = v.trim();
            if k.eq_ignore_ascii_case("pipeprep_bg") {
                bg_override = match v {
                    "1" | "on" | "true" => Some(true),
                    "0" | "off" | "false" => Some(false),
                    _ => bg_override,
                };
            } else if k.eq_ignore_ascii_case("pipeprep_finish") {
                if let Ok(tok) = v.parse::<u64>()
                    && tok > 0
                {
                    finish_token = Some(tok);
                }
            } else if k.eq_ignore_ascii_case("pipeprep_skip")
                && let Ok(tok) = v.parse::<u64>()
                && tok > 0
            {
                skip_token = Some(tok);
            }
        }
        if let Some(bg) = bg_override
            && self.set_background_enabled(bg)
            && bg
        {
            wake = true;
        }
        if let Some(tok) = finish_token {
            let prev = self.last_finish_token.load(Ordering::Relaxed);
            if tok > prev && self.last_finish_token.compare_exchange(prev, tok, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                // Ignore a stale token that was already sitting in skip.txt at boot (prev == 0 and state != SkippedBackground).
                if prev != 0 || self.state() == PrepState::SkippedBackground {
                    if self.request_resume_wait() {
                        wake = true;
                    }
                }
            }
        }
        if let Some(tok) = skip_token {
            let prev = self.last_skip_token.load(Ordering::Relaxed);
            if tok > prev && self.last_skip_token.compare_exchange(prev, tok, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                if prev != 0 || self.state() == PrepState::Waiting {
                    self.request_skip();
                }
            }
        }
        wake
    }
}

/// Global controller instance for the running process.
static CONTROLLER: Controller = Controller::new();

#[inline]
pub fn controller() -> &'static Controller {
    &CONTROLLER
}

#[inline]
pub fn state() -> PrepState {
    CONTROLLER.state()
}

#[inline]
pub fn holding_input() -> bool {
    CONTROLLER.holding_input()
}

pub fn snapshot() -> PrepSnapshot {
    CONTROLLER.snapshot()
}

pub fn request_skip() -> bool {
    let changed = CONTROLLER.request_skip();
    if changed {
        write_status_file(true);
    }
    changed
}

pub fn request_resume_wait() -> bool {
    let changed = CONTROLLER.request_resume_wait();
    if changed {
        super::make::wake_workers();
        write_status_file(true);
    }
    changed
}

pub fn set_background_enabled(enabled: bool) {
    let changed = CONTROLLER.set_background_enabled(enabled);
    if changed {
        if enabled {
            super::make::wake_workers();
        }
        write_status_file(true);
    }
}

pub(crate) fn read_live(text: &str) {
    if CONTROLLER.apply_live_directives(text) {
        super::make::wake_workers();
    }
    write_status_file(false);
}

/// Whether boot-time precompile of the used pipeline set (`early-pipelines.txt`
/// intersected with `known-pipelines.bin`) is enabled (`VICTORY_BOOT_WARM`).
/// - Explicit `VICTORY_BOOT_WARM=0` / `off` / `false`: OFF everywhere.
/// - Explicit `VICTORY_BOOT_WARM=1` / `on` / `true`: ON everywhere.
/// - Unset: ON on non-DXR / emulated-mesh hosts (RX 580 / Polaris) unless
///   `VICTORY_EARLY_PIPELINES=0` (4 GB VRAM profile).
pub(crate) fn boot_warm_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        if let Ok(raw) = std::env::var("VICTORY_BOOT_WARM") {
            let trimmed = raw.trim().to_ascii_lowercase();
            let on = !matches!(trimmed.as_str(), "0" | "off" | "false" | "no");
            tracing::info!(on, raw = %raw, "pipelines: boot-time used-set precompile (VICTORY_BOOT_WARM)");
            return on;
        }
        if std::env::var_os("VICTORY_EARLY_PIPELINES").is_some_and(|v| v == "0") {
            tracing::info!("pipelines: boot-time precompile off (VICTORY_EARLY_PIPELINES=0)");
            return false;
        }
        let on = victory_shader::emit::emulate_mesh();
        tracing::info!(
            on,
            default = true,
            "pipelines: boot-time used-set precompile (VICTORY_BOOT_WARM=0 disables)"
        );
        on
    })
}

/// AMD `DxCache` soft cap in MiB (`VICTORY_DXCACHE_CAP_MB`, default `3500`;
/// `0` disables the cap).
pub(crate) fn dxcache_cap_mb() -> u64 {
    static CAP: OnceLock<u64> = OnceLock::new();
    *CAP.get_or_init(|| {
        std::env::var("VICTORY_DXCACHE_CAP_MB")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(DEFAULT_DXCACHE_CAP_MB)
    })
}

/// Measures `%LOCALAPPDATA%\AMD\DxcCache` (the D3D12 cache; `DxCache` is D3D11's, 12-09) total size in MiB (`None` if directory
/// does not exist, e.g. on non-AMD GPUs).
pub(crate) fn measure_amd_dxcache_mb() -> Option<u64> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    let dir = PathBuf::from(local).join("AMD").join("DxcCache");
    let entries = std::fs::read_dir(&dir).ok()?;
    let mut total_bytes = 0u64;
    for entry in entries.flatten() {
        if let Ok(meta) = entry.metadata()
            && meta.is_file()
        {
            total_bytes = total_bytes.saturating_add(meta.len());
        }
    }
    Some(total_bytes >> 20)
}

/// Checks AMD `DxCache` against [`dxcache_cap_mb`], updating the controller's
/// `dxcache_mb` counter. Returns `Some(current_mb)` if the cap is reached.
pub(crate) fn check_dxcache_cap() -> Option<u64> {
    let cap = dxcache_cap_mb();
    let current = measure_amd_dxcache_mb()?;
    CONTROLLER.set_dxcache_mb(current);
    if cap > 0 && current >= cap {
        Some(current)
    } else {
        None
    }
}

/// Path of the status file read by the Mod Menu (`%LOCALAPPDATA%\victory-rx580\pipeprep.txt`).
fn status_file_path() -> Option<PathBuf> {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    PATH.get_or_init(|| {
        if let Some(skip) = std::env::var_os("VICTORY_SKIP_FILE").filter(|v| !v.is_empty()) {
            let p = PathBuf::from(skip);
            if let Some(parent) = p.parent() {
                return Some(parent.join("pipeprep.txt"));
            }
        }
        std::env::var_os("LOCALAPPDATA")
            .map(|la| PathBuf::from(la).join("victory-rx580").join("pipeprep.txt"))
    })
    .clone()
}

/// Atomically writes the current controller snapshot to `pipeprep.txt` for the
/// Mod Menu (throttled to 500 ms unless `force` is true).
pub(crate) fn write_status_file(force: bool) {
    let Some(path) = status_file_path() else { return };
    {
        let mut last = CONTROLLER.last_status_write.lock().unwrap_or_else(|e| e.into_inner());
        if !force && last.is_some_and(|t| t.elapsed() < Duration::from_millis(500)) {
            return;
        }
        *last = Some(Instant::now());
    }
    let snap = CONTROLLER.snapshot();
    let eta = snap.eta_secs.map_or_else(|| "-1".to_owned(), |s| s.to_string());
    let text = format!(
        "state={}\nmade={}\ntotal={}\npending={}\neta_s={}\nbg={}\ndxcache_mb={}\ncapped={}\n",
        snap.state.as_str(),
        snap.made,
        snap.total,
        snap.pending,
        eta,
        u8::from(snap.bg_enabled),
        snap.dxcache_mb,
        u8::from(snap.dxcache_capped),
    );
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, text.as_bytes()).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_machine_skip_resume_and_complete() {
        let c = Controller::new();
        assert_eq!(c.state(), PrepState::Idle);
        assert!(!c.holding_input());

        c.begin_waiting();
        assert_eq!(c.state(), PrepState::Waiting);
        assert!(c.holding_input());
        c.add_total(100);
        c.finish_listing();
        for _ in 0..25 {
            c.note_finished();
        }
        let s = c.snapshot();
        assert_eq!((s.state, s.made, s.total, s.pending), (PrepState::Waiting, 25, 100, 75));

        // Skip releases input immediately; workers keep background compiling.
        assert!(c.request_skip());
        assert!(!c.request_skip()); // idempotent
        assert_eq!(c.state(), PrepState::SkippedBackground);
        assert!(!c.holding_input());
        assert!(c.workers_may_take_background());

        // Toggle background prep OFF/ON.
        assert!(c.set_background_enabled(false));
        assert!(!c.workers_may_take_background());
        assert!(c.set_background_enabled(true));
        assert!(c.workers_may_take_background());

        // Resume full wait from Mod Menu re-engages Waiting and holding_input.
        assert!(c.request_resume_wait());
        assert_eq!(c.state(), PrepState::Waiting);
        assert!(c.holding_input());

        // Finishing all remaining transitions to Done.
        for _ in 0..75 {
            c.note_finished();
        }
        assert_eq!(c.state(), PrepState::Done);
        assert!(!c.holding_input());
        assert!(!c.request_resume_wait());
    }

    #[test]
    fn live_directives_toggle_bg_and_trigger_resume_once() {
        let c = Controller::new();
        c.begin_waiting();
        c.add_total(10);
        c.finish_listing();
        c.request_skip();

        assert!(!c.apply_live_directives("@pipeprep_bg=0\n"));
        assert!(!c.background_enabled());

        assert!(c.apply_live_directives("@pipeprep_bg=0\n@pipeprep_finish=1001\n"));
        assert_eq!(c.state(), PrepState::Waiting);
        assert!(c.background_enabled());

        // Skipping again while skip.txt still has @pipeprep_finish=1001 must NOT re-trigger Waiting.
        assert!(c.request_skip());
        assert!(!c.apply_live_directives("@pipeprep_bg=1\n@pipeprep_finish=1001\n"));
        assert_eq!(c.state(), PrepState::SkippedBackground);

        // A newer token re-triggers Waiting.
        assert!(c.apply_live_directives("@pipeprep_finish=1002\n"));
        assert_eq!(c.state(), PrepState::Waiting);
    }

    #[test]
    fn dxcache_cap_stops_wait_cleanly() {
        let c = Controller::new();
        c.begin_waiting();
        c.add_total(10);
        for _ in 0..10 {
            c.note_finished();
        }
        c.mark_dxcache_capped(3600);
        assert!(c.dxcache_capped());
        assert_eq!(c.state(), PrepState::Done);
        assert!(!c.holding_input());
    }
}
