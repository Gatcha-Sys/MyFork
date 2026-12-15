//! Clean-room Rust surgical recompilation of hot render-thread descriptor &
//! material binding functions (`game_scarlett_master.exe` 1.0.2.1):
//!
//! - `vic_BindShaderMaterialParams` (`+0x4da8bd0`, 568 B — #4 hottest self on
//!   render threads): inlines texture handle resolution (`+0x4ee12a0`), base
//!   offset subtraction (`+0x4da8e10`), 4-byte root-constant updates
//!   (`+0x4da1210` / `+0x4e89080`), dynamic CBV record emission
//!   (`+0x4da8e30` → `+0x4da8e40` → `+0x4da8e70`), and null-slot fast paths for
//!   `+0x4da8e20` (`+0x6b10`) and `+0x4d9dcb0` (`+0x4430`).
//! - `vic_ClearBoundDescriptorSlots` (`+0x4da9ec0`, 129 B — 908 self on render
//!   threads): scans the contiguous 18 KiB pointer array `0xdb40..0x12180`
//!   (2,248 pointers = 562 × 32-byte AVX2 vectors) with `_mm256_testz_si256`
//!   instead of 2,248 scalar qword loads + branches.
//! - `vic_BindGraphicsDescriptorTables` (`+0x248c2a0`, 1,027 B — 4,293 incl on
//!   render threads) & `vic_BindComputeDescriptorTables` (`+0x248c6b0`, 935 B —
//!   978 incl): collapses the 7-hop thunk chain (`+0x2484aa0` → `+0x4d9f400` →
//!   `+0x4d9f410` → `+0x4d9f450` → `+0x49a0` → `+0x4d9d990` → `+0x4d9d9a0`)
//!   into an inline Rust `bump_alloc_fast_inner` fast path, and invokes
//!   `tables::fill_graphics_direct` / `tables::fill_compute_direct` directly in
//!   Rust with zero detour round-trips.

use std::sync::atomic::{
    AtomicU32, AtomicUsize,
    Ordering::{AcqRel, Relaxed},
};

use super::{FunctionTarget, RecompStatus};

// ---------------------------------------------------------------------------
// Image offsets & verified prologue signatures (game_scarlett_master.exe 1.0.2.1).

pub const BIND_SHADER_PARAMS_RVA: usize = 0x4da_8bd0;
pub const CLEAR_BOUND_SLOTS_RVA: usize = 0x4da_9ec0;
pub const BIND_GFX_TABLES_RVA: usize = 0x248_c2a0;
pub const BIND_CMP_TABLES_RVA: usize = 0x248_c6b0;
pub const INDIRECT_DRAW_DISPATCH_RVA: usize = 0x4e3_3e10;
pub const INDIRECT_DRAW_OFFSET_RVA: usize = 0x555_e800;

// Callees & globals verified against Ghidra + PE disassembly.
const HEAP_BASE_PTR_RVA: usize = 0x75d_f140;
const INDIRECT_ARG_BUF_RVA: usize = 0x75d_f108;
const RING_BASE_PTR_RVA: usize = 0x75d_f1b8;
const DESC_STRIDE_RVA: usize = 0x75e_7000;
const DESC_GPU_OFFSET_RVA: usize = 0x75e_73b0;
const INDIRECT_CMD_SIG_RVA: usize = 0x75e_75f8;
const DEFAULT_CBV_REG_RVA: usize = 0x760_e1e2;
const DEVICE_PTR_RVA: usize = 0x875_9d00;
const TEX_HANDLE_TABLE_RVA: usize = 0x9c3_e108;
const FRAME_STAMP_RVA: usize = 0xa94_37ac;

const CLEAR_SRV_TRACKED_RVA: usize = 0x000_4430;
const CLEAR_CBV_TRACKED_RVA: usize = 0x000_6b10;
const FLUSH_STATE_LIGHT_RVA: usize = 0x003_2130;
const FLUSH_STATE_FULL_RVA: usize = 0x003_2520;
const CLEAR_SLOTS_PRE_RVA: usize = 0x4e8_aa10;
const RELEASE_BOUND_SLOT_RVA: usize = 0x4da_9f50;

const GFX_ENSURE_CMDLIST_RVA: usize = 0x018_8430;
const CMP_ENSURE_CMDLIST_RVA: usize = 0x247_4a90;
const GFX_PRE_BIND_RVA: usize = 0x4e3_4010;
const CMP_PRE_BIND_RVA: usize = 0x4da_6190;
const GFX_ALLOC_SLOW_RVA: usize = 0x4d9_f450;
const CMP_ALLOC_SLOW_RVA: usize = 0x4e3_2460;

pub(crate) const BIND_SHADER_PARAMS_PROLOGUE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
    0x48, 0x83, 0xec, 0x28, 0x41, 0x0f, 0xb6, 0x28, 0x4c, 0x89, 0xc6, 0x48,
];

pub(crate) const CLEAR_BOUND_SLOTS_PROLOGUE: &[u8] = &[
    0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x48, 0x89, 0xce, 0xe8, 0x42, 0x0b,
    0x0e, 0x00, 0xbf, 0x40, 0xdb, 0x00, 0x00, 0x66, 0x66, 0x66, 0x66, 0x2e,
];

pub(crate) const BIND_GFX_TABLES_PROLOGUE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
    0x48, 0x83, 0xec, 0x38, 0x48, 0x8b, 0xb9, 0xc8, 0x27, 0x01, 0x00, 0x48,
];

pub(crate) const BIND_CMP_TABLES_PROLOGUE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
    0x48, 0x83, 0xec, 0x38, 0x48, 0x8b, 0xb9, 0x48, 0x23, 0x01, 0x00, 0x48,
];

