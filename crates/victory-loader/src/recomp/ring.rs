//! Clean-room Rust surgical recompilation of the title's per-frame constant
//! ring allocator (`game_scarlett_master.exe` 1.0.2.1):
//!
//! - `vic_ConstantRingBumpAllocFast` (`+0x4d9d9a0`, 69 B)
//! - `vic_ConstantRingIncPageUsers` (`+0x4d9f420`, 39 B)
//! - `vic_ConstantRingAllocGraphics` (`+0x4d9f3e0`, 30 B)
//! - `vic_ConstantRingAllocCompute` (`+0x4e32420`, 30 B)
//!
//! In the original binary, every per-draw constant buffer allocation traverses
//! five nested calls/thunks and executes a hardware 64-bit `div` instruction
//! to divide `(ptr - ring_base)` by the 256 KiB page size. Here the entire
//! fast path (optional 256-byte CBV alignment raise, top-down bump allocation,
//! and power-of-two shift page-refcount increment) is collapsed into one
//! inlined Rust function, falling back to the title's page-acquisition slow
//! path (`+0x4d9f450` / `+0x4e32460`) only when a 256 KiB page runs out.

use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::{Relaxed, Release}};

use super::{FunctionTarget, RecompStatus};

// ---------------------------------------------------------------------------
// Image offsets & verified prologue signatures (game_scarlett_master.exe 1.0.2.1).

pub const RING_BUMP_FAST_RVA: usize = 0x4d9_d9a0;
pub const RING_INC_USERS_RVA: usize = 0x4d9_f420;
pub const RING_ALLOC_GFX_RVA: usize = 0x4d9_f3e0;
pub const RING_ALLOC_CMP_RVA: usize = 0x4e3_2420;

const RING_SLOW_GFX_RVA: usize = 0x4d9_f450;
const RING_SLOW_CMP_RVA: usize = 0x4e3_2460;

const RING_BASE_GLOBAL_RVA: usize = 0x75d_f1b8;
const RING_RECORDS_GLOBAL_RVA: usize = 0x75d_f1c0;
const RING_PAGE_SIZE_GLOBAL_RVA: usize = 0x75d_f1cc;

const GFX_RING_CTX_OFFSET: usize = 0x12780;
const CMP_RING_CTX_OFFSET: usize = 0x12300;
const PAGE_RECORD_STRIDE: usize = 0x58;
const PAGE_RECORD_USERS_OFF: usize = 0x20;

pub(crate) const BUMP_FAST_PROLOGUE: &[u8] = &[
    0x4c, 0x8b, 0x91, 0x90, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x1d, 0x0a, 0x18,
    0x84, 0x02, 0x89, 0xd0, 0x44, 0x8b, 0x89, 0x98, 0x00, 0x00, 0x00, 0x41,
];

pub(crate) const INC_USERS_PROLOGUE: &[u8] = &[
    0x48, 0x89, 0xc8, 0x48, 0x2b, 0x05, 0x8e, 0xfd, 0x83, 0x02, 0x8b, 0x0d,
    0x9c, 0xfd, 0x83, 0x02, 0x31, 0xd2, 0x48, 0xf7, 0xf1, 0x48, 0x8b, 0x0d,
];

pub(crate) const ALLOC_GFX_PROLOGUE: &[u8] = &[
    0x56, 0x48, 0x83, 0xec, 0x20, 0xe8, 0x16, 0x00, 0x00, 0x00, 0x48, 0x89,
    0xc1, 0x48, 0x89, 0xc6, 0xe8, 0x2b, 0x00, 0x00, 0x00, 0x48, 0x89, 0xf0,
];

pub(crate) const ALLOC_CMP_PROLOGUE: &[u8] = &[
    0x56, 0x48, 0x83, 0xec, 0x20, 0xe8, 0x16, 0x00, 0x00, 0x00, 0x48, 0x89,
    0xc1, 0x48, 0x89, 0xc6, 0xe8, 0xeb, 0xcf, 0xf6, 0xff, 0x48, 0x89, 0xf0,
];

static IMAGE_BASE: AtomicUsize = AtomicUsize::new(0);
static MIN_ALIGN: AtomicU32 = AtomicU32::new(1);

// ---------------------------------------------------------------------------
// Zero-TLS cache-line-padded sharded telemetry.

#[repr(align(64))]
struct RingShard {
    fast: AtomicU64,
    slow: AtomicU64,
    incs: AtomicU64,
}

