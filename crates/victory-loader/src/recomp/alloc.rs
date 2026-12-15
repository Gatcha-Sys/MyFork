//! Clean-room Rust surgical recompilation of RAGE's lock-free LCM-aligned
//! double-ended bump allocator and relative alignment helpers
//! (`game_scarlett_master.exe` 1.0.2.1):
//!
//! - `vic_AllocLcmBump` (`+0x31e30`, 684 B — #5 hottest self across the entire
//!   binary): the title executes Euclid's GCD loop with hardware 64-bit `DIV`,
//!   an `IMUL` + `DIV` for `LCM`, an out-of-line `swap`, and an out-of-line
//!   relative-alignment helper containing 1–2 more hardware 64-bit `DIV`
//!   instructions on every single allocation. For power-of-two alignments
//!   (almost every call), `lcm(a, b) = a.max(b)` and relative alignment reduces
//!   to 2–3 bitmask instructions with zero `DIV`s, falling back to exact
//!   general arithmetic for non-power-of-two alignments.
//! - `vic_AlignDownRel` (`+0x55b0c00`, 16 B) & `vic_AlignUpRel` (`+0x55b0890`,
//!   45 B): same power-of-two bitmask fast path for all other callers in the
//!   binary.

use std::sync::atomic::{
    AtomicU64, AtomicUsize,
    Ordering::{Acquire, Relaxed},
};

use super::{FunctionTarget, RecompStatus};

pub const ALLOC_LCM_BUMP_RVA: usize = 0x03_1e30;
pub const ALIGN_DOWN_REL_RVA: usize = 0x55b_0c00;
pub const ALIGN_UP_REL_RVA: usize = 0x55b_0890;

const TYPE_ALIGN_TABLE_RVA: usize = 0x620_85c0;
const POOL_SUB_BASE_RVA: usize = 0x77a_e1d0;
const POOL_BIAS_RVA: usize = 0x77a_e2a0;
const POOL_BASE_RVA: usize = 0x77a_e310;
const POOL_STATE_RVA: usize = 0x77a_e340;
const OOM_LOCK_RVA: usize = 0x77a_e4a8;
const OOM_GUARD_RVA: usize = 0x77a_e4c8;
const INIT_GUARD_ENTER_RVA: usize = 0x55d_b8cc;
const INIT_GUARD_LEAVE_RVA: usize = 0x55d_b934;

pub(crate) const ALLOC_LCM_BUMP_PROLOGUE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
    0x48, 0x83, 0xec, 0x38, 0x89, 0xd5, 0x44, 0x89, 0xc0, 0x48, 0x8d, 0x15,
];

pub(crate) const ALIGN_DOWN_REL_PROLOGUE: &[u8] = &[
    0x48, 0x8d, 0x04, 0x0a, 0x31, 0xd2, 0x49, 0xf7, 0xf0, 0x48, 0x29, 0xd1,
    0x48, 0x89, 0xc8, 0xc3,
];

pub(crate) const ALIGN_UP_REL_PROLOGUE: &[u8] = &[
    0x49, 0x89, 0xd1, 0x31, 0xd2, 0x49, 0x01, 0xc9, 0x4c, 0x89, 0xc8, 0x49,
    0xf7, 0xf0, 0x48, 0x85, 0xd2, 0x75, 0x04, 0x48, 0x89, 0xc8, 0xc3, 0x4b,
];

static IMAGE_BASE: AtomicUsize = AtomicUsize::new(0);

#[inline(always)]
pub(crate) fn lcm_u64(a: u64, b: u64) -> u64 {
    if a.is_power_of_two() && b.is_power_of_two() {
        return a.max(b);
    }
    let (mut x, mut y) = if a >= b { (a, b) } else { (b, a) };
    while y != 0 {
        let r = x % y;
        x = y;
        y = r;
    }
    a.wrapping_mul(b) / x
}

#[inline(always)]
pub(crate) fn align_down_rel_inner(offset: u64, base_off: u64, align: u64) -> u64 {
    let sum = base_off.wrapping_add(offset);
    if align.is_power_of_two() {
        offset.wrapping_sub(sum & align.wrapping_sub(1))
    } else {
        offset.wrapping_sub(sum % align)
    }
}

#[inline(always)]
pub(crate) fn align_up_rel_inner(offset: u64, base_off: u64, align: u64) -> u64 {
    let sum = base_off.wrapping_add(offset);
    if align.is_power_of_two() {
        let mask = align.wrapping_sub(1);
        let rem = sum & mask;
        if rem == 0 {
            offset
        } else {
            offset.wrapping_add(align - rem)
        }
    } else {
        let rem = sum % align;
        if rem == 0 {
            offset
        } else {
            let am1 = align.wrapping_sub(1);
            let adj_sum = sum.wrapping_add(am1);
            offset.wrapping_add(am1).wrapping_sub(adj_sum % align)
        }
    }
}