pub(crate) const INDIRECT_DRAW_DISPATCH_PROLOGUE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48,
    0x83, 0xec, 0x40, 0x48, 0x8b, 0xb9, 0xc8, 0x27, 0x01, 0x00, 0x44, 0x89,
];

pub(crate) const INDIRECT_DRAW_OFFSET_PROLOGUE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec,
    0x38, 0x48, 0x8b, 0xb9, 0xc8, 0x27, 0x01, 0x00, 0x48, 0x89, 0xd6, 0x48,
];

static IMAGE_BASE: AtomicUsize = AtomicUsize::new(0);

// ---------------------------------------------------------------------------
// 1. `vic_BindShaderMaterialParams` (`+0x4da8bd0`).

type ClearTrackedFn = unsafe extern "win64" fn(*mut u8, usize, usize, u8);
type CreateCbvFn = unsafe extern "win64" fn(*mut u8, *const CbvDesc, *mut u8);

#[repr(C)]
struct CbvDesc {
    gpu_addr: u64,
    size_bytes: u32,
}

/// Inlined `vic_WriteDynamicCbvRecordGraphics` (`+0x4da8e70`) + `+0x4da8e30`/`+0x4da8e40`.
#[inline(always)]
unsafe fn write_dynamic_cbv_gfx(
    ctx: *mut u8,
    reg_code: u16,
    buf_ptr: usize,
    cb_size: u32,
    base: usize,
) {
    // SAFETY: offsets verified directly against `+0x4da8e30`, `+0x4da8e40`, `+0x4da8e70`.
    unsafe {
        let heap_base = *((base + HEAP_BASE_PTR_RVA) as *const u64);
        let rel_off = (buf_ptr as u32).wrapping_sub(heap_base as u32);
        let slot = (reg_code as usize) >> 2;
        // `ctx + 0x12780 - 0xb340 = ctx + 0x7440`
        let slot_base = ctx.add(0x7440 + (slot << 6));

        (slot_base.add(0x08) as *mut u32).write(cb_size >> 4);
        let flags_ptr = slot_base.add(0x0c) as *mut u16;
        let old_flags = (slot_base.add(0x0c) as *const u32).read();
        flags_ptr.write(((old_flags & 0xffff_f000) | 0x10) as u16);
        (slot_base.add(0x14) as *mut u32).write(rel_off);
        (slot_base.add(0x20) as *mut u64).write(0);

        let desc_dst = *(slot_base.add(0x38) as *const *mut u8);
        let gpu_addr = heap_base.wrapping_add(rel_off as u64);
        let size_plus_15 = cb_size.wrapping_add(15);
        let dev = *((base + DEVICE_PTR_RVA) as *const *mut u8);

        if *dev.add(0x18) == 0 {
            (desc_dst as *mut u64).write(gpu_addr.wrapping_add(0x0010_0000_0000_0000));
            (desc_dst.add(8) as *mut u64)
                .write(0x0002_403c_0000_0000u64 | ((size_plus_15 >> 4) as u64));
        } else {
            let desc = CbvDesc { gpu_addr, size_bytes: size_plus_15 & !15 };
            let vtable = *(dev as *const *const usize);
            let create_cbv: CreateCbvFn = std::mem::transmute(*vtable.add(0x88 / 8));
            create_cbv(dev, &desc, desc_dst);
        }

        // `ctx + 0x12780 - 0x12760 = ctx + 0x20`; `ctx + 0x12780 - 0xd240 = ctx + 0x5540`.
        let dirty = ctx.add(0x20) as *mut u64;
        dirty.write(dirty.read() | (0x1000u64 << (reg_code & 3)));
        (ctx.add(0x5540 + slot * 8) as *mut *mut u8).write(slot_base);
    }
}

/// Fast-path for `+0x4da8e20` → `+0x6b10`: skips the call entirely when the
/// tracked slot at `ctx + 0xdb40 + slot * 8` is already zero.
#[inline(always)]
unsafe fn clear_tracked_cbv_slot(ctx: *mut u8, slot: usize, base: usize) {
    // SAFETY: matches `+0x6b10` lines `140006b1d..140006b6f`.
    unsafe {
        if *(ctx.add(0xdb40 + slot * 8) as *const usize) != 0 {
            let clear_fn: ClearTrackedFn = std::mem::transmute(base + CLEAR_CBV_TRACKED_RVA);
            clear_fn(ctx, slot, 0, 1);
        }
    }
}

/// Fast-path for `+0x4d9dcb0` → `+0x4430`: skips the call entirely when the
/// tracked slot at `ctx + 0xe800 + slot * 8` is already zero.
#[inline(always)]
unsafe fn clear_tracked_srv_slot(ctx: *mut u8, slot: usize, base: usize) {
    // SAFETY: matches `+0x4430` lines `14000443d..14000448f`.
    unsafe {
        if *(ctx.add(0xe800 + slot * 8) as *const usize) != 0 {
            let clear_fn: ClearTrackedFn = std::mem::transmute(base + CLEAR_SRV_TRACKED_RVA);
            clear_fn(ctx, slot, 0, 1);
        }
    }
}

/// Inlined `+0x4ee12a0`: resolves a shader texture/resource slot entry.
#[inline(always)]
unsafe fn resolve_material_resource(table: *const usize, idx: usize, base: usize) -> usize {
    // SAFETY: verified against `+0x4ee12a0`.
    unsafe {
        let raw = *table.add(idx);
        if (raw as isize) >= 0 {
            return raw;
        }
        let masked = raw & 0x7fff_ffff_ffff_ffff;
        if masked == 0 {
            return raw;
        }
        let handle = *((masked as *const u8).add(6) as *const u16) as usize;
        let global_tbl = *((base + TEX_HANDLE_TABLE_RVA) as *const *const u8);
        let entry = global_tbl.add(handle << 4);
        let flags = (entry.add(0x0c) as *const u32).read();
        let b14 = entry.add(0x0e).read();
        if b14.min(flags as u8) == 0 {
            return 0;
        }
        let obj = *(entry as *const *const u8);
        *(obj.add(0x28) as *const usize)
    }
}

