//! `VICTORY_ALLOC_WATCH=1` (off by default): the host device's
//! CreateCommittedResource(1) and CreateHeap(1) are counted by the code that
//! asked, so the census can say which of ours holds the host's D3D12 memory
//! (vega52: 8-10 GB of host private memory nobody accounted for).

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Mutex;

type Hr = i32;
type Committed = unsafe extern "system" fn(*mut c_void, *const c_void, u32, *const u8, u32, *const c_void, *const c_void, *mut *mut c_void) -> Hr;
type Committed1 =
    unsafe extern "system" fn(*mut c_void, *const c_void, u32, *const u8, u32, *const c_void, *const c_void, *const c_void, *mut *mut c_void) -> Hr;
type Heap = unsafe extern "system" fn(*mut c_void, *const u64, *const c_void, *mut *mut c_void) -> Hr;
type Heap1 = unsafe extern "system" fn(*mut c_void, *const u64, *const c_void, *const c_void, *mut *mut c_void) -> Hr;
type Info = unsafe extern "system" fn(*mut c_void, *mut [u64; 2], u32, u32, *const u8);

static mut COMMITTED: Option<Committed> = None;
static mut COMMITTED1: Option<Committed1> = None;
static mut HEAP: Option<Heap> = None;
static mut HEAP1: Option<Heap1> = None;
static mut INFO: Option<Info> = None;
/// Slots 48 (OpenExistingHeapFromAddress), 49 (…FromFileMapping), 81
/// (…FromAddress1), 69 (CreateCommittedResource2), 76 (…3).
static mut MORE: [usize; 5] = [0; 5];

unsafe fn heap_bytes(heap: *mut c_void) -> u64 {
    if heap.is_null() {
        return 0;
    }
    type GetDesc = unsafe extern "system" fn(*mut c_void, *mut [u64; 5]) -> *mut [u64; 5];
    let mut d = [0u64; 5];
    // SAFETY: an ID3D12Heap; slot 8 is GetDesc (struct returned by pointer).
    unsafe {
        let vt = *(heap as *const *const usize);
        std::mem::transmute::<usize, GetDesc>(*vt.add(8))(heap, &mut d);
    }
    d[0]
}