pub extern "win64" fn recomp_align_down_rel(offset: u64, base_off: u64, align: u64) -> u64 {
    align_down_rel_inner(offset, base_off, align)
}

pub extern "win64" fn recomp_align_up_rel(offset: u64, base_off: u64, align: u64) -> u64 {
    align_up_rel_inner(offset, base_off, align)
}

type GuardFn = unsafe extern "win64" fn(*mut u8);
type LockFn = unsafe extern "win64" fn(*mut u8);

#[cold]
#[inline(never)]
unsafe fn oom_trap(base: usize) -> ! {
    // SAFETY: mirrors the exact static-init + lock + `int3` OOM path of `+0x31e30`.
    unsafe {
        let guard = (base + OOM_GUARD_RVA) as *mut i32;
        let tls = super::sync::current_title_tls_block();
        let tls_epoch = (tls.add(4) as *const i32).read();
        if guard.read() > tls_epoch {
            let enter: GuardFn = std::mem::transmute(base + INIT_GUARD_ENTER_RVA);
            enter(guard.cast());
            if guard.read() == -1 {
                let lock = (base + OOM_LOCK_RVA) as *mut u8;
                (lock.add(0x08) as *mut u64).write(0x7f);
                (lock as *mut u64).write(0xffff_ffff_0000_0000);
                (lock.add(0x10) as *mut u32).write(0);
                (lock.add(0x1c) as *mut u32).write(0x3e8);
                let leave: GuardFn = std::mem::transmute(base + INIT_GUARD_LEAVE_RVA);
                leave(guard.cast());
            }
        }
        let lock_fn: LockFn = std::mem::transmute(base + super::sync::CRIT_SECTION_LOCK_RVA);
        lock_fn((base + OOM_LOCK_RVA) as *mut u8);
        core::arch::asm!("int3", options(noreturn));
    }
}

/// Core lock-free double-ended LCM-aligned bump allocator matching `+0x31e30`.
#[inline(always)]
unsafe fn alloc_lcm_bump_core(
    size: u32,
    from_top: u8,
    align1: u64,
    align2: u64,
    base_off: u64,
    pool_base: u64,
    state_atomic: &AtomicU64,
) -> Option<u64> {
    let lcm = lcm_u64(align1, align2);
    let mut state = state_atomic.load(Relaxed);

    if from_top != 0 {
        loop {
            let lo = state as i32;
            let hi = (state >> 32) as u32;
            let cand = (hi.wrapping_sub(size) & 0xffff_ff80) as u64;
            let aligned = align_down_rel_inner(cand, base_off, lcm);
            if lo > (aligned as i32) {
                return None;
            }
            let new_state = ((lo as i64) as u64) | (aligned << 32);
            match state_atomic.compare_exchange_weak(state, new_state, Acquire, Relaxed) {
                Ok(_) => return Some((aligned as u32 as u64).wrapping_add(pool_base)),
                Err(actual) => state = actual,
            }
        }
    } else {
        loop {
            let lo = state as u32 as u64;
            let hi = (state >> 32) as i32;
            let aligned = align_up_rel_inner(lo, base_off, lcm);
            let next_lo = (aligned as u32).wrapping_add(size) as i32;
            if next_lo > hi {
                return None;
            }
            let new_state = (state & 0xffff_ffff_0000_0000) | ((next_lo as i64) as u64);
            match state_atomic.compare_exchange_weak(state, new_state, Acquire, Relaxed) {
                Ok(_) => return Some((aligned as u32 as u64).wrapping_add(pool_base)),
                Err(actual) => state = actual,
            }
        }
    }
}

pub extern "win64" fn recomp_alloc_lcm_bump(
    size: u64,
    from_top: u8,
    type_idx: u32,
    align2: u64,
    pool_idx: u32,
) -> u64 {
    let base = IMAGE_BASE.load(Relaxed);
    let idx = pool_idx as usize;
    // SAFETY: table/pool addresses verified against `+0x31e30` disassembly.
    unsafe {
        let align1 = *((base + TYPE_ALIGN_TABLE_RVA) as *const u64).add(type_idx as usize);
        let bias = *((base + POOL_BIAS_RVA) as *const u32).add(idx) as u64;
        let pool_base = *((base + POOL_BASE_RVA) as *const u64).add(idx);
        let sub_base = *((base + POOL_SUB_BASE_RVA) as *const u64).add(idx * 3);
        let base_off = bias.wrapping_add(pool_base).wrapping_sub(sub_base);
        let state_atomic = &*((base + POOL_STATE_RVA) as *const AtomicU64).add(idx);

        match alloc_lcm_bump_core(size as u32, from_top, align1, align2, base_off, pool_base, state_atomic) {
            Some(ptr) => ptr,
            None => oom_trap(base),
        }
    }
}