/// Core implementation of `vic_BindShaderMaterialParams` (`+0x4da8bd0`).
#[inline(always)]
unsafe fn bind_shader_material_params_inner(
    mat: *const u8,
    ctx: *mut u8,
    mut bc: *const u8,
    base: usize,
) {
    // SAFETY: all offsets verified against `+0x4da8bd0` disassembly.
    unsafe {
        let b0 = *bc;
        if b0 != 0xff {
            let m00 = **(mat as *const *const *const u8);
            let idx = (*m00) as usize;
            let buf_tbl = *(mat.add(0x30) as *const *mut u8);
            let buf_ptr = *(buf_tbl.add(idx << 4) as *const usize);
            let heap_base = *((base + HEAP_BASE_PTR_RVA) as *const usize);
            let rel = buf_ptr.wrapping_sub(heap_base) as u32;
            let slot = (b0 & 0x7f) as usize;

            // Inlined `+0x4da1210` (b0 >= 0) / `+0x4e89080` → `+0x4e89380` (b0 < 0), 1 dword.
            let dst_off = if (b0 & 0x80) == 0 { 0x47a48 } else { 0x475a0 };
            let dst = ctx.add(dst_off + slot * 4) as *mut u32;
            if *dst != rel {
                *dst = rel;
                let dirty_byte = ctx.add(0x24);
                *dirty_byte |= 0x40;
            }

            let m00_2 = **(mat as *const *const *const u8);
            let idx2 = (*m00_2) as usize;
            let stamp = *((base + FRAME_STAMP_RVA) as *const u32) as u64;
            let buf_tbl2 = *(mat.add(0x30) as *const *mut u8);
            (buf_tbl2.add((idx2 << 4) + 8) as *mut u64).write(stamp);
        } else if *bc.add(1) != 0 {
            let m0 = *(mat as *const *const u8);
            let cb_words = *m0.add(0xcfd) as u32;
            let mut m0_for_stamp = m0;
            if cb_words != 0 {
                let reg_code = *((base + DEFAULT_CBV_REG_RVA) as *const u16);
                if reg_code != 0 {
                    let m00 = *(m0 as *const *const u8);
                    let idx = (*m00) as usize;
                    let buf_tbl = *(mat.add(0x30) as *const *const u8);
                    let buf_ptr = *(buf_tbl.add(idx << 4) as *const usize);
                    write_dynamic_cbv_gfx(ctx, reg_code, buf_ptr, cb_words << 2, base);
                    let slot = (reg_code as usize) >> 2;
                    clear_tracked_cbv_slot(ctx, slot, base);
                    (ctx.add(0x70c0 + slot * 2) as *mut u16).write(0);
                    m0_for_stamp = *(mat as *const *const u8);
                }
            }
            let m00 = *(m0_for_stamp as *const *const u8);
            let idx = (*m00) as usize;
            let stamp = *((base + FRAME_STAMP_RVA) as *const u32) as u64;
            let buf_tbl = *(mat.add(0x30) as *const *mut u8);
            (buf_tbl.add((idx << 4) + 8) as *mut u64).write(stamp);
        }

        let tex_count = *bc.add(2) as usize;
        bc = bc.add(3);

        // Bind texture / SRV slots.
        for _ in 0..tex_count {
            let param_idx = *bc as usize;
            let res_tbl = *(mat.add(0x10) as *const *const usize);
            let tex_val = resolve_material_resource(res_tbl, param_idx, base);
            let m00 = **(mat as *const *const *const u8);
            let slot_map = *(m00.add(0x30) as *const *const u16);
            let reg_code = *slot_map.add(param_idx);
            if reg_code != 0 {
                let slot = (reg_code as usize) >> 2;
                let cur = ctx.add(0x40 + slot * 8) as *mut usize;
                if *cur != tex_val {
                    *cur = tex_val;
                    let dirty = ctx.add(0x20) as *mut u64;
                    dirty.write(dirty.read() | (1u64 << (reg_code & 3)));
                    clear_tracked_srv_slot(ctx, slot, base);
                    (ctx.add(0x6200 + slot * 2) as *mut u16).write(0);
                }
            }
            bc = bc.add(1);
        }

        // Bind dynamic CBV slots.
        let cbv_count = *bc as usize;
        if cbv_count != 0 {
            let mut buf_tbl = *(mat.add(0x30) as *const *mut u8);
            for i in 0..cbv_count {
                let param_idx = *bc.add(i + 1) as usize;
                let m00 = **(mat as *const *const *const u8);
                let size_map = *(m00.add(0x18) as *const *const u16);
                let cb_size = *size_map.add(param_idx) as u32;
                if cb_size != 0 {
                    let reg_map = *(m00.add(0x28) as *const *const u16);
                    let reg_code = *reg_map.add(param_idx);
                    if reg_code != 0 {
                        let buf_ptr = *(buf_tbl.add(param_idx << 4) as *const usize);
                        write_dynamic_cbv_gfx(ctx, reg_code, buf_ptr, cb_size, base);
                        let slot = (reg_code as usize) >> 2;
                        clear_tracked_cbv_slot(ctx, slot, base);
                        (ctx.add(0x70c0 + slot * 2) as *mut u16).write(0);
                        buf_tbl = *(mat.add(0x30) as *const *mut u8);
                    }
                }
                let stamp = *((base + FRAME_STAMP_RVA) as *const u32) as u64;
                (buf_tbl.add((param_idx << 4) + 8) as *mut u64).write(stamp);
            }
        }
    }
}