unsafe extern "system" fn open_address(this: *mut c_void, at: *const c_void, riid: *const c_void, out: *mut *mut c_void) -> Hr {
    type F = unsafe extern "system" fn(*mut c_void, *const c_void, *const c_void, *mut *mut c_void) -> Hr;
    // SAFETY: forwarded as asked.
    let hr = unsafe { std::mem::transmute::<usize, F>(MORE[0])(this, at, riid, out) };
    if hr >= 0 && !out.is_null() {
        let h = unsafe { *out };
        let bytes = unsafe { heap_bytes(h) };
        let at = note(bytes, || format!("opened address {} MB", bytes >> 20));
        track(h, at, bytes);
    }
    hr
}
unsafe extern "system" fn open_mapping(this: *mut c_void, handle: *const c_void, riid: *const c_void, out: *mut *mut c_void) -> Hr {
    type F = unsafe extern "system" fn(*mut c_void, *const c_void, *const c_void, *mut *mut c_void) -> Hr;
    // SAFETY: forwarded as asked.
    let hr = unsafe { std::mem::transmute::<usize, F>(MORE[1])(this, handle, riid, out) };
    if hr >= 0 && !out.is_null() {
        let h = unsafe { *out };
        let bytes = unsafe { heap_bytes(h) };
        let at = note(bytes, || format!("opened mapping {} MB", bytes >> 20));
        track(h, at, bytes);
    }
    hr
}
unsafe extern "system" fn open_address1(this: *mut c_void, at: *const c_void, size: usize, riid: *const c_void, out: *mut *mut c_void) -> Hr {
    type F = unsafe extern "system" fn(*mut c_void, *const c_void, usize, *const c_void, *mut *mut c_void) -> Hr;
    // SAFETY: forwarded as asked.
    let hr = unsafe { std::mem::transmute::<usize, F>(MORE[2])(this, at, size, riid, out) };
    if hr >= 0 && !out.is_null() {
        let h = unsafe { *out };
        let at = note(size as u64, || format!("opened part {} KB", size >> 10));
        track(h, at, size as u64);
    }
    hr
}
unsafe extern "system" fn committed2(
    this: *mut c_void, p: *const c_void, f: u32, d: *const u8, s: u32, c: *const c_void, session: *const c_void, riid: *const c_void, out: *mut *mut c_void,
) -> Hr {
    type F = unsafe extern "system" fn(*mut c_void, *const c_void, u32, *const u8, u32, *const c_void, *const c_void, *const c_void, *mut *mut c_void) -> Hr;
    // SAFETY: forwarded as asked.
    let hr = unsafe { std::mem::transmute::<usize, F>(MORE[3])(this, p, f, d, s, c, session, riid, out) };
    if hr >= 0 && !d.is_null() && !out.is_null() {
        let bytes = unsafe { size_of(this, d) };
        let at = note(bytes, || format!("c2 {}", desc_text(d)));
        track(unsafe { *out }, at, bytes);
    }
    hr
}
#[allow(clippy::too_many_arguments)]
unsafe extern "system" fn committed3(
    this: *mut c_void, p: *const c_void, f: u32, d: *const u8, layout: u32, c: *const c_void, session: *const c_void, n: u32, casts: *const c_void, riid: *const c_void, out: *mut *mut c_void,
) -> Hr {
    type F = unsafe extern "system" fn(*mut c_void, *const c_void, u32, *const u8, u32, *const c_void, *const c_void, u32, *const c_void, *const c_void, *mut *mut c_void) -> Hr;
    // SAFETY: forwarded as asked.
    let hr = unsafe { std::mem::transmute::<usize, F>(MORE[4])(this, p, f, d, layout, c, session, n, casts, riid, out) };
    if hr >= 0 && !d.is_null() && !out.is_null() {
        let bytes = unsafe { size_of(this, d) };
        let at = note(bytes, || format!("c3 {}", desc_text(d)));
        track(unsafe { *out }, at, bytes);
    }
    hr
}
type Any4 = unsafe extern "system" fn(*mut c_void, *const c_void, *const c_void, *mut *mut c_void) -> Hr;
type Any5 = unsafe extern "system" fn(*mut c_void, *const c_void, *const c_void, *const c_void, *mut *mut c_void) -> Hr;
/// Slots 9 (allocator), 10 (graphics), 11 (compute), 14 (descriptor heap), 47 (pipeline state).
static mut OTHER: [usize; 5] = [0; 5];
pub(crate) static COUNTS: [std::sync::atomic::AtomicU64; 6] = [const { std::sync::atomic::AtomicU64::new(0) }; 6];
macro_rules! counted {
    ($name:ident, $i:expr) => {
        unsafe extern "system" fn $name(this: *mut c_void, a: *const c_void, riid: *const c_void, out: *mut *mut c_void) -> Hr {
            COUNTS[$i].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if $i == 3 && !a.is_null() {
                // D3D12_DESCRIPTOR_HEAP_DESC: type, count.
                let n = unsafe { (a as *const u32).add(1).read_unaligned() };
                COUNTS[5].fetch_add(u64::from(n), std::sync::atomic::Ordering::Relaxed);
            }
            // SAFETY: forwarded as asked.
            unsafe { std::mem::transmute::<usize, Any4>(OTHER[$i])(this, a, riid, out) }
        }
    };
}
counted!(graphics, 1);
counted!(compute, 2);
counted!(descriptors, 3);
counted!(state, 4);
unsafe extern "system" fn allocator(this: *mut c_void, kind: *const c_void, riid: *const c_void, out: *mut *mut c_void) -> Hr {
    COUNTS[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // SAFETY: forwarded as asked (the type is passed by value).
    unsafe { std::mem::transmute::<usize, Any4>(OTHER[0])(this, kind, riid, out) }
}
#[allow(dead_code)]
type Unused = Any5;

/// Caller offset -> (count, bytes, largest, a description of the largest).
static SEEN: Mutex<Option<HashMap<usize, (u64, u64, u64, String)>>> = Mutex::new(None);

fn caller() -> usize {
    unsafe extern "system" {
        fn RtlCaptureStackBackTrace(skip: u32, n: u32, out: *mut *mut c_void, hash: *mut u32) -> u16;
    }
    let mut frames = [std::ptr::null_mut(); 4];
    // SAFETY: room for four frames.
    let n = unsafe { RtlCaptureStackBackTrace(2, 4, frames.as_mut_ptr(), std::ptr::null_mut()) };
    let base = exe_base();
    // The first frame in our own image (windows-rs wrappers inline away).
    frames[..n as usize]
        .iter()
        .map(|f| *f as usize)
        .find(|f| *f > base && *f < base + (64 << 20))
        .map_or(0, |f| f - base)
}

fn exe_base() -> usize {
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    }
    // SAFETY: the running image.
    unsafe { GetModuleHandleW(std::ptr::null()) as usize }
}