impl RingShard {
    const ZERO: Self = Self {
        fast: AtomicU64::new(0),
        slow: AtomicU64::new(0),
        incs: AtomicU64::new(0),
    };
}

static SHARDS: [RingShard; 16] = [RingShard::ZERO; 16];

#[inline(always)]
fn count_ring(fast: u64, slow: u64, incs: u64) {
    let stack_probe = 0u8;
    let s = &SHARDS[((&stack_probe as *const u8 as usize) >> 16) & 15];
    if fast != 0 {
        s.fast.fetch_add(fast, Relaxed);
    }
    if slow != 0 {
        s.slow.fetch_add(slow, Relaxed);
    }
    if incs != 0 {
        s.incs.fetch_add(incs, Relaxed);
    }
}

pub(crate) fn ring_stats() -> (u64, u64, u64) {
    let (mut fast, mut slow, mut incs) = (0, 0, 0);
    for s in &SHARDS {
        fast += s.fast.load(Relaxed);
        slow += s.slow.load(Relaxed);
        incs += s.incs.load(Relaxed);
    }
    (fast, slow, incs)
}

// ---------------------------------------------------------------------------
// Pure inlined core operations (exact bit-for-bit semantics of the title).

/// Top-down aligned bump allocation inside a context's current ring page
/// (`ctx + 0x90`: cursor, `ctx + 0x98`: bytes left).
///
/// Exact arithmetic equivalence to `vic_ConstantRingBumpAllocFast`:
/// `next = ((cursor - (size + ring_base)) & !(align - 1)) + ring_base`.
///
/// # Safety
/// `ctx_ring` must be valid for reads/writes at `+0x90` (`u64`) and `+0x98` (`u32`).
#[inline(always)]
pub(crate) unsafe fn bump_alloc_fast_inner(ctx_ring: *mut u8, size: u32, align: u32, ring_base: u64) -> *mut u8 {
    // SAFETY: delegated to caller.
    unsafe {
        let cursor = *(ctx_ring.add(0x90) as *const u64);
        let left = *(ctx_ring.add(0x98) as *const u32);
        let mask = align.wrapping_sub(1) as u64;
        let rel = cursor.wrapping_sub((size as u64).wrapping_add(ring_base));
        let next = (rel & !mask).wrapping_add(ring_base);
        let consumed = (cursor as u32).wrapping_sub(next as u32);
        if left < consumed {
            return std::ptr::null_mut();
        }
        *(ctx_ring.add(0x90) as *mut u64) = next;
        *(ctx_ring.add(0x98) as *mut u32) = left - consumed;
        next as *mut u8
    }
}

/// Increments the page-user count for `ptr` inside the constant ring, replacing
/// the title's 64-bit `div` with a single-cycle shift whenever `page_size` is
/// a power of two (always true for 256 KiB pages).
///
/// # Safety
/// `ptr` must lie within the ring backed by `records_base` with stride `0x58`.
#[inline(always)]
pub(crate) unsafe fn inc_page_users_inner(ptr: *mut u8, ring_base: u64, page_size: u32, records_base: usize) {
    let offset = (ptr as u64).wrapping_sub(ring_base);
    let page_idx = if page_size.is_power_of_two() {
        (offset >> page_size.trailing_zeros()) as u32 as usize
    } else {
        (offset / u64::from(page_size)) as u32 as usize
    };
    // SAFETY: verified against `FUN_144d9f420` (`records + idx * 0x58 + 0x20`).
    unsafe {
        let counter = (records_base + page_idx * PAGE_RECORD_STRIDE + PAGE_RECORD_USERS_OFF) as *mut u32;
        *counter = (*counter).wrapping_add(1);
    }
}

type SlowAllocFn = unsafe extern "win64" fn(*mut u8, u32, u32) -> *mut u8;

#[inline(always)]
unsafe fn ring_alloc_entry(base_ctx: *mut u8, size: u32, align: u32, ctx_offset: usize, slow_rva: usize) -> *mut u8 {
    let base = IMAGE_BASE.load(Relaxed);
    let min_align = MIN_ALIGN.load(Relaxed);
    let eff_align = align.max(min_align);
    // SAFETY: globals live inside the mapped title image; `base_ctx` is a valid context.
    unsafe {
        let ring_base = *((base + RING_BASE_GLOBAL_RVA) as *const u64);
        let ctx_ring = base_ctx.wrapping_add(ctx_offset);
        let mut ptr = bump_alloc_fast_inner(ctx_ring, size, eff_align, ring_base);
        let slow_hit = if ptr.is_null() {
            let slow: SlowAllocFn = std::mem::transmute(base + slow_rva);
            ptr = slow(ctx_ring, size, eff_align);
            1u64
        } else {
            0u64
        };
        if !ptr.is_null() {
            let page_size = *((base + RING_PAGE_SIZE_GLOBAL_RVA) as *const u32);
            let records_base = *((base + RING_RECORDS_GLOBAL_RVA) as *const usize);
            inc_page_users_inner(ptr, ring_base, page_size, records_base);
        }
        count_ring(1 - slow_hit, slow_hit, 1);
        ptr
    }
}

