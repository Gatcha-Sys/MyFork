//! Clean-room Rust surgical recompilation of hot compact lookup functions
//! (`game_scarlett_master.exe` 1.0.2.1):
//!
//! - `vic_LookupShaderParamSet` (`+0x1d7580`, 94 B — #18 hottest self across
//!   both render and worker threads): inlines the 2-level call chain
//!   `+0x4f42210` → `+0x4f42240` directly into the entry loop and hoists the
//!   30-bit key mask once per call.
//! - `vic_OpenHashLookupU32` (`+0x47dc0`, 161 B — #29 hottest self): replaces
//!   convoluted pointer-subtraction linear probing with clean `(idx + 1) & mask`
//!   power-of-two probing.

use super::{FunctionTarget, RecompStatus};

pub const LOOKUP_SHADER_PARAM_RVA: usize = 0x1d_7580;
pub const OPEN_HASH_LOOKUP_U32_RVA: usize = 0x04_7dc0;

pub(crate) const LOOKUP_SHADER_PARAM_PROLOGUE: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x28, 0x66, 0x85, 0xd2,
    0x74, 0x44, 0x0f, 0xb7, 0xda, 0x44, 0x89, 0xc6, 0x48, 0x89, 0xcf, 0x45,
];

pub(crate) const OPEN_HASH_LOOKUP_U32_PROLOGUE: &[u8] = &[
    0x56, 0x83, 0x79, 0x1c, 0x00, 0x74, 0x6a, 0x83, 0xfa, 0xff, 0x0f, 0x84,
    0x84, 0x00, 0x00, 0x00, 0x44, 0x8b, 0x49, 0x18, 0x45, 0x85, 0xc9, 0x74,
];

/// Replaces `FUN_1401d7580` (inlining `FUN_144f42210` and `FUN_144f42240`).
///
/// Scans `count` entries in `array`; for each entry dereferences
/// `table = *(*array[i] + 0xc98) + 8`, searches `table`'s inline key/value
/// pairs `(packed_key, val)` for `(packed_key >> 2) == (key & 0x3fff_ffff)`,
/// and returns `1` as soon as a valid entry (`(packed_key & 3) == 0` and
/// `val != u32::MAX`) is found.
pub extern "win64" fn recomp_lookup_shader_param(
    array: *const *const *const u8,
    count: u16,
    key: u32,
) -> u8 {
    if count == 0 {
        return 0;
    }
    let needle = key & 0x3fff_ffff;
    // SAFETY: `array` holds `count` valid double-indirected parameter tables.
    unsafe {
        for i in 0..usize::from(count) {
            let obj = *(*array.add(i));
            let table = (obj.add(0xc98) as *const *const u8).read().add(8);
            let n = table.add(3).read() as usize;
            if n == 0 {
                continue;
            }
            let off = (table.add(0x0e) as *const u16).read() as usize;
            let pairs = table.add(off) as *const u32;
            for j in 0..n {
                let packed = pairs.add(j * 2).read();
                if (packed >> 2) == needle {
                    if (packed & 3) == 0 && pairs.add(j * 2 + 1).read() != u32::MAX {
                        return 1;
                    }
                    break;
                }
            }
        }
    }
    0
}

/// Replaces `FUN_140047dc0`: open-addressed power-of-two `u32 -> u32` lookup
/// with direct-index / single-element fast paths when `[map + 0x1c] == 0`.
pub extern "win64" fn recomp_open_hash_lookup_u32(
    map: *const u8,
    key: u32,
    out_val: *mut u32,
) -> u8 {
    // SAFETY: `map` and `out_val` follow the title's `FUN_140047dc0` contract.
    unsafe {
        if (map.add(0x1c) as *const u32).read() != 0 {
            if key == u32::MAX {
                return 0;
            }
            let cap = (map.add(0x18) as *const u32).read();
            if cap == 0 {
                return 0;
            }
            let mask = cap.wrapping_sub(1);
            let entries = (map.add(0x20) as *const *const u32).read();
            let mut idx = key & mask;
            loop {
                let k = entries.add((idx as usize) * 2).read();
                if k == u32::MAX {
                    return 0;
                }
                if k == key {
                    out_val.write(entries.add((idx as usize) * 2 + 1).read());
                    return 1;
                }
                idx = idx.wrapping_add(1) & mask;
            }
        }

        // Direct-indexed / single-entry mode (`[map + 0x1c] == 0`).
        let count = (map.add(0x6c) as *const u16).read() as u32;
        if count == 1 {
            if key == 0 {
                out_val.write(0);
                return 1;
            }
            let inner = (map.add(0x28) as *const *const u8).read();
            if (inner.add(0x1c) as *const u32).read() == key {
                out_val.write(0);
                return 1;
            }
            return 0;
        }
        if count > key {
            out_val.write(key);
            return 1;
        }
        0
    }
}