/// Live bytes by caller: a tracker object rides on each resource as its
/// private data and takes its bytes off when the resource goes.
static LIVE: Mutex<Option<HashMap<usize, (u64, u64)>>> = Mutex::new(None);

#[repr(C)]
struct Tracker {
    vtbl: *const [*const (); 3],
    refs: std::sync::atomic::AtomicU32,
    at: usize,
    bytes: u64,
}
struct Vtbl([*const (); 3]);
// SAFETY: function pointers only.
unsafe impl Sync for Vtbl {}
static TRACKER_VTBL: Vtbl = Vtbl([t_query as *const (), t_add as *const (), t_release as *const ()]);
unsafe extern "system" fn t_query(_: *mut Tracker, _: *const c_void, out: *mut *mut c_void) -> Hr {
    // SAFETY: an out pointer.
    unsafe { *out = std::ptr::null_mut() };
    0x8000_4002u32 as i32
}
unsafe extern "system" fn t_add(t: *mut Tracker) -> u32 {
    // SAFETY: a live tracker.
    unsafe { (*t).refs.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1 }
}
unsafe extern "system" fn t_release(t: *mut Tracker) -> u32 {
    // SAFETY: a live tracker.
    let left = unsafe { (*t).refs.fetch_sub(1, std::sync::atomic::Ordering::AcqRel) - 1 };
    if left == 0 {
        // SAFETY: made by Box in `track`, last reference.
        let t = unsafe { Box::from_raw(t) };
        let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(e) = live.get_or_insert_with(HashMap::new).get_mut(&t.at) {
            e.0 = e.0.saturating_sub(1);
            e.1 = e.1.saturating_sub(t.bytes);
        }
    }
    left
}
const TRACK_GUID: [u8; 16] = [0x7a, 0x1c, 0x5e, 0x9d, 0x3b, 0x42, 0x4f, 0x11, 0x9a, 0x77, 0x10, 0x2c, 0x5d, 0x6e, 0x8f, 0x31];

fn track(object: *mut c_void, at: usize, bytes: u64) {
    if object.is_null() {
        return;
    }
    {
        let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
        let e = live.get_or_insert_with(HashMap::new).entry(at).or_insert((0, 0));
        e.0 += 1;
        e.1 += bytes;
    }
    let t = Box::into_raw(Box::new(Tracker { vtbl: &TRACKER_VTBL.0, refs: std::sync::atomic::AtomicU32::new(1), at, bytes }));
    type SetIface = unsafe extern "system" fn(*mut c_void, *const [u8; 16], *mut c_void) -> Hr;
    // SAFETY: an ID3D12Object; slot 5 is SetPrivateDataInterface, which takes
    // its own reference to the tracker.
    unsafe {
        let vt = *(object as *const *const usize);
        let set = std::mem::transmute::<usize, SetIface>(*vt.add(5));
        set(object, &TRACK_GUID, t.cast());
        t_release(t);
    }
}