pub extern "win64" fn recomp_bind_shader_material_params(
    mat: *const u8,
    ctx: *mut u8,
    bc: *const u8,
) {
    let base = IMAGE_BASE.load(Relaxed);
    // SAFETY: `IMAGE_BASE` is set once before detours are installed.
    unsafe { bind_shader_material_params_inner(mat, ctx, bc, base) };
}

// ---------------------------------------------------------------------------
// 2. `vic_ClearBoundDescriptorSlots` (`+0x4da9ec0`) with AVX2 zero-skipping.

type ClearPreFn = unsafe extern "win64" fn(*mut u8);
type ReleaseSlotFn = unsafe extern "win64" fn(*mut u8, usize);

const CLEAR_SLOTS_START: usize = 0xdb40;
const CLEAR_SLOTS_END: usize = 0x12180;
const CLEAR_SLOTS_COUNT: usize = (CLEAR_SLOTS_END - CLEAR_SLOTS_START) / 8; // 2,248 pointers
const _: () = assert!(CLEAR_SLOTS_COUNT % 4 == 0);

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn clear_slots_avx2(ctx: *mut u8, release: ReleaseSlotFn) {
    use std::arch::x86_64::{__m256i, _mm256_loadu_si256, _mm256_testz_si256};

    let base_ptr = unsafe { ctx.add(CLEAR_SLOTS_START) as *mut usize };
    let mut i = 0usize;
    while i < CLEAR_SLOTS_COUNT {
        let p = unsafe { base_ptr.add(i) };
        let v = unsafe { _mm256_loadu_si256(p as *const __m256i) };
        if _mm256_testz_si256(v, v) == 0 {
            for k in 0..4 {
                let slot_ptr = unsafe { p.add(k) };
                let val = unsafe { slot_ptr.read() };
                if val != 0 {
                    unsafe {
                        release(ctx, val);
                        slot_ptr.write(0);
                    }
                }
            }
        }
        i += 4;
    }
}

unsafe fn clear_slots_scalar(ctx: *mut u8, release: ReleaseSlotFn) {
    let base_ptr = unsafe { ctx.add(CLEAR_SLOTS_START) as *mut usize };
    for i in 0..CLEAR_SLOTS_COUNT {
        let slot_ptr = unsafe { base_ptr.add(i) };
        let val = unsafe { slot_ptr.read() };
        if val != 0 {
            unsafe {
                release(ctx, val);
                slot_ptr.write(0);
            }
        }
    }
}

pub extern "win64" fn recomp_clear_bound_descriptor_slots(ctx: *mut u8) {
    let base = IMAGE_BASE.load(Relaxed);
    // SAFETY: matches `+0x4da9ec0` exactly.
    unsafe {
        let pre: ClearPreFn = std::mem::transmute(base + CLEAR_SLOTS_PRE_RVA);
        pre(ctx);
        let release: ReleaseSlotFn = std::mem::transmute(base + RELEASE_BOUND_SLOT_RVA);
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") {
            clear_slots_avx2(ctx, release);
            return;
        }
        clear_slots_scalar(ctx, release);
    }
}

// ---------------------------------------------------------------------------
// 3. `vic_BindGraphicsDescriptorTables` (`+0x248c2a0`) &
//    `vic_BindComputeDescriptorTables` (`+0x248c6b0`).

type VoidCtxFn = unsafe extern "win64" fn(*mut u8);
type SetPsoVtableFn = unsafe extern "win64" fn(*mut u8, *const u8);
type SetRootSigVtableFn = unsafe extern "win64" fn(*mut u8, *const u8);
type SetRootTableVtableFn = unsafe extern "win64" fn(*mut u8, u32, u64);
type SetRootViewVtableFn = unsafe extern "win64" fn(*mut u8, u32, u64);
type SetRootConstsVtableFn = unsafe extern "win64" fn(*mut u8, u32, u32, *const u32, u32);
type RingAllocSlowFn = unsafe extern "win64" fn(*mut u8, u32, u32) -> *mut u8;
type FillTableFn = unsafe extern "win64" fn(*mut u8, *const u8, *mut u8);

#[inline(always)]
unsafe fn emit_root_table(cmd_list: *mut u8, root_idx: u32, gpu_handle: u64) {
    // SAFETY: exact D3D12.X packet encoding verified against `+0x248c42c..+0x248c46b`.
    unsafe {
        let cur = *(cmd_list.add(0x18) as *const *mut u8);
        let end = *(cmd_list.add(0x30) as *const *mut u8);
        if cur < end {
            let hdr = *(cmd_list.add(0x344 + (root_idx as usize) * 4) as *const u32);
            if hdr <= 0x3fff_ffff {
                *cmd_list.add(0x140) = 1;
            }
            (cur as *mut u32).write(hdr);
            (cur.add(4) as *mut u32).write(gpu_handle as u32);
            (cmd_list.add(0x18) as *mut *mut u8).write(cur.add(8));
        } else {
            let vt = *(cmd_list as *const *const usize);
            let f: SetRootTableVtableFn = std::mem::transmute(*vt.add(0x118 / 8));
            f(cmd_list, root_idx, gpu_handle);
        }
    }
}