#[cfg(windows)]
pub(crate) unsafe fn apply(base: usize, size: usize, pool: &mut super::DetourPool) -> usize {
    let targets = [
        FunctionTarget {
            name: "vic_LookupShaderParamSet",
            offset: LOOKUP_SHADER_PARAM_RVA,
            prologue: LOOKUP_SHADER_PARAM_PROLOGUE,
            replacement: recomp_lookup_shader_param as *const () as usize,
        },
        FunctionTarget {
            name: "vic_OpenHashLookupU32",
            offset: OPEN_HASH_LOOKUP_U32_RVA,
            prologue: OPEN_HASH_LOOKUP_U32_PROLOGUE,
            replacement: recomp_open_hash_lookup_u32 as *const () as usize,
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
                    "surgical recomp [lookup]: replaced"
                );
            }
            RecompStatus::Differs => {
                tracing::warn!(
                    func = t.name,
                    offset = format_args!("{:#x}", t.offset),
                    "surgical recomp [lookup]: prologue differs, skipped"
                );
            }
            RecompStatus::Failed(why) => {
                tracing::warn!(
                    func = t.name,
                    offset = format_args!("{:#x}", t.offset),
                    why,
                    "surgical recomp [lookup]: detour install failed"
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
    fn lookup_shader_param_matches_inlined_table_semantics() {
        let mut table_mem = vec![0u8; 64];
        // table starts at +8; header has count at +3 and pairs offset at +0x0e.
        let t = unsafe { table_mem.as_mut_ptr().add(8) };
        unsafe {
            t.add(3).write(3); // 3 entries
            (t.add(0x0e) as *mut u16).write(0x10);
            let pairs = t.add(0x10) as *mut u32;
            // Entry 0: key=10, flags=1 (ignored), val=7
            pairs.add(0).write((10 << 2) | 1);
            pairs.add(1).write(7);
            // Entry 1: key=20, flags=0, val=u32::MAX (missing)
            pairs.add(2).write(20 << 2);
            pairs.add(3).write(u32::MAX);
            // Entry 2: key=30, flags=0, val=99 (hit)
            pairs.add(4).write(30 << 2);
            pairs.add(5).write(99);
        }

        let mut obj = vec![0u8; 0xd00];
        unsafe {
            (obj.as_mut_ptr().add(0xc98) as *mut *mut u8).write(table_mem.as_mut_ptr());
        }
        let obj_ptr: *const u8 = obj.as_ptr();
        let entry_ptr: *const *const u8 = &obj_ptr;
        let arr = [entry_ptr];

        assert_eq!(recomp_lookup_shader_param(arr.as_ptr(), 0, 30), 0);
        assert_eq!(recomp_lookup_shader_param(arr.as_ptr(), 1, 10), 0);
        assert_eq!(recomp_lookup_shader_param(arr.as_ptr(), 1, 20), 0);
        assert_eq!(recomp_lookup_shader_param(arr.as_ptr(), 1, 30 | 0xc000_0000), 1);
        assert_eq!(recomp_lookup_shader_param(arr.as_ptr(), 1, 40), 0);
    }

    #[test]
    fn open_hash_lookup_covers_hash_probe_wraparound_and_direct_modes() {
        let mut entries = [u32::MAX; 8]; // cap = 4 pairs
        // key=3 hashes to 3, key=7 collides and wraps to 0.
        entries[3 * 2] = 3;
        entries[3 * 2 + 1] = 300;
        entries[0 * 2] = 7;
        entries[0 * 2 + 1] = 700;

        let mut map_words = [0u64; 16];
        let map = map_words.as_mut_ptr() as *mut u8;
        unsafe {
            (map.add(0x1c) as *mut u32).write(1); // hash mode
            (map.add(0x18) as *mut u32).write(4); // cap
            (map.add(0x20) as *mut *const u32).write(entries.as_ptr());
        }
        let mut out = 0u32;
        assert_eq!(recomp_open_hash_lookup_u32(map, 7, &mut out), 1);
        assert_eq!(out, 700);
        assert_eq!(recomp_open_hash_lookup_u32(map, 11, &mut out), 0);
        assert_eq!(recomp_open_hash_lookup_u32(map, u32::MAX, &mut out), 0);

        // Direct-indexed mode (`[map + 0x1c] == 0`, count = 5).
        unsafe {
            (map.add(0x1c) as *mut u32).write(0);
            (map.add(0x6c) as *mut u16).write(5);
        }
        assert_eq!(recomp_open_hash_lookup_u32(map, 4, &mut out), 1);
        assert_eq!(out, 4);
        assert_eq!(recomp_open_hash_lookup_u32(map, 5, &mut out), 0);

        // Single-element mode (count = 1).
        let mut inner_words = [0u64; 4];
        let inner = inner_words.as_mut_ptr() as *mut u8;
        unsafe {
            (inner.add(0x1c) as *mut u32).write(0xabc);
            (map.add(0x6c) as *mut u16).write(1);
            (map.add(0x28) as *mut *const u8).write(inner);
        }
        out = 999;
        assert_eq!(recomp_open_hash_lookup_u32(map, 0, &mut out), 1);
        assert_eq!(out, 0);
        out = 999;
        assert_eq!(recomp_open_hash_lookup_u32(map, 0xabc, &mut out), 1);
        assert_eq!(out, 0);
        assert_eq!(recomp_open_hash_lookup_u32(map, 0xdef, &mut out), 0);
    }
}