fn note(bytes: u64, what: impl FnOnce() -> String) -> usize {
    let at = caller();
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    let e = seen.get_or_insert_with(HashMap::new).entry(at).or_insert((0, 0, 0, String::new()));
    e.0 += 1;
    e.1 += bytes;
    if bytes > e.2 {
        e.2 = bytes;
        e.3 = what();
    }
    at
}

fn desc_text(d: *const u8) -> String {
    // SAFETY: a D3D12_RESOURCE_DESC.
    unsafe {
        let r = |o: usize| d.add(o);
        format!(
            "dim{} {}x{}x{} mips{} fmt{} flags{:#x}",
            (r(0) as *const u32).read_unaligned(),
            (r(16) as *const u64).read_unaligned(),
            (r(24) as *const u32).read_unaligned(),
            (r(28) as *const u16).read_unaligned(),
            (r(30) as *const u16).read_unaligned(),
            (r(32) as *const u32).read_unaligned(),
            (r(48) as *const u32).read_unaligned()
        )
    }
}

unsafe fn size_of(this: *mut c_void, desc: *const u8) -> u64 {
    let mut info = [0u64; 2];
    // SAFETY: the device's own method on its own description.
    unsafe {
        if let Some(f) = INFO {
            f(this, &mut info, 0, 1, desc);
        }
    }
    if info[0] == u64::MAX { 0 } else { info[0] }
}

unsafe extern "system" fn committed(
    this: *mut c_void,
    p: *const c_void,
    f: u32,
    d: *const u8,
    s: u32,
    c: *const c_void,
    riid: *const c_void,
    out: *mut *mut c_void,
) -> Hr {
    // SAFETY: forwarded as asked.
    let hr = unsafe { COMMITTED.unwrap()(this, p, f, d, s, c, riid, out) };
    if hr >= 0 && !d.is_null() {
        let bytes = unsafe { size_of(this, d) };
        let at = note(bytes, || desc_text(d));
        if !out.is_null() {
            track(unsafe { *out }, at, bytes);
        }
    }
    hr
}

unsafe extern "system" fn committed1(
    this: *mut c_void,
    p: *const c_void,
    f: u32,
    d: *const u8,
    s: u32,
    c: *const c_void,
    session: *const c_void,
    riid: *const c_void,
    out: *mut *mut c_void,
) -> Hr {
    // SAFETY: forwarded as asked.
    let hr = unsafe { COMMITTED1.unwrap()(this, p, f, d, s, c, session, riid, out) };
    if hr >= 0 && !d.is_null() {
        let bytes = unsafe { size_of(this, d) };
        let at = note(bytes, || desc_text(d));
        if !out.is_null() {
            track(unsafe { *out }, at, bytes);
        }
    }
    hr
}

unsafe extern "system" fn heap(this: *mut c_void, d: *const u64, riid: *const c_void, out: *mut *mut c_void) -> Hr {
    // SAFETY: forwarded as asked.
    let hr = unsafe { HEAP.unwrap()(this, d, riid, out) };
    if hr >= 0 && !d.is_null() {
        let bytes = unsafe { d.read_unaligned() };
        let at = note(bytes, || format!("heap {} MB", bytes >> 20));
        if !out.is_null() {
            track(unsafe { *out }, at, bytes);
        }
    }
    hr
}

unsafe extern "system" fn heap1(this: *mut c_void, d: *const u64, session: *const c_void, riid: *const c_void, out: *mut *mut c_void) -> Hr {
    // SAFETY: forwarded as asked.
    let hr = unsafe { HEAP1.unwrap()(this, d, session, riid, out) };
    if hr >= 0 && !d.is_null() {
        let bytes = unsafe { d.read_unaligned() };
        let at = note(bytes, || format!("heap1 {} MB", bytes >> 20));
        if !out.is_null() {
            track(unsafe { *out }, at, bytes);
        }
    }
    hr
}