#[inline(always)]
unsafe fn emit_root_view(cmd_list: *mut u8, root_idx: u32, gpu_va: u64, vtable_off: usize) {
    // SAFETY: exact D3D12.X packet encoding verified against `+0x248c4ed..+0x248c52d`.
    unsafe {
        let cur = *(cmd_list.add(0x18) as *const *mut u8);
        let end = *(cmd_list.add(0x30) as *const *mut u8);
        if cur < end {
            let hdr = *(cmd_list.add(0x344 + (root_idx as usize) * 4) as *const u32);
            if hdr <= 0x3fff_ffff {
                *cmd_list.add(0x140) = 1;
            }
            (cur as *mut u32).write(hdr);
            (cur.add(4) as *mut u64).write_unaligned(gpu_va);
            (cmd_list.add(0x18) as *mut *mut u8).write(cur.add(12));
        } else {
            let vt = *(cmd_list as *const *const usize);
            let f: SetRootViewVtableFn = std::mem::transmute(*vt.add(vtable_off / 8));
            f(cmd_list, root_idx, gpu_va);
        }
    }
}

#[inline(always)]
unsafe fn bind_descriptor_tables_impl<const IS_COMPUTE: bool>(ctx: *mut u8, base: usize) {
    let ring_off: usize = if IS_COMPUTE { 0x12300 } else { 0x12780 };
    let cmd_list_off: usize = if IS_COMPUTE { 0x12348 } else { 0x127c8 };
    let ensure_rva: usize = if IS_COMPUTE { CMP_ENSURE_CMDLIST_RVA } else { GFX_ENSURE_CMDLIST_RVA };
    let pso_cache_off: usize = if IS_COMPUTE { 0x31cc8 } else { 0x32148 };
    let root_sig_cache_off: usize = if IS_COMPUTE { 0x31cd0 } else { 0x32150 };
    let root_sig_dirty_off: usize = if IS_COMPUTE { 0x24 } else { 0x1252c };
    let pre_bind_rva: usize = if IS_COMPUTE { CMP_PRE_BIND_RVA } else { GFX_PRE_BIND_RVA };
    let dirty_mask_off: usize = if IS_COMPUTE { 0x20 } else { 0x12528 };
    let persistent_gpu_off: usize = if IS_COMPUTE { 0x31ce0 } else { 0x32160 };
    let cached_gpu_off: usize = if IS_COMPUTE { 0x31d00 } else { 0x479e0 };
    let alloc_slow_rva: usize = if IS_COMPUTE { CMP_ALLOC_SLOW_RVA } else { GFX_ALLOC_SLOW_RVA };
    let fill_fallback_rva: usize = if IS_COMPUTE {
        super::tables::CMP_TABLE_FILL_RVA
    } else {
        super::tables::GFX_TABLE_FILL_RVA
    };
    let root_consts_off: usize = if IS_COMPUTE { 0x47120 } else { 0x475a0 };

    // SAFETY: verified instruction-for-instruction against `+0x248c2a0` and `+0x248c6b0`.
    unsafe {
        let ring_ctx = ctx.add(ring_off);
        let mut cmd_list = *(ctx.add(cmd_list_off) as *const *mut u8);
        if cmd_list.is_null() {
            let ensure: VoidCtxFn = std::mem::transmute(base + ensure_rva);
            ensure(ring_ctx);
            cmd_list = *(ctx.add(cmd_list_off) as *const *mut u8);
        }

        let pipe = *(ctx.add(0x10) as *const *const u8);

        // 1. Pipeline state update (if changed).
        let pso = *(pipe.add(0x120) as *const *const u8);
        if *(ctx.add(pso_cache_off) as *const *const u8) != pso {
            let skip_pso = !IS_COMPUTE
                && ((*(pipe.add(0x50) as *const u64) & 0x0300_0000_0000_0000) == 0x0200_0000_0000_0000);
            if !skip_pso {
                (ctx.add(pso_cache_off) as *mut *const u8).write(pso);
                std::ptr::copy_nonoverlapping(pso.add(0x10), cmd_list.add(0x544), 32);

                let cur = *(cmd_list.add(0x18) as *const *mut u8);
                let end = *(cmd_list.add(0x30) as *const *mut u8);
                if cur < end {
                    std::ptr::copy_nonoverlapping(pso.add(0x10), cur, 28);
                    (cmd_list.add(0x18) as *mut *mut u8).write(cur.add(0x1c));
                    *cmd_list.add(0x140) = 1;
                    let w20 = *(pso.add(0x20) as *const u32);
                    *cmd_list.add(0x141) = ((w20 >> 20) & 1) as u8;
                } else {
                    let vt = *(cmd_list as *const *const usize);
                    let set_pso: SetPsoVtableFn = std::mem::transmute(*vt.add(0xc8 / 8));
                    set_pso(cmd_list, pso);
                }

                if !IS_COMPUTE {
                    (ctx.add(0x123b0) as *mut u64).write(0);
                    (ctx.add(0x12520) as *mut u64).write(0x0000_03ff_fffd_ffff);
                }
            }
        }

        // 2. Root signature update (if changed).
        let root_sig = *(pipe.add(0x118) as *const *const u8);
        if *(ctx.add(root_sig_cache_off) as *const *const u8) != root_sig {
            let vt = *(cmd_list as *const *const usize);
            let set_rs: SetRootSigVtableFn = std::mem::transmute(*vt.add(0x108 / 8));
            set_rs(cmd_list, root_sig);
            let rs_after = *(pipe.add(0x118) as *const *const u8);
            (ctx.add(root_sig_cache_off) as *mut *const u8).write(rs_after);
            let dirty_b = ctx.add(root_sig_dirty_off);
            *dirty_b |= 0x70;
        }

        // 3. Title pre-bind hook.
        let pre_bind: VoidCtxFn = std::mem::transmute(base + pre_bind_rva);
        pre_bind(ring_ctx);

        // 4. Bind up to 4 root descriptor tables (directly calling Rust ring + table fill!).
        let skip_tables = !IS_COMPUTE && *(pipe.add(0x108) as *const i32) == -1;
        if !skip_tables {
            let tables_direct = super::tables::is_active();
            let stride = *((base + DESC_STRIDE_RVA) as *const u32);
            let ring_base = *((base + RING_BASE_PTR_RVA) as *const u64);
            let gpu_offset = *((base + DESC_GPU_OFFSET_RVA) as *const u64);

            for i in 0..4usize {
                let root_idx = *pipe.add(0x108 + i);
                if root_idx == 0xff {
                    continue;
                }
                let dirty = *(ctx.add(dirty_mask_off) as *const u64);
                let layout = *(pipe.add(0xe8 + i * 8) as *const *const u8);
                let persistent = *(ctx.add(persistent_gpu_off + i * 8) as *const u64);

                let table_dirty = ((dirty >> i) & 0x1011) != 0;
                let cached = *(ctx.add(cached_gpu_off + i * 8) as *const u64);

                if table_dirty || cached == 0 {
                    let gpu_handle = if persistent != 0 {
                        persistent
                    } else {
                        let count = *(layout.add(8) as *const u16) as u32;
                        let bytes = count.wrapping_mul(stride);
                        // Collapsed 7-hop thunk chain -> direct inline bump alloc!
                        let mut cpu_ptr =
                            super::ring::bump_alloc_fast_inner(ring_ctx, bytes, stride, ring_base);
                        if cpu_ptr.is_null() {
                            let slow: RingAllocSlowFn = std::mem::transmute(base + alloc_slow_rva);
                            cpu_ptr = slow(ring_ctx, bytes, stride);
                        }
                        if tables_direct {
                            if IS_COMPUTE {
                                super::tables::fill_compute_direct(ring_ctx, layout, cpu_ptr);
                            } else {
                                super::tables::fill_graphics_direct(ring_ctx, layout, cpu_ptr);
                            }
                        } else {
                            let fill: FillTableFn = std::mem::transmute(base + fill_fallback_rva);
                            fill(ring_ctx, layout, cpu_ptr);
                        }
                        (cpu_ptr as u64).wrapping_add(gpu_offset)
                    };
                    (ctx.add(cached_gpu_off + i * 8) as *mut u64).write(gpu_handle);
                    let ridx = *pipe.add(0x108 + i) as u32;
                    emit_root_table(cmd_list, ridx, gpu_handle);
                } else if (dirty & (1u64 << 17)) != 0 {
                    emit_root_table(cmd_list, root_idx as u32, cached);
                }
            }
        }

        // 5. Root CBVs (bit 36 = 0x24).
        let mut dirty = *(ctx.add(dirty_mask_off) as *const u64);
        if (dirty & (1u64 << 36)) != 0 {
            let mut count = *pipe.add(0x111);
            if count != 0 {
                let mut k = 0usize;
                while k < count as usize {
                    let ridx = (*pipe.add(0x110) as usize + k) as u32;
                    let gpu_va = *(ctx.add(0xdac0 + k * 8) as *const u64);
                    emit_root_view(cmd_list, ridx, gpu_va, 0x158);
                    count = *pipe.add(0x111);
                    k += 1;
                }
                dirty = *(ctx.add(dirty_mask_off) as *const u64);
            }
        }

        // 6. Root SRVs (bit 37 = 0x25).
        if (dirty & (1u64 << 37)) != 0 {
            let mut count = *pipe.add(0x113);
            if count != 0 {
                let mut k = 0usize;
                while k < count as usize {
                    let ridx = (*pipe.add(0x112) as usize + k) as u32;
                    let gpu_va = *(ctx.add(0xdb00 + k * 8) as *const u64);
                    emit_root_view(cmd_list, ridx, gpu_va, 0x168);
                    count = *pipe.add(0x113);
                    k += 1;
                }
                dirty = *(ctx.add(dirty_mask_off) as *const u64);
            }
        }

        // 7. Root 32-bit constants (bit 38 = 0x26).
        if (dirty & (1u64 << 38)) != 0 {
            let count = *pipe.add(0x10f) as u32;
            if count != 0 {
                let ridx = *pipe.add(0x10e) as u32;
                let src = ctx.add(root_consts_off) as *const u32;
                let cur = *(cmd_list.add(0x18) as *const *mut u8);
                let end = *(cmd_list.add(0x30) as *const *mut u8);
                if cur < end {
                    let hdr = *(cmd_list.add(0x344 + (ridx as usize) * 4) as *const u32);
                    if hdr <= 0x3fff_ffff {
                        *cmd_list.add(0x140) = 1;
                    }
                    let pkt = hdr.wrapping_add(count.wrapping_sub(1) << 16);
                    (cur as *mut u32).write(pkt);
                    std::ptr::copy_nonoverlapping(src, cur.add(4) as *mut u32, count as usize);
                    (cmd_list.add(0x18) as *mut *mut u8).write(cur.add(4 + (count as usize) * 4));
                } else {
                    let vt = *(cmd_list as *const *const usize);
                    let set_consts: SetRootConstsVtableFn = std::mem::transmute(*vt.add(0x138 / 8));
                    set_consts(cmd_list, ridx, count, src, 0);
                }
            }
        }

        // Clear dirty mask.
        (ctx.add(dirty_mask_off) as *mut u64).write(0);
    }
}