// ---------------------------------------------------------------------------
// Exported Win64 ABI replacements.

/// Replacement for `vic_ConstantRingBumpAllocFast` (`+0x4d9d9a0`).
unsafe extern "win64" fn recomp_ring_bump_fast(ctx_ring: *mut u8, size: u32, align: u32) -> *mut u8 {
    let base = IMAGE_BASE.load(Relaxed);
    // SAFETY: `IMAGE_BASE` is set before detours are installed.
    unsafe {
        let ring_base = *((base + RING_BASE_GLOBAL_RVA) as *const u64);
        bump_alloc_fast_inner(ctx_ring, size, align, ring_base)
    }
}

/// Replacement for `vic_ConstantRingIncPageUsers` (`+0x4d9f420`).
unsafe extern "win64" fn recomp_ring_inc_users(ptr: *mut u8) {
    let base = IMAGE_BASE.load(Relaxed);
    // SAFETY: `IMAGE_BASE` is set before detours are installed.
    unsafe {
        let ring_base = *((base + RING_BASE_GLOBAL_RVA) as *const u64);
        let page_size = *((base + RING_PAGE_SIZE_GLOBAL_RVA) as *const u32);
        let records_base = *((base + RING_RECORDS_GLOBAL_RVA) as *const usize);
        inc_page_users_inner(ptr, ring_base, page_size, records_base);
        count_ring(0, 0, 1);
    }
}

/// Replacement for `vic_ConstantRingAllocGraphics` (`+0x4d9f3e0`).
unsafe extern "win64" fn recomp_ring_alloc_gfx(base_ctx: *mut u8, size: u32, align: u32) -> *mut u8 {
    // SAFETY: verified against `+0x4d9f3e0` -> `+0x4d9f400` -> `+0x4d9f410` -> `+0x4d9f450`.
    unsafe { ring_alloc_entry(base_ctx, size, align, GFX_RING_CTX_OFFSET, RING_SLOW_GFX_RVA) }
}

/// Replacement for `vic_ConstantRingAllocCompute` (`+0x4e32420`).
unsafe extern "win64" fn recomp_ring_alloc_cmp(base_ctx: *mut u8, size: u32, align: u32) -> *mut u8 {
    // SAFETY: verified against `+0x4e32420` -> `+0x4e32440` -> `+0x4e32450` -> `+0x4e32460`.
    unsafe { ring_alloc_entry(base_ctx, size, align, CMP_RING_CTX_OFFSET, RING_SLOW_CMP_RVA) }
}

// ---------------------------------------------------------------------------
// Installer.