/// Hooks the device's vtable (shared by every device of the runtime) once.
pub(crate) fn install(device: *mut c_void) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    if !std::env::var_os("VICTORY_ALLOC_WATCH").is_some_and(|v| v == "1") {
        return;
    }
    ONCE.call_once(|| {
        use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};
        // SAFETY: a live COM object's vtable; the slots are those of
        // ID3D12Device (25, 27, 28) and ID3D12Device4 (53, 54).
        unsafe {
            let vt = *(device as *const *mut usize);
            let mut was = 0;
            if VirtualProtect(vt.cast(), 96 * 8, PAGE_READWRITE, &mut was) == 0 {
                tracing::warn!("alloc watch: the vtable could not be written");
                return;
            }
            INFO = Some(std::mem::transmute::<usize, Info>(*vt.add(25)));
            COMMITTED = Some(std::mem::transmute::<usize, Committed>(*vt.add(27)));
            HEAP = Some(std::mem::transmute::<usize, Heap>(*vt.add(28)));
            COMMITTED1 = Some(std::mem::transmute::<usize, Committed1>(*vt.add(53)));
            HEAP1 = Some(std::mem::transmute::<usize, Heap1>(*vt.add(54)));
            for (i, slot) in [9usize, 10, 11, 14, 47].into_iter().enumerate() {
                OTHER[i] = *vt.add(slot);
            }
            *vt.add(9) = allocator as usize;
            *vt.add(10) = graphics as usize;
            *vt.add(11) = compute as usize;
            *vt.add(14) = descriptors as usize;
            *vt.add(47) = state as usize;
            for (i, slot) in [48usize, 49, 81, 69, 76].into_iter().enumerate() {
                MORE[i] = *vt.add(slot);
            }
            *vt.add(48) = open_address as usize;
            *vt.add(49) = open_mapping as usize;
            *vt.add(81) = open_address1 as usize;
            *vt.add(69) = committed2 as usize;
            *vt.add(76) = committed3 as usize;
            *vt.add(27) = committed as usize;
            *vt.add(28) = heap as usize;
            *vt.add(53) = committed1 as usize;
            *vt.add(54) = heap1 as usize;
            VirtualProtect(vt.cast(), 96 * 8, was, &mut was);
        }
        tracing::info!("alloc watch: host device allocations counted by caller");
        std::thread::spawn(|| {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(20));
                {
                    let live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(map) = live.as_ref() {
                        let mut all: Vec<_> = map.iter().filter(|(_, v)| v.1 > 0).collect();
                        all.sort_by_key(|(_, v)| std::cmp::Reverse(v.1));
                        let total: u64 = all.iter().map(|(_, v)| v.1).sum();
                        let top = all.iter().take(12).map(|(at, v)| format!("exe+{:#x}:{}MB/{}n", at, v.1 >> 20, v.0)).collect::<Vec<_>>().join(" | ");
                        tracing::info!(live_mb = total >> 20, "alloc watch, alive now: {top}");
                    }
                }
                let seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
                let Some(map) = seen.as_ref() else { continue };
                let mut all: Vec<_> = map.iter().collect();
                all.sort_by_key(|(_, v)| std::cmp::Reverse(v.1));
                let total: u64 = all.iter().map(|(_, v)| v.1).sum();
                let top = all
                    .iter()
                    .take(14)
                    .map(|(at, v)| format!("exe+{:#x}:{}MB/{}n max {}MB [{}]", at, v.1 >> 20, v.0, v.2 >> 20, v.3))
                    .collect::<Vec<_>>()
                    .join(" | ");
                if let Some([[lb, lu, ..], [sb, su, ..]]) = crate::host::host().and_then(|h| h.video_memory_groups()) {
                    tracing::info!(
                        local_budget_mb = lb >> 20,
                        local_used_mb = lu >> 20,
                        shared_budget_mb = sb >> 20,
                        shared_used_mb = su >> 20,
                        "alloc watch, the card's budget"
                    );
                }
                let c = COUNTS.each_ref().map(|c| c.load(std::sync::atomic::Ordering::Relaxed));
                tracing::info!(allocators = c[0], graphics = c[1], compute = c[2], descriptor_heaps = c[3], descriptors = c[5], pipeline_states = c[4], "alloc watch, other objects made");
                tracing::info!(total_mb = total >> 20, "alloc watch (made, not net of releases): {top}");
            }
        });
    });
}