pub extern "win64" fn recomp_bind_gfx_descriptor_tables(ctx: *mut u8) {
    let base = IMAGE_BASE.load(Relaxed);
    unsafe { bind_descriptor_tables_impl::<false>(ctx, base) };
}

pub extern "win64" fn recomp_bind_cmp_descriptor_tables(ctx: *mut u8) {
    let base = IMAGE_BASE.load(Relaxed);
    unsafe { bind_descriptor_tables_impl::<true>(ctx, base) };
}

// ---------------------------------------------------------------------------
// 4. `vic_IndirectDrawDispatch` (`+0x4e33e10`) &
//    `vic_IndirectDrawOffset` (`+0x555e800`) — hot render-thread ExecuteIndirect
//    frontends (#5 & #11 on render threads).

type DirtyCbFn = unsafe extern "win64" fn(*mut u8, u64, usize);
type FlushStateFn = unsafe extern "win64" fn(*mut u8, u64);
type ExecuteIndirectVtableFn =
    unsafe extern "win64" fn(*mut u8, *const u8, u32, usize, u64, usize, u64);

const DIRTY_MASK_LO: u64 = 0x0000_03ff_fffd_ffff;
const DIRTY_MASK_HI: u64 = 0x0000_0372_0002_f0ff;
const DIRTY_TABLE_BITS: u64 = 0x0000_0070_0000_f0ff;