#[cfg(windows)]
pub(crate) unsafe fn apply(base: usize, size: usize, pool: &mut super::DetourPool) -> usize {
    IMAGE_BASE.store(base, Relaxed);

    let targets = [
        FunctionTarget {
            name: "vic_AllocLcmBump",
            offset: ALLOC_LCM_BUMP_RVA,
            prologue: ALLOC_LCM_BUMP_PROLOGUE,
            replacement: recomp_alloc_lcm_bump as *const () as usize,
        },
        FunctionTarget {
            name: "vic_AlignDownRel",
            offset: ALIGN_DOWN_REL_RVA,
            prologue: ALIGN_DOWN_REL_PROLOGUE,
            replacement: recomp_align_down_rel as *const () as usize,
        },
        FunctionTarget {
            name: "vic_AlignUpRel",
            offset: ALIGN_UP_REL_RVA,
            prologue: ALIGN_UP_REL_PROLOGUE,
            replacement: recomp_align_up_rel as *const () as usize,
        },
    ];

    let mut replaced = 0usize;
    for t in &targets {
        let status = unsafe { super::install_detour(base, size, pool, t) };
        match status {
            RecompStatus::Done => {
                replaced += 1;
                tracing::info!(
                    func = t.name,
                    offset = format_args!("{:#x}", t.offset),
                    "surgical recomp [alloc]: replaced"
                );
            }
            RecompStatus::Differs => {
                tracing::warn!(
                    func = t.name,
                    offset = format_args!("{:#x}", t.offset),
                    "surgical recomp [alloc]: prologue differs, skipped"
                );
            }
            RecompStatus::Failed(why) => {
                tracing::warn!(
                    func = t.name,
                    offset = format_args!("{:#x}", t.offset),
                    why,
                    "surgical recomp [alloc]: detour install failed"
                );
            }
        }
    }
    replaced
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcm_and_relative_align_match_reference_for_pow2_and_non_pow2() {
        for a in [1u64, 4, 16, 64, 128, 256, 3, 12, 24] {
            for b in [1u64, 8, 16, 64, 256, 5, 12, 18] {
                let got = lcm_u64(a, b);
                // Reference Euclid GCD
                let (mut x, mut y) = (a, b);
                while y != 0 {
                    let r = x % y;
                    x = y;
                    y = r;
                }
                assert_eq!(got, (a * b) / x, "lcm({a}, {b})");
            }
        }

        for align in [1u64, 16, 64, 128, 256, 12, 48] {
            for base_off in [0u64, 7, 16, 64, 100] {
                for off in [0u64, 1, 15, 16, 63, 64, 127, 255, 300] {
                    // Compare bit-for-bit against exact original asm formulas.
                    let sum = base_off.wrapping_add(off);
                    let ref_down = off.wrapping_sub(sum % align);
                    let down = align_down_rel_inner(off, base_off, align);
                    assert_eq!(down, ref_down, "down({off}, {base_off}, {align})");

                    let ref_up = if sum % align == 0 {
                        off
                    } else {
                        let am1 = align - 1;
                        off.wrapping_add(am1).wrapping_sub(sum.wrapping_add(am1) % align)
                    };
                    let up = align_up_rel_inner(off, base_off, align);
                    assert_eq!(up, ref_up, "up({off}, {base_off}, {align})");
                }
            }
        }
    }

    #[test]
    fn double_ended_bump_alloc_matches_top_and_bottom_semantics() {
        let state = AtomicU64::new((0x1000u64 << 32) | 0x0);
        let pool_base = 0x1_0000_0000u64;

        // Bottom allocation: size=0x30, align1=16, align2=64 -> lcm=64 -> offset 0, lo becomes 0x30.
        let p0 = unsafe { alloc_lcm_bump_core(0x30, 0, 16, 64, 0, pool_base, &state) };
        assert_eq!(p0, Some(pool_base));
        assert_eq!(state.load(Relaxed) as u32, 0x30);

        // Next bottom allocation: size=0x10, align1=64, align2=32 -> aligns 0x30 up to 0x40, lo becomes 0x50.
        let p1 = unsafe { alloc_lcm_bump_core(0x10, 0, 64, 32, 0, pool_base, &state) };
        assert_eq!(p1, Some(pool_base + 0x40));
        assert_eq!(state.load(Relaxed) as u32, 0x50);

        // Top allocation: size=0x90, align1=128, align2=256 -> (0x1000 - 0x90) & !0x7f = 0xf00, aligned down to 256 = 0xf00.
        let p2 = unsafe { alloc_lcm_bump_core(0x90, 1, 128, 256, 0, pool_base, &state) };
        assert_eq!(p2, Some(pool_base + 0xf00));
        assert_eq!((state.load(Relaxed) >> 32) as u32, 0xf00);

        // Overflow returns None.
        let oom = unsafe { alloc_lcm_bump_core(0x1000, 0, 16, 16, 0, pool_base, &state) };
        assert_eq!(oom, None);
    }
}