/// Installs the constant-ring surgical recompilations.
/// Returns `(replaced_count, entries_owned)` where `entries_owned` is true
/// when both `+0x4d9f3e0` and `+0x4e32420` were replaced.
///
/// # Safety
/// The title image of `size` bytes at `base` stays mapped and no thread runs
/// its code yet.
#[cfg(windows)]
pub(crate) unsafe fn install(
    base: usize,
    size: usize,
    cbv_min_align: u32,
    pool: &mut super::DetourPool,
) -> (usize, bool) {
    IMAGE_BASE.store(base, Release);
    MIN_ALIGN.store(cbv_min_align.max(1), Release);

    let targets = [
        FunctionTarget {
            name: "vic_ConstantRingBumpAllocFast",
            offset: RING_BUMP_FAST_RVA,
            prologue: BUMP_FAST_PROLOGUE,
            replacement: recomp_ring_bump_fast as *const () as usize,
        },
        FunctionTarget {
            name: "vic_ConstantRingIncPageUsers",
            offset: RING_INC_USERS_RVA,
            prologue: INC_USERS_PROLOGUE,
            replacement: recomp_ring_inc_users as *const () as usize,
        },
        FunctionTarget {
            name: "vic_ConstantRingAllocGraphics",
            offset: RING_ALLOC_GFX_RVA,
            prologue: ALLOC_GFX_PROLOGUE,
            replacement: recomp_ring_alloc_gfx as *const () as usize,
        },
        FunctionTarget {
            name: "vic_ConstantRingAllocCompute",
            offset: RING_ALLOC_CMP_RVA,
            prologue: ALLOC_CMP_PROLOGUE,
            replacement: recomp_ring_alloc_cmp as *const () as usize,
        },
    ];

    let mut replaced = 0usize;
    let mut gfx_ok = false;
    let mut cmp_ok = false;

    for target in &targets {
        // SAFETY: delegated to caller.
        let status = unsafe { super::install_detour(base, size, pool, target) };
        if status == RecompStatus::Done {
            replaced += 1;
            if target.offset == RING_ALLOC_GFX_RVA {
                gfx_ok = true;
            }
            if target.offset == RING_ALLOC_CMP_RVA {
                cmp_ok = true;
            }
            tracing::info!(func = target.name, offset = format_args!("{:#x}", target.offset), "surgical recomp [ring]: replaced");
        } else {
            tracing::warn!(func = target.name, ?status, "surgical recomp [ring]: target left untouched");
        }
    }

    (replaced, gfx_ok && cmp_ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exact reference model translating the x86-64 instructions of
    /// `vic_ConstantRingBumpAllocFast` verbatim for differential testing.
    fn reference_bump(cursor: u64, left: u32, size: u32, align: u32, ring_base: u64) -> (u64, u64, u32) {
        let r8 = align.wrapping_sub(1) as u64;
        let rax = (size as u64).wrapping_add(ring_base);
        let rdx = cursor.wrapping_sub(rax);
        let next = (!r8 & rdx).wrapping_add(ring_base);
        let consumed = (cursor as u32).wrapping_sub(next as u32);
        let (new_left, borrow) = left.overflowing_sub(consumed);
        if borrow {
            (0, cursor, left)
        } else {
            (next, next, new_left)
        }
    }

    #[test]
    fn bump_alloc_matches_title_instructions_bit_for_bit() {
        let ring_base = 0x34e1_0000u64;
        let page_size = 0x40000u32;
        let mut ctx = vec![0u8; 0x100];
        let mut cursor = ring_base + u64::from(page_size);
        let mut left = page_size;
        unsafe {
            *(ctx.as_mut_ptr().add(0x90) as *mut u64) = cursor;
            *(ctx.as_mut_ptr().add(0x98) as *mut u32) = left;
        }

        for &(size, align) in &[
            (16u32, 16u32),
            (48, 256),
            (1, 256),
            (128, 16),
            (4096, 256),
            (65536, 4096),
            (200_000, 256), // overflows remaining bytes -> must return null and leave state unchanged
        ] {
            let (exp_ret, exp_cursor, exp_left) = reference_bump(cursor, left, size, align, ring_base);
            let got_ret = unsafe { bump_alloc_fast_inner(ctx.as_mut_ptr(), size, align, ring_base) } as u64;
            let got_cursor = unsafe { *(ctx.as_ptr().add(0x90) as *const u64) };
            let got_left = unsafe { *(ctx.as_ptr().add(0x98) as *const u32) };
            assert_eq!((got_ret, got_cursor, got_left), (exp_ret, exp_cursor, exp_left));
            cursor = got_cursor;
            left = got_left;
        }
    }

    #[test]
    fn inc_page_users_matches_division_for_pow2_and_non_pow2() {
        let ring_base = 0x34e1_0000u64;
        let num_pages = 64usize;
        let records = vec![0u8; num_pages * PAGE_RECORD_STRIDE];

        // Power-of-two (256 KiB): shift path.
        for page in [0usize, 1, 17, 63] {
            let ptr = (ring_base + (page as u64) * 0x40000 + 0x1230) as *mut u8;
            unsafe { inc_page_users_inner(ptr, ring_base, 0x40000, records.as_ptr() as usize) };
            let count = unsafe { *(records.as_ptr().add(page * PAGE_RECORD_STRIDE + PAGE_RECORD_USERS_OFF) as *const u32) };
            assert_eq!(count, 1);
        }

        // Non-power-of-two fallback (e.g. 0x30000).
        let ptr = (ring_base + 5 * 0x30000 + 0x40) as *mut u8;
        unsafe { inc_page_users_inner(ptr, ring_base, 0x30000, records.as_ptr() as usize) };
        let count = unsafe { *(records.as_ptr().add(5 * PAGE_RECORD_STRIDE + PAGE_RECORD_USERS_OFF) as *const u32) };
        assert_eq!(count, 1);
    }

    #[cfg(windows)]
    #[test]
    fn ring_alloc_entry_fast_path_min_align_and_slow_fallback() {
        use std::sync::atomic::AtomicUsize;
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree};

        static SLOW_CALLS: AtomicUsize = AtomicUsize::new(0);
        static SLOW_ALIGN_SEEN: AtomicU32 = AtomicU32::new(0);
        static SLOW_RET: AtomicUsize = AtomicUsize::new(0);

        extern "win64" fn fake_slow_gfx(_ctx_ring: *mut u8, _size: u32, align: u32) -> *mut u8 {
            SLOW_CALLS.fetch_add(1, Relaxed);
            SLOW_ALIGN_SEEN.store(align, Relaxed);
            SLOW_RET.load(Relaxed) as *mut u8
        }

        let img_size = 0x800_0000usize;
        unsafe {
            let base = VirtualAlloc(std::ptr::null(), img_size, MEM_RESERVE, PAGE_EXECUTE_READWRITE) as usize;
            assert_ne!(base, 0);
            for rva in [RING_SLOW_GFX_RVA, RING_BASE_GLOBAL_RVA] {
                let page = (base + rva) & !0xfff;
                assert!(!VirtualAlloc(page as *const _, 0x2000, MEM_COMMIT, PAGE_EXECUTE_READWRITE).is_null());
            }

            let stub = super::super::tail_jump_stub(fake_slow_gfx as *const () as usize);
            std::ptr::copy_nonoverlapping(stub.as_ptr(), (base + RING_SLOW_GFX_RVA) as *mut u8, stub.len());

            let ring_base = 0x34e1_0000u64;
            let page_size = 0x40000u32;
            let records = vec![0u8; 8 * PAGE_RECORD_STRIDE];
            *((base + RING_BASE_GLOBAL_RVA) as *mut u64) = ring_base;
            *((base + RING_RECORDS_GLOBAL_RVA) as *mut usize) = records.as_ptr() as usize;
            *((base + RING_PAGE_SIZE_GLOBAL_RVA) as *mut u32) = page_size;

            let mut full_ctx = vec![0u8; GFX_RING_CTX_OFFSET + 0x100];
            let ctx_ring = full_ctx.as_mut_ptr().add(GFX_RING_CTX_OFFSET);
            // Start on page 2 with 512 bytes left.
            *(ctx_ring.add(0x90) as *mut u64) = ring_base + 2 * u64::from(page_size) + 512;
            *(ctx_ring.add(0x98) as *mut u32) = 512;

            let prev_base = IMAGE_BASE.swap(base, Release);
            let prev_align = MIN_ALIGN.swap(256, Release);

            // Fast path: request 48 bytes at align 16 -> raised to 256, succeeds from page 2.
            let p1 = recomp_ring_alloc_gfx(full_ctx.as_mut_ptr(), 48, 16);
            assert_eq!(p1 as u64, ring_base + 2 * u64::from(page_size) + 256);
            assert_eq!((p1 as u64) % 256, 0);
            assert_eq!(SLOW_CALLS.load(Relaxed), 0);
            assert_eq!(*(records.as_ptr().add(2 * PAGE_RECORD_STRIDE + PAGE_RECORD_USERS_OFF) as *const u32), 1);

            // Slow path: request 512 bytes when only 256 remain -> calls slow_gfx with align=256,
            // increments page 3 users on returned pointer.
            let slow_ptr = (ring_base + 3 * u64::from(page_size) + 0x1000) as usize;
            SLOW_RET.store(slow_ptr, Relaxed);
            let p2 = recomp_ring_alloc_gfx(full_ctx.as_mut_ptr(), 512, 16);
            assert_eq!(p2 as usize, slow_ptr);
            assert_eq!(SLOW_CALLS.load(Relaxed), 1);
            assert_eq!(SLOW_ALIGN_SEEN.load(Relaxed), 256);
            assert_eq!(*(records.as_ptr().add(3 * PAGE_RECORD_STRIDE + PAGE_RECORD_USERS_OFF) as *const u32), 1);

            IMAGE_BASE.store(prev_base, Release);
            MIN_ALIGN.store(prev_align, Release);
            VirtualFree(base as *mut _, 0, MEM_RELEASE);
        }
    }
}