/// Shared state-flush prefix for `+0x4e33e10` and `+0x555e800`.
/// Replaces both `LOCK CMPXCHG` retry loops (`+0x4000000` / `-0x4000000`) with
/// single `fetch_add` / `fetch_sub` (`LOCK XADD`) instructions.
#[inline(always)]
unsafe fn indirect_draw_flush_prefix(ctx: *mut u8, base: usize) -> *mut u8 {
    // SAFETY: offsets verified directly against `+0x4e33e10` and `+0x555e800`.
    unsafe {
        let ring_ctx = ctx.add(0x12780);
        let mut cmd_list = *(ctx.add(0x127c8) as *const *mut u8);
        if cmd_list.is_null() {
            let ensure: VoidCtxFn = std::mem::transmute(base + GFX_ENSURE_CMDLIST_RVA);
            ensure(ring_ctx);
            cmd_list = *(ctx.add(0x127c8) as *const *mut u8);
        }

        let d0 = *(ctx.add(0x20) as *const u64);
        let cur_lo = *(ctx.add(0x12520) as *const u64);
        let cur_hi = *(ctx.add(0x12528) as *const u64);
        let merged_lo = (d0 & DIRTY_MASK_LO) | cur_lo;
        let merged_hi = (d0 & DIRTY_MASK_HI) | cur_hi;
        (ctx.add(0x12520) as *mut u64).write(merged_lo);
        (ctx.add(0x12528) as *mut u64).write(merged_hi);
        (ctx.add(0x20) as *mut u64).write(0);

        let mut flush_bits = merged_lo;
        if (merged_lo & 0x0000_0300_0000_0000) != 0 {
            let cb_addr = *(ctx.add(0x122c0) as *const usize);
            if cb_addr != 0 {
                let ref_atomic = &*(*(ctx.add(0x12198) as *const *const AtomicU32));
                ref_atomic.fetch_add(0x0400_0000, AcqRel);
                let cb: DirtyCbFn = std::mem::transmute(cb_addr);
                let user = *(ctx.add(0x122c8) as *const usize);
                cb(ctx, merged_lo, user);
                ref_atomic.fetch_sub(0x0400_0000, AcqRel);
                flush_bits = *(ctx.add(0x12520) as *const u64);
            }
        }

        if (flush_bits & !DIRTY_TABLE_BITS) != 0 {
            let d1 = *(ctx.add(0x20) as *const u64);
            (ctx.add(0x20) as *mut u64).write(0);
            let p_hi = ctx.add(0x12528) as *mut u64;
            p_hi.write(p_hi.read() | d1);
            (ctx.add(0x12520) as *mut u64).write(0);
            let full_flush: FlushStateFn = std::mem::transmute(base + FLUSH_STATE_FULL_RVA);
            full_flush(ctx, flush_bits | d1);
        } else if flush_bits != 0 {
            let d1 = *(ctx.add(0x20) as *const u64);
            (ctx.add(0x20) as *mut u64).write(0);
            let p_hi = ctx.add(0x12528) as *mut u64;
            p_hi.write(p_hi.read() | d1);
            (ctx.add(0x12520) as *mut u64).write(0);
            let light_flush: FlushStateFn = std::mem::transmute(base + FLUSH_STATE_LIGHT_RVA);
            light_flush(ctx, flush_bits | d1);
        }

        if (merged_lo & DIRTY_TABLE_BITS) != 0 {
            let p_hi = ctx.add(0x12528) as *mut u64;
            p_hi.write(p_hi.read() | DIRTY_TABLE_BITS);
        }

        *ctx.add(0x121a4) = 1;
        let pre_bind: VoidCtxFn = std::mem::transmute(base + GFX_PRE_BIND_RVA);
        pre_bind(ring_ctx);
        cmd_list
    }
}

/// Replacement for `FUN_144e33e10` (`+0x4e33e10`).
pub extern "win64" fn recomp_indirect_draw_dispatch(ctx: *mut u8, arg_obj: *const u8, extra_off: u32) {
    let base = IMAGE_BASE.load(Relaxed);
    // SAFETY: verified against `+0x4e33e10` lines `144e33f4d..144e33ffc`.
    unsafe {
        let cmd_list = indirect_draw_flush_prefix(ctx, base);
        if *(ctx.add(0x32148) as *const usize) != 0 {
            let arg_buf = *(arg_obj.add(0x20) as *const usize);
            let flags = *(arg_obj.add(0x10) as *const u16);
            let base_off = if (flags & 0x2040) != 0 {
                *(arg_obj.add(0x14) as *const u32)
            } else {
                0
            };
            let arg_offset = base_off.wrapping_add(extra_off) as u64;
            let cmd_sig = *((base + INDIRECT_CMD_SIG_RVA) as *const *const u8);
            let vt = *(cmd_list as *const *const usize);
            let exec_ind: ExecuteIndirectVtableFn = std::mem::transmute(*vt.add(0x1e8 / 8));
            exec_ind(cmd_list, cmd_sig, 1, arg_buf, arg_offset, 0, 0);
        }
    }
}

