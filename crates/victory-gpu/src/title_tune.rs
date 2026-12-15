//! The title's distance values given while it runs: lines `@small_cull=`,
//! `@lod_scale=` and `@veh_cut=` of the file `VICTORY_SKIP_FILE` names.
//!
//! The launcher's quality patches (`VICTORY_PATCH`) turn the title's
//! settings function into `mov dword [value], imm`: each settings round
//! writes the launcher's constant again, so a write of the value alone (what
//! the mod menu did from outside) was undone within about a second (12-08:
//! the memory still read 3.5 after the menu set small object culling). Here
//! the engine writes both the value and the patched constant, checking the
//! patched instruction's first bytes first. Without the patch only the value
//! is written (the title's own settings round may put its value back).

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

/// Where the title's main image is mapped (set by the HLE runtime).
static TITLE_BASE: AtomicUsize = AtomicUsize::new(0);

/// Records the title's main image base; values given before it are applied now.
pub fn set_title_base(base: usize) {
    TITLE_BASE.store(base, Relaxed);
    for tune in &TUNES {
        let bits = tune.given.load(Relaxed);
        if bits != NONE {
            apply(tune, f32::from_bits(bits));
        }
    }
}

const NONE: u32 = u32::MAX;

struct Tune {
    /// The live line's name (`@<name>=<value>`).
    name: &'static str,
    /// The title's value (image offset).
    value: usize,
    /// The patched constant (image offset) and the patched instruction's
    /// first bytes, which must be there before the constant is written.
    imm: usize,
    head_at: usize,
    head: &'static [u8],
    /// Accepted range.
    min: f32,
    max: f32,
    /// The value last given (bits; `NONE`: none).
    given: AtomicU32,
}

static TUNES: [Tune; 3] = [
    // Small object culling: lower = more small objects drawn (launcher 3.5).
    Tune {
        name: "small_cull",
        value: 0x684984c,
        imm: 0x2243657,
        head_at: 0x2243651,
        head: &[0xc7, 0x05, 0xf1, 0x61, 0x60, 0x04],
        min: 0.0,
        max: 16.0,
        given: AtomicU32::new(NONE),
    },
    // Object detail distance (LOD scale; launcher 1.0).
    Tune {
        name: "lod_scale",
        value: 0xa15e200,
        imm: 0x224360b,
        head_at: 0x224360f,
        head: &[0x89, 0x05, 0xeb, 0xab, 0xf1, 0x07],
        min: 0.01,
        max: 4.0,
        given: AtomicU32::new(NONE),
    },
    // Vehicle detail cut (launcher 1.5).
    Tune {
        name: "veh_cut",
        value: 0x8fe0850,
        imm: 0x2243726,
        head_at: 0x2243720,
        head: &[0xc7, 0x05, 0x26, 0xd1, 0xd9, 0x06],
        min: 0.0,
        max: 8.0,
        given: AtomicU32::new(NONE),
    },
];

/// Reads the lines `@small_cull=`, `@lod_scale=`, `@veh_cut=` of `text` and
/// writes a value that changed. A line taken out leaves the last value.
pub(crate) fn read_live(text: &str) {
    for tune in &TUNES {
        let prefix = tune.name;
        let given = text.lines().find_map(|l| {
            l.trim().strip_prefix('@')?.strip_prefix(prefix)?.strip_prefix('=')?.trim().parse::<f32>().ok()
        });
        let Some(v) = given.filter(|v| v.is_finite() && (tune.min..=tune.max).contains(v)) else {
            continue;
        };
        if tune.given.swap(v.to_bits(), Relaxed) == v.to_bits() {
            continue;
        }
        apply(tune, v);
    }
}

fn apply(tune: &Tune, v: f32) {
    let base = TITLE_BASE.load(Relaxed);
    if base == 0 {
        return;
    }
    let bytes = v.to_le_bytes();
    // SAFETY: offsets inside the title's mapped image; the head is compared
    // before code is written, and the code page is made writable for the write.
    let patched = unsafe { write_code_if(base + tune.head_at, tune.head, base + tune.imm, &bytes) };
    let value = unsafe { write_data(base + tune.value, &bytes) };
    tracing::info!(
        name = tune.name,
        value = v,
        value_written = value,
        constant_written = patched,
        "title value given while it runs (@{}): constant_written=false means the launcher's patch is not there and the title may put its own value back",
        tune.name
    );
}

#[cfg(windows)]
unsafe fn write_code_if(head_at: usize, head: &[u8], at: usize, bytes: &[u8]) -> bool {
    use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, VirtualProtect};
    // SAFETY: the caller's offsets are inside the mapped image.
    let found = unsafe { std::slice::from_raw_parts(head_at as *const u8, head.len()) };
    if found != head {
        return false;
    }
    let mut old = 0u32;
    // SAFETY: a page of the mapped image; protection restored after.
    unsafe {
        if VirtualProtect(at as *const _, bytes.len(), PAGE_EXECUTE_READWRITE, &mut old) == 0 {
            return false;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, bytes.len());
        VirtualProtect(at as *const _, bytes.len(), old, &mut old);
    }
    true
}

#[cfg(windows)]
unsafe fn write_data(at: usize, bytes: &[u8]) -> bool {
    use windows_sys::Win32::System::Memory::{MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READWRITE, PAGE_READWRITE, VirtualQuery};
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: query only.
    let n = unsafe { VirtualQuery(at as *const _, &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) };
    if n == 0 || info.Protect & (PAGE_READWRITE | PAGE_EXECUTE_READWRITE) == 0 {
        return false;
    }
    // SAFETY: a writable page of the title's image (checked above); a 4-byte value.
    unsafe { std::ptr::write_volatile(at as *mut [u8; 4], [bytes[0], bytes[1], bytes[2], bytes[3]]) };
    true
}