/// Replacement for `FUN_14555e800` (`+0x555e800`).
pub extern "win64" fn recomp_indirect_draw_offset(ctx: *mut u8, ptr: u64) {
    let base = IMAGE_BASE.load(Relaxed);
    // SAFETY: verified against `+0x555e800` lines `14555e93c..14555e97c`.
    unsafe {
        let cmd_list = indirect_draw_flush_prefix(ctx, base);
        if *(ctx.add(0x32148) as *const usize) != 0 {
            let heap_base = *((base + HEAP_BASE_PTR_RVA) as *const u64);
            let arg_offset = ptr.wrapping_sub(heap_base);
            let arg_buf = *((base + INDIRECT_ARG_BUF_RVA) as *const usize);
            let cmd_sig = *((base + INDIRECT_CMD_SIG_RVA) as *const *const u8);
            let vt = *(cmd_list as *const *const usize);
            let exec_ind: ExecuteIndirectVtableFn = std::mem::transmute(*vt.add(0x1e8 / 8));
            exec_ind(cmd_list, cmd_sig, 1, arg_buf, arg_offset, 0, 0);
        }
    }
}

// ---------------------------------------------------------------------------
// Installation.

#[cfg(windows)]
pub(crate) unsafe fn apply(base: usize, size: usize, pool: &mut super::DetourPool) -> usize {
    IMAGE_BASE.store(base, Relaxed);

    let targets = [
        FunctionTarget {
            name: "vic_BindShaderMaterialParams",
            offset: BIND_SHADER_PARAMS_RVA,
            prologue: BIND_SHADER_PARAMS_PROLOGUE,
            replacement: recomp_bind_shader_material_params as *const () as usize,
        },
        FunctionTarget {
            name: "vic_ClearBoundDescriptorSlots",
            offset: CLEAR_BOUND_SLOTS_RVA,
            prologue: CLEAR_BOUND_SLOTS_PROLOGUE,
            replacement: recomp_clear_bound_descriptor_slots as *const () as usize,
        },
        FunctionTarget {
            name: "vic_BindGraphicsDescriptorTables",
            offset: BIND_GFX_TABLES_RVA,
            prologue: BIND_GFX_TABLES_PROLOGUE,
            replacement: recomp_bind_gfx_descriptor_tables as *const () as usize,
        },
        FunctionTarget {
            name: "vic_BindComputeDescriptorTables",
            offset: BIND_CMP_TABLES_RVA,
            prologue: BIND_CMP_TABLES_PROLOGUE,
            replacement: recomp_bind_cmp_descriptor_tables as *const () as usize,
        },
        FunctionTarget {
            name: "vic_IndirectDrawDispatch",
            offset: INDIRECT_DRAW_DISPATCH_RVA,
            prologue: INDIRECT_DRAW_DISPATCH_PROLOGUE,
            replacement: recomp_indirect_draw_dispatch as *const () as usize,
        },
        FunctionTarget {
            name: "vic_IndirectDrawOffset",
            offset: INDIRECT_DRAW_OFFSET_RVA,
            prologue: INDIRECT_DRAW_OFFSET_PROLOGUE,
            replacement: recomp_indirect_draw_offset as *const () as usize,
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
                    "surgical recomp [render]: replaced"
                );
            }
            RecompStatus::Differs => {
                tracing::warn!(
                    func = t.name,
                    offset = format_args!("{:#x}", t.offset),
                    "surgical recomp [render]: prologue differs, skipped"
                );
            }
            RecompStatus::Failed(why) => {
                tracing::warn!(
                    func = t.name,
                    offset = format_args!("{:#x}", t.offset),
                    why,
                    "surgical recomp [render]: detour install failed"
                );
            }
        }
    }
    replaced
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static RELEASED: Mutex<Vec<usize>> = Mutex::new(Vec::new());

    unsafe extern "win64" fn record_release(_ctx: *mut u8, val: usize) {
        RELEASED.lock().unwrap().push(val);
    }

    #[test]
    fn clear_slots_avx2_and_scalar_preserve_exact_order_and_zero_all() {
        let mut ctx_words = vec![0u64; (CLEAR_SLOTS_END + 64) / 8];
        let ctx = ctx_words.as_mut_ptr() as *mut u8;
        let base_ptr = unsafe { ctx.add(CLEAR_SLOTS_START) as *mut usize };
        let indices = [0usize, 3, 4, 17, 407, 408, 1025, CLEAR_SLOTS_COUNT - 1];
        for (k, &idx) in indices.iter().enumerate() {
            unsafe { base_ptr.add(idx).write(0x1000 + k) };
        }

        RELEASED.lock().unwrap().clear();
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") {
            unsafe { clear_slots_avx2(ctx, record_release) };
        } else {
            unsafe { clear_slots_scalar(ctx, record_release) };
        }

        let got = RELEASED.lock().unwrap().clone();
        let expected: Vec<usize> = (0..indices.len()).map(|k| 0x1000 + k).collect();
        assert_eq!(got, expected);
        for i in 0..CLEAR_SLOTS_COUNT {
            assert_eq!(unsafe { base_ptr.add(i).read() }, 0);
        }
    }
}
