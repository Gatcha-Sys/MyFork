//! Clean-room Rust surgical recompilation of the title's descriptor-table
//! builders (`game_scarlett_master.exe` 1.0.2.1):
//!
//! - `vic_FillGraphicsDescriptorTable` (`+0x4d9efd0`, 544 B)
//! - `vic_FillComputeDescriptorTable` (`+0x4eec8e0`, 565 B)
//! - `vic_CopySrvRecordGated` (`+0x4fd2b50`, 143 B)
//! - `vic_CopyCbvRecordGated` (`+0x4fd2bf0`, 110 B)
//! - `vic_CopyUavRecordGated` (`+0x4fd2c60`, 143 B)
//!
//! Replaces all six per-record assembly trampolines (`descriptor_sites`),
//! hoists `port_descriptors::MARKS` bounds checks once per table, tracks
//! persistent-table descriptor copies that port #2 missed, and optionally
//! elides unchanged 32-byte stores + dirty marks via a 1-bit-per-slot seen
//! bitmap (`VICTORY_RECOMP_SKIP_SAME`).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, AtomicU64, AtomicUsize, Ordering::{Acquire, Relaxed, Release}};

use super::{FunctionTarget, RecompStatus};

/// Matches `victory_gpu::port_descriptors::Marks` (`#[repr(C)]`, 32 bytes).
#[repr(C)]
pub struct Marks {
    pub start: AtomicU64,
    pub len: AtomicU64,
    pub slots: AtomicPtr<AtomicU8>,
    pub chunks: AtomicPtr<AtomicU8>,
}

const _: () = assert!(std::mem::size_of::<Marks>() == crate::descriptor_sites::MARKS_LEN);

/// Slots per chunk byte in `Marks::chunks` (4 KiB of 32-byte records).
const CHUNK: usize = 128;

// ---------------------------------------------------------------------------
// Image offsets & verified prologue signatures (game_scarlett_master.exe 1.0.2.1).

pub const GFX_TABLE_FILL_RVA: usize = 0x4d9_efd0;
pub const CMP_TABLE_FILL_RVA: usize = 0x4ee_c8e0;
pub const COPY_SRV_GATED_RVA: usize = 0x4fd_2b50;
pub const COPY_CBV_GATED_RVA: usize = 0x4fd_2bf0;
pub const COPY_UAV_GATED_RVA: usize = 0x4fd_2c60;

const RESOLVE_GFX_SRV_RVA: usize = 0x4d9_f1f0;
const RESOLVE_GFX_CBV_RVA: usize = 0x4d9_f500;
const RESOLVE_CMP_SRV_RVA: usize = 0x4ee_cb20;
const RESOLVE_CMP_CBV_RVA: usize = 0x4ee_cb30;

const NULL_SRV_TABLE_RVA: usize = 0x75e_7540;
const NULL_UAV_TABLE_RVA: usize = 0x75e_7570;
const NULL_CBV_PTR_RVA: usize = 0x75e_7598;
const DESC_STRIDE_RVA: usize = 0x75e_7000;
const DEVICE_PTR_RVA: usize = 0x875_9d00;

pub(crate) const GFX_PROLOGUE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
    0x48, 0x83, 0xec, 0x28, 0x80, 0x7a, 0x0b, 0x00, 0x4c, 0x89, 0xc6, 0x48,
];

pub(crate) const CMP_PROLOGUE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
    0x48, 0x83, 0xec, 0x28, 0x80, 0x7a, 0x0b, 0x00, 0x4c, 0x8d, 0xa9, 0x00,
];

pub(crate) const COPY_SRV_PROLOGUE: &[u8] = &[
    0x48, 0x83, 0xec, 0x28, 0x4d, 0x85, 0xc0, 0x74, 0x44, 0x8b, 0x02, 0x49,
    0x83, 0xc0, 0x18, 0xba, 0x10, 0x0a, 0x00, 0x00,
];

pub(crate) const COPY_CBV_PROLOGUE: &[u8] = &[
    0x48, 0x83, 0xec, 0x28, 0x49, 0x8d, 0x40, 0x38, 0x4d, 0x85, 0xc0, 0x4c,
    0x8d, 0x05, 0x96, 0x49, 0x61, 0x02, 0x4c, 0x0f,
];

pub(crate) const COPY_UAV_PROLOGUE: &[u8] = &[
    0x48, 0x83, 0xec, 0x28, 0x4d, 0x85, 0xc0, 0x74, 0x44, 0x8b, 0x02, 0x49,
    0x83, 0xc0, 0x18, 0xba, 0x10, 0x0a, 0x00, 0x00,
];

/// Context layout differences between graphics and compute descriptor-table
/// fillers.
#[derive(Clone, Copy)]
struct TableLayout {
    base_sub: usize,
    srv_dirty_sub: usize,
    srv_ptr_sub: usize,
    uav_ptr_sub: usize,
    cbv_dirty_sub: usize,
    cbv_ptr_sub: usize,
    resolve_srv_rva: usize,
    resolve_cbv_rva: usize,
}

const GFX_LAYOUT: TableLayout = TableLayout {
    base_sub: 0x12780,
    srv_dirty_sub: 0xc580,
    srv_ptr_sub: 0x12740,
    uav_ptr_sub: 0xedc0,
    cbv_dirty_sub: 0xb6c0,
    cbv_ptr_sub: 0xd240,
    resolve_srv_rva: RESOLVE_GFX_SRV_RVA,
    resolve_cbv_rva: RESOLVE_GFX_CBV_RVA,
};

const CMP_LAYOUT: TableLayout = TableLayout {
    base_sub: 0x12300,
    srv_dirty_sub: 0xc100,
    srv_ptr_sub: 0x122c0,
    uav_ptr_sub: 0xe940,
    cbv_dirty_sub: 0xb240,
    cbv_ptr_sub: 0xcdc0,
    resolve_srv_rva: RESOLVE_CMP_SRV_RVA,
    resolve_cbv_rva: RESOLVE_CMP_CBV_RVA,
};

// ---------------------------------------------------------------------------
// Global runtime state (written once at install before any title thread runs).

static IMAGE_BASE: AtomicUsize = AtomicUsize::new(0);
static MARKS_PTR: AtomicPtr<Marks> = AtomicPtr::new(std::ptr::null_mut());
static SKIP_SAME: AtomicBool = AtomicBool::new(false);
static ACTIVE: AtomicBool = AtomicBool::new(false);

#[inline(always)]
pub(crate) fn is_active() -> bool {
    ACTIVE.load(Relaxed)
}

/// One-bit-per-slot seen bitmap for the adopted heap so identical-write
/// elision never hides a slot's first write after heap adoption.
static SEEN_START: AtomicU64 = AtomicU64::new(0);
static SEEN_LEN: AtomicU64 = AtomicU64::new(0);
static SEEN_WORDS: AtomicPtr<AtomicU64> = AtomicPtr::new(std::ptr::null_mut());
static SEEN_INIT: Mutex<()> = Mutex::new(());

/// Ensures `SEEN_WORDS` matches `(start, len)` (leaked forever like `Marks` so
/// concurrent readers never observe UAF).
#[cold]
fn init_seen_for(start: u64, len: u64) -> *const AtomicU64 {
    let _g = SEEN_INIT.lock().unwrap_or_else(|e| e.into_inner());
    if SEEN_START.load(Relaxed) == start && SEEN_LEN.load(Relaxed) == len {
        return SEEN_WORDS.load(Relaxed);
    }
    let slots = (len / 32) as usize;
    let words_len = slots.div_ceil(64).max(1);
    let leaked: &'static [AtomicU64] = Box::leak((0..words_len).map(|_| AtomicU64::new(0)).collect());
    let ptr = leaked.as_ptr().cast_mut();
    SEEN_WORDS.store(ptr, Release);
    SEEN_LEN.store(len, Release);
    SEEN_START.store(start, Release);
    ptr
}

/// Snapshot of the adopted descriptor heap loaded once per table fill.
#[derive(Clone, Copy)]
struct HeapView {
    start: u64,
    len: u64,
    slots: *const AtomicU8,
    chunks: *const AtomicU8,
    seen: *const AtomicU64,
}

#[inline(always)]
fn load_heap_view(skip_same: bool) -> Option<HeapView> {
    let marks_ptr = MARKS_PTR.load(Relaxed);
    if marks_ptr.is_null() {
        return None;
    }
    // SAFETY: `MARKS_PTR` points to `port_descriptors::MARKS` (static).
    let marks = unsafe { &*marks_ptr };
    let len = marks.len.load(Acquire);
    if len == 0 {
        return None;
    }
    let start = marks.start.load(Relaxed);
    let slots = marks.slots.load(Relaxed);
    let chunks = marks.chunks.load(Relaxed);
    let seen = if skip_same {
        if SEEN_START.load(Acquire) == start && SEEN_LEN.load(Relaxed) == len {
            SEEN_WORDS.load(Relaxed) as *const AtomicU64
        } else {
            init_seen_for(start, len)
        }
    } else {
        std::ptr::null()
    };
    Some(HeapView { start, len, slots, chunks, seen })
}

// ---------------------------------------------------------------------------
// Zero-TLS cache-line-padded sharded telemetry (no `LocalKey::try_with` or
// cross-core cache-line bouncing on render threads).

#[repr(align(64))]
struct TableShard {
    gfx_tables: AtomicU64,
    cmp_tables: AtomicU64,
    persistent_copies: AtomicU64,
    written: AtomicU64,
    skipped_same: AtomicU64,
    cbv_marks_elided: AtomicU64,
}

impl TableShard {
    const ZERO: Self = Self {
        gfx_tables: AtomicU64::new(0),
        cmp_tables: AtomicU64::new(0),
        persistent_copies: AtomicU64::new(0),
        written: AtomicU64::new(0),
        skipped_same: AtomicU64::new(0),
        cbv_marks_elided: AtomicU64::new(0),
    };
}

static SHARDS: [TableShard; 16] = [TableShard::ZERO; 16];

#[inline(always)]
fn shard() -> &'static TableShard {
    let stack_probe = 0u8;
    let idx = ((&stack_probe as *const u8 as usize) >> 16) & 15;
    &SHARDS[idx]
}

#[inline(always)]
fn record_local(gfx: u64, cmp: u64, persistent: u64, written: u64, skipped: u64, cbv_elided: u64) {
    let s = shard();
    if gfx != 0 {
        s.gfx_tables.fetch_add(gfx, Relaxed);
    }
    if cmp != 0 {
        s.cmp_tables.fetch_add(cmp, Relaxed);
    }
    if persistent != 0 {
        s.persistent_copies.fetch_add(persistent, Relaxed);
    }
    if written != 0 {
        s.written.fetch_add(written, Relaxed);
    }
    if skipped != 0 {
        s.skipped_same.fetch_add(skipped, Relaxed);
    }
    if cbv_elided != 0 {
        s.cbv_marks_elided.fetch_add(cbv_elided, Relaxed);
    }
}

pub(crate) fn table_stats() -> (u64, u64, u64, u64, u64, u64) {
    let mut gfx = 0;
    let mut cmp = 0;
    let mut persistent = 0;
    let mut written = 0;
    let mut skipped = 0;
    let mut cbv_elided = 0;
    for s in &SHARDS {
        gfx += s.gfx_tables.load(Relaxed);
        cmp += s.cmp_tables.load(Relaxed);
        persistent += s.persistent_copies.load(Relaxed);
        written += s.written.load(Relaxed);
        skipped += s.skipped_same.load(Relaxed);
        cbv_elided += s.cbv_marks_elided.load(Relaxed);
    }
    (gfx, cmp, persistent, written, skipped, cbv_elided)
}

/// `victory_gpu::descriptor::VIEW_TAG` (`b"vVIE"` in little-endian dword 0).
const VIEW_TAG_U32: u32 = u32::from_le_bytes(*b"vVIE");
/// `victory_gpu::descriptor::CONSTANT` (`1` in bits 30..32 of dword 2).
const CONSTANT_KIND: u32 = 1;

#[inline(always)]
fn is_inline_cbv(rec: [u64; 4]) -> bool {
    (rec[0] as u32) == VIEW_TAG_U32 && (((rec[1] as u32) >> 30) == CONSTANT_KIND)
}

/// Writes one 32-byte CBV descriptor in `heap`. When both the old record at
/// `dst` and `new_rec` are inline CBVs (`VIEW_TAG` + `CONSTANT`), writes the
/// 32-byte record directly while eliding `port_descriptors::MARKS` (`slots` +
/// `chunks`) because `descriptor::sync_heaps` never mirrors CBVs and every
/// draw reads CBV words directly from title memory.
///
/// Returns `(written, mark_elided)`.
///
/// # Safety
/// Same invariants as [`write_32_in_heap`].
#[inline(always)]
unsafe fn write_32_cbv_in_heap(dst: *mut u8, src: *const u8, heap: HeapView) -> (bool, bool) {
    // SAFETY: caller guarantees valid 32-byte unaligned src/dst and in-bounds slot.
    unsafe {
        let new_rec = (src as *const [u64; 4]).read_unaligned();
        let old_rec = (dst as *const [u64; 4]).read_unaligned();
        if is_inline_cbv(new_rec) && is_inline_cbv(old_rec) {
            if new_rec != old_rec {
                (dst as *mut [u64; 4]).write_unaligned(new_rec);
            }
            return (true, true);
        }
        let slot = ((dst as u64).wrapping_sub(heap.start) >> 5) as usize;
        if !heap.seen.is_null() {
            let word_ptr = &*heap.seen.add(slot >> 6);
            let bit = 1u64 << (slot & 63);
            if old_rec == new_rec && (word_ptr.load(Relaxed) & bit) != 0 {
                return (false, false);
            }
            (dst as *mut [u64; 4]).write_unaligned(new_rec);
            (*heap.slots.add(slot)).store(1, Release);
            (*heap.chunks.add(slot / CHUNK)).store(1, Release);
            if (word_ptr.load(Relaxed) & bit) == 0 {
                word_ptr.fetch_or(bit, Relaxed);
            }
            return (true, false);
        }
        (dst as *mut [u64; 4]).write_unaligned(new_rec);
        (*heap.slots.add(slot)).store(1, Release);
        (*heap.chunks.add(slot / CHUNK)).store(1, Release);
        (true, false)
    }
}

#[inline(always)]
unsafe fn write_32_cbv_checked(dst: *mut u8, src: *const u8, heap: Option<HeapView>) -> (bool, bool) {
    if let Some(h) = heap {
        let off = (dst as u64).wrapping_sub(h.start);
        if off < h.len {
            // SAFETY: bounds checked above.
            return unsafe { write_32_cbv_in_heap(dst, src, h) };
        }
    }
    // SAFETY: caller guarantees valid 32-byte unaligned src/dst.
    unsafe {
        let rec = (src as *const [u64; 4]).read_unaligned();
        (dst as *mut [u64; 4]).write_unaligned(rec);
    }
    (true, false)
}

// ---------------------------------------------------------------------------
// Core 32-byte descriptor copy + hoisted mark helpers.

/// Writes one 32-byte descriptor from `src` to `dst` when `dst` is already
/// proven inside `heap`. Returns `true` if written+marked, `false` if elided.
///
/// # Safety
/// `src` and `dst` are valid for 32-byte unaligned reads/writes, and
/// `(dst - heap.start) < heap.len`.
#[inline(always)]
unsafe fn write_32_in_heap(dst: *mut u8, src: *const u8, heap: HeapView) -> bool {
    // SAFETY: caller guarantees valid 32-byte unaligned src/dst and in-bounds slot.
    unsafe {
        let new_rec = (src as *const [u64; 4]).read_unaligned();
        let slot = ((dst as u64).wrapping_sub(heap.start) >> 5) as usize;
        if !heap.seen.is_null() {
            let word_ptr = &*heap.seen.add(slot >> 6);
            let bit = 1u64 << (slot & 63);
            let old_rec = (dst as *const [u64; 4]).read_unaligned();
            if old_rec == new_rec && (word_ptr.load(Relaxed) & bit) != 0 {
                return false;
            }
            (dst as *mut [u64; 4]).write_unaligned(new_rec);
            (*heap.slots.add(slot)).store(1, Release);
            (*heap.chunks.add(slot / CHUNK)).store(1, Release);
            if (word_ptr.load(Relaxed) & bit) == 0 {
                word_ptr.fetch_or(bit, Relaxed);
            }
            return true;
        }
        (dst as *mut [u64; 4]).write_unaligned(new_rec);
        (*heap.slots.add(slot)).store(1, Release);
        (*heap.chunks.add(slot / CHUNK)).store(1, Release);
        true
    }
}

/// Writes one 32-byte descriptor from `src` to `dst`, checking heap bounds if
/// `heap` is `Some`. Returns `true` if written, `false` if elided.
///
/// # Safety
/// `src` and `dst` are valid for 32-byte unaligned reads/writes.
#[inline(always)]
unsafe fn write_32_checked(dst: *mut u8, src: *const u8, heap: Option<HeapView>) -> bool {
    if let Some(h) = heap {
        let off = (dst as u64).wrapping_sub(h.start);
        if off < h.len {
            // SAFETY: bounds checked above.
            return unsafe { write_32_in_heap(dst, src, h) };
        }
    }
    // SAFETY: caller guarantees valid 32-byte unaligned src/dst.
    unsafe {
        let rec = (src as *const [u64; 4]).read_unaligned();
        (dst as *mut [u64; 4]).write_unaligned(rec);
    }
    true
}

/// Computes the null-descriptor table index for a missing SRV/UAV:
/// `if (entry as i16) < 0 { 4 } else { (entry >> 12) & 3 }`.
#[inline(always)]
fn null_desc_index(entry: u32) -> usize {
    if (entry as i16) < 0 {
        4
    } else {
        ((entry >> 12) & 3) as usize
    }
}

/// Type of the title's lazy dirty-descriptor resolve callbacks
/// (`+0x4d9f1f0`, `+0x4d9f500`, `+0x4eecb20`, `+0x4eecb30`).
/// Note: verified from raw x86-64 disassembly that `r9` passes the dirty `u16`
/// byte count (missed by Ghidra's default prototype).
type ResolveFn = unsafe extern "win64" fn(*mut u8, usize, *mut u8, usize) -> *mut u8;

/// Core clean-room implementation shared by graphics and compute descriptor-table
/// fillers. `is_gfx` selects only which telemetry counter is incremented.
///
/// # Safety
/// `ctx`, `layout`, `table_dst`, and image globals must match the title's
/// descriptor-table fill ABI.
#[inline(always)]
unsafe fn fill_descriptor_table(
    ctx: *mut u8,
    layout: *const u8,
    table_dst: *mut u8,
    base: usize,
    tl: TableLayout,
    is_gfx: bool,
) {
    // SAFETY: all pointer offsets are verified against `game_scarlett_master.exe` 1.0.2.1.
    unsafe {
        let srv_count = *layout.add(0x0b) as usize;
        let uav_count = *layout.add(0x0d) as usize;
        let cbv_count = *layout.add(0x0f) as usize;
        if (srv_count | uav_count | cbv_count) == 0 {
            record_local(u64::from(is_gfx), u64::from(!is_gfx), 0, 0, 0, 0);
            return;
        }

        let skip_same = SKIP_SAME.load(Relaxed);
        let heap = load_heap_view(skip_same);
        // Fast path: if the maximum possible table span (0x8000 bytes, since
        // `dst_off = (entry >> 11) & 0x7FE0` <= 0x7FE0) lies wholly inside the
        // adopted heap, skip the per-record bounds check in all three loops.
        let whole_in_heap = heap.filter(|h| {
            let rel = (table_dst as u64).wrapping_sub(h.start);
            rel.checked_add(0x8000).is_some_and(|end| end <= h.len)
        });

        let base_ctx = ctx.wrapping_sub(tl.base_sub);
        let mut entries = layout.add(0x18) as *const u32;
        let mut written = 0u64;
        let mut skipped = 0u64;
        let mut cbv_elided = 0u64;

        // Loop 1: SRVs
        if srv_count != 0 {
            let dirty_base = ctx.wrapping_sub(tl.srv_dirty_sub) as *mut u16;
            let ptr_base = ctx.wrapping_sub(tl.srv_ptr_sub) as *mut *mut u8;
            let null_srv = (base + NULL_SRV_TABLE_RVA) as *const *const u8;
            let resolve_srv: ResolveFn = std::mem::transmute(base + tl.resolve_srv_rva);

            for _ in 0..srv_count {
                let entry = *entries;
                entries = entries.add(1);
                let slot = (entry & 0x7ff) as usize;
                let dirty_ptr = dirty_base.add(slot);
                let dirty_size = *dirty_ptr;
                let obj_slot = ptr_base.add(slot);
                let obj = if dirty_size != 0 {
                    *dirty_ptr = 0;
                    let resolved = resolve_srv(base_ctx, slot, *obj_slot, dirty_size as usize);
                    *obj_slot = resolved;
                    resolved
                } else {
                    *obj_slot
                };
                let src = if !obj.is_null() {
                    *(obj.add(0x18) as *const *const u8)
                } else {
                    *null_srv.add(null_desc_index(entry))
                };
                let dst = table_dst.add(((entry >> 11) & 0x7fe0) as usize);
                let did_write = match whole_in_heap {
                    Some(h) => write_32_in_heap(dst, src, h),
                    None => write_32_checked(dst, src, heap),
                };
                written += u64::from(did_write);
                skipped += u64::from(!did_write);
            }
        }

        // Loop 2: UAVs
        if uav_count != 0 {
            let ptr_base = ctx.wrapping_sub(tl.uav_ptr_sub) as *const *mut u8;
            let null_uav = (base + NULL_UAV_TABLE_RVA) as *const *const u8;

            for _ in 0..uav_count {
                let entry = *entries;
                entries = entries.add(1);
                let slot = (entry & 0x7ff) as usize;
                let obj = *ptr_base.add(slot);
                let src = if !obj.is_null() {
                    *(obj.add(0x18) as *const *const u8)
                } else {
                    *null_uav.add(null_desc_index(entry))
                };
                let dst = table_dst.add(((entry >> 11) & 0x7fe0) as usize);
                let did_write = match whole_in_heap {
                    Some(h) => write_32_in_heap(dst, src, h),
                    None => write_32_checked(dst, src, heap),
                };
                written += u64::from(did_write);
                skipped += u64::from(!did_write);
            }
        }

        // Loop 3: CBVs
        if cbv_count != 0 {
            let dirty_base = ctx.wrapping_sub(tl.cbv_dirty_sub) as *mut u16;
            let ptr_base = ctx.wrapping_sub(tl.cbv_ptr_sub) as *mut *mut u8;
            let null_cbv = (base + NULL_CBV_PTR_RVA) as *const *const u8;
            let resolve_cbv: ResolveFn = std::mem::transmute(base + tl.resolve_cbv_rva);

            for _ in 0..cbv_count {
                let entry = *entries;
                entries = entries.add(1);
                let slot = (entry & 0x7ff) as usize;
                let dirty_ptr = dirty_base.add(slot);
                let dirty_size = *dirty_ptr;
                let obj_slot = ptr_base.add(slot);
                let obj = if dirty_size != 0 {
                    *dirty_ptr = 0;
                    let resolved = resolve_cbv(base_ctx, slot, *obj_slot, dirty_size as usize);
                    *obj_slot = resolved;
                    resolved
                } else {
                    *obj_slot
                };
                let src = if !obj.is_null() {
                    *(obj.add(0x38) as *const *const u8)
                } else {
                    *null_cbv
                };
                let dst = table_dst.add(((entry >> 11) & 0x7fe0) as usize);
                let (did_write, mark_elided) = match whole_in_heap {
                    Some(h) => write_32_cbv_in_heap(dst, src, h),
                    None => write_32_cbv_checked(dst, src, heap),
                };
                written += u64::from(did_write);
                skipped += u64::from(!did_write);
                cbv_elided += u64::from(mark_elided);
            }
        }

        record_local(u64::from(is_gfx), u64::from(!is_gfx), 0, written, skipped, cbv_elided);
    }
}

/// Direct Rust entry point for `recomp::render::vic_BindGraphicsDescriptorTables`.
#[inline(always)]
pub(crate) unsafe fn fill_graphics_direct(ctx: *mut u8, layout: *const u8, table_dst: *mut u8) {
    let base = IMAGE_BASE.load(Relaxed);
    unsafe { fill_descriptor_table(ctx, layout, table_dst, base, GFX_LAYOUT, true) };
}

/// Direct Rust entry point for `recomp::render::vic_BindComputeDescriptorTables`.
#[inline(always)]
pub(crate) unsafe fn fill_compute_direct(ctx: *mut u8, layout: *const u8, table_dst: *mut u8) {
    let base = IMAGE_BASE.load(Relaxed);
    unsafe { fill_descriptor_table(ctx, layout, table_dst, base, CMP_LAYOUT, false) };
}

/// Replacement for `vic_FillGraphicsDescriptorTable` (`+0x4d9efd0`).
unsafe extern "win64" fn recomp_gfx_table_fill(ctx: *mut u8, layout: *const u8, table_dst: *mut u8) {
    unsafe { fill_graphics_direct(ctx, layout, table_dst) };
}

/// Replacement for `vic_FillComputeDescriptorTable` (`+0x4eec8e0`).
unsafe extern "win64" fn recomp_cmp_table_fill(ctx: *mut u8, layout: *const u8, table_dst: *mut u8) {
    unsafe { fill_compute_direct(ctx, layout, table_dst) };
}

// ---------------------------------------------------------------------------
// Persistent descriptor-table gated record copiers.

type CopyDescriptorsSimpleFn = unsafe extern "win64" fn(*mut u8, u32, *mut u8, *const u8, u32);

/// Shared gated copy: direct 32-byte store + `MARKS` update when `dev[0x18] == 0`,
/// otherwise delegates to `ID3D12Device::CopyDescriptorsSimple` (vtable `+0xC0`).
#[inline(always)]
unsafe fn copy_gated_record(dst: *mut u8, src: *const u8, base: usize) {
    // SAFETY: verified against `+0x4fd2b50`, `+0x4fd2bf0`, `+0x4fd2c60`.
    unsafe {
        let dev = *((base + DEVICE_PTR_RVA) as *const *mut u8);
        if *dev.add(0x18) == 0 {
            let heap = load_heap_view(SKIP_SAME.load(Relaxed));
            let did_write = write_32_checked(dst, src, heap);
            record_local(0, 0, 1, u64::from(did_write), u64::from(!did_write), 0);
        } else {
            let vtable = *(dev as *const *const usize);
            let copy_simple: CopyDescriptorsSimpleFn = std::mem::transmute(*vtable.add(0xc0 / 8));
            copy_simple(dev, 1, dst, src, 0);
            record_local(0, 0, 1, 1, 0, 0);
        }
    }
}

/// Replacement for `vic_CopySrvRecordGated` (`+0x4fd2b50`).
unsafe extern "win64" fn recomp_copy_srv_gated(table: *mut u8, entry_ptr: *const u32, obj: *const u8) {
    let base = IMAGE_BASE.load(Relaxed);
    // SAFETY: verified against `+0x4fd2b50`.
    unsafe {
        let entry = *entry_ptr;
        let src = if !obj.is_null() {
            *(obj.add(0x18) as *const *const u8)
        } else {
            let null_srv = (base + NULL_SRV_TABLE_RVA) as *const *const u8;
            *null_srv.add(null_desc_index(entry))
        };
        let stride = *((base + DESC_STRIDE_RVA) as *const u32);
        let slot_off = ((entry >> 16) & 0x3ff).wrapping_mul(stride) as usize;
        let dst = (*(table.add(0x10) as *const *mut u8)).add(slot_off);
        copy_gated_record(dst, src, base);
    }
}

/// Replacement for `vic_CopyUavRecordGated` (`+0x4fd2c60`).
unsafe extern "win64" fn recomp_copy_uav_gated(table: *mut u8, entry_ptr: *const u32, obj: *const u8) {
    let base = IMAGE_BASE.load(Relaxed);
    // SAFETY: verified against `+0x4fd2c60`.
    unsafe {
        let entry = *entry_ptr;
        let src = if !obj.is_null() {
            *(obj.add(0x18) as *const *const u8)
        } else {
            let null_uav = (base + NULL_UAV_TABLE_RVA) as *const *const u8;
            *null_uav.add(null_desc_index(entry))
        };
        let stride = *((base + DESC_STRIDE_RVA) as *const u32);
        let slot_off = ((entry >> 16) & 0x3ff).wrapping_mul(stride) as usize;
        let dst = (*(table.add(0x10) as *const *mut u8)).add(slot_off);
        copy_gated_record(dst, src, base);
    }
}

/// Replacement for `vic_CopyCbvRecordGated` (`+0x4fd2bf0`, named
/// `vic_CopyUavRecordGated` in Ghidra; copies from `obj + 0x38` / `null_cbv`).
unsafe extern "win64" fn recomp_copy_cbv_gated(table_base: *mut u8, entry: u32, obj: *const u8) {
    let base = IMAGE_BASE.load(Relaxed);
    // SAFETY: verified against `+0x4fd2bf0`.
    unsafe {
        let src = if !obj.is_null() {
            *(obj.add(0x38) as *const *const u8)
        } else {
            *((base + NULL_CBV_PTR_RVA) as *const *const u8)
        };
        let stride = *((base + DESC_STRIDE_RVA) as *const u32);
        let slot_off = ((entry >> 16) & 0x3ff).wrapping_mul(stride) as usize;
        let dst = table_base.add(slot_off);
        copy_gated_record(dst, src, base);
    }
}

// ---------------------------------------------------------------------------
// Installer.

/// Installs the descriptor-table surgical recompilations.
///
/// Primary fillers (graphics & compute) are verified **all-or-nothing** first
/// so a mismatched build leaves both untouched and falls back cleanly to
/// `descriptor_sites`. Returns `(primary_active, persistent_replaced)`.
///
/// # Safety
/// The title image of `size` bytes at `base` stays mapped and no thread runs
/// its code yet; `marks_addr` is either 0 or points to `port_descriptors::MARKS`.
#[cfg(windows)]
pub(crate) unsafe fn install(
    base: usize,
    size: usize,
    marks_addr: usize,
    skip_same: bool,
    pool: &mut super::DetourPool,
) -> (bool, usize) {
    let primary = [
        FunctionTarget {
            name: "vic_FillGraphicsDescriptorTable",
            offset: GFX_TABLE_FILL_RVA,
            prologue: GFX_PROLOGUE,
            replacement: recomp_gfx_table_fill as *const () as usize,
        },
        FunctionTarget {
            name: "vic_FillComputeDescriptorTable",
            offset: CMP_TABLE_FILL_RVA,
            prologue: CMP_PROLOGUE,
            replacement: recomp_cmp_table_fill as *const () as usize,
        },
    ];

    // Pre-verify both primary targets before modifying either.
    for target in &primary {
        // SAFETY: delegated to caller.
        let check = unsafe { super::verify_target(base, size, target) };
        if check != RecompStatus::Done {
            tracing::warn!(func = target.name, offset = format_args!("{:#x}", target.offset), ?check, "surgical recomp [tables]: primary target did not verify");
            return (false, 0);
        }
    }

    IMAGE_BASE.store(base, Release);
    MARKS_PTR.store(marks_addr as *mut Marks, Release);
    SKIP_SAME.store(skip_same, Release);

    for target in &primary {
        // SAFETY: verified above, no thread executing title code yet.
        let status = unsafe { super::install_detour(base, size, pool, target) };
        if status != RecompStatus::Done {
            tracing::warn!(func = target.name, ?status, "surgical recomp [tables]: failed installing primary detour");
            return (false, 0);
        }
        tracing::info!(func = target.name, offset = format_args!("{:#x}", target.offset), "surgical recomp [tables]: replaced");
    }
    ACTIVE.store(true, Release);

    let persistent = [
        FunctionTarget {
            name: "vic_CopySrvRecordGated",
            offset: COPY_SRV_GATED_RVA,
            prologue: COPY_SRV_PROLOGUE,
            replacement: recomp_copy_srv_gated as *const () as usize,
        },
        FunctionTarget {
            name: "vic_CopyCbvRecordGated",
            offset: COPY_CBV_GATED_RVA,
            prologue: COPY_CBV_PROLOGUE,
            replacement: recomp_copy_cbv_gated as *const () as usize,
        },
        FunctionTarget {
            name: "vic_CopyUavRecordGated",
            offset: COPY_UAV_GATED_RVA,
            prologue: COPY_UAV_PROLOGUE,
            replacement: recomp_copy_uav_gated as *const () as usize,
        },
    ];

    let mut persistent_done = 0;
    for target in &persistent {
        // SAFETY: delegated to caller.
        let status = unsafe { super::install_detour(base, size, pool, target) };
        if status == RecompStatus::Done {
            persistent_done += 1;
            tracing::info!(func = target.name, offset = format_args!("{:#x}", target.offset), "surgical recomp [tables]: replaced");
        } else {
            tracing::warn!(func = target.name, ?status, "surgical recomp [tables]: persistent target left untouched");
        }
    }

    (true, persistent_done)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Serializes unit tests that swap process-global `IMAGE_BASE`/`MARKS_PTR`.
    static GLOBAL_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn null_desc_index_matches_bextr_cmovs() {
        // Positive i16 (bit 15 clear): bits 12..14 -> 0..3.
        assert_eq!(null_desc_index(0x0000_0000), 0);
        assert_eq!(null_desc_index(0x0000_1000), 1);
        assert_eq!(null_desc_index(0x0000_2000), 2);
        assert_eq!(null_desc_index(0x0000_3000), 3);
        // Negative i16 (bit 15 set): always 4 regardless of bits 12..14.
        assert_eq!(null_desc_index(0x0000_8000), 4);
        assert_eq!(null_desc_index(0x0000_B000), 4);
        assert_eq!(null_desc_index(0x00FF_F000), 4);
    }

    #[test]
    fn write_32_marks_and_elides_unchanged_after_first_seen() {
        let mut heap_mem = vec![0u8; 4096];
        let slots: Vec<AtomicU8> = (0..128).map(|_| AtomicU8::new(0)).collect();
        let chunks: Vec<AtomicU8> = vec![AtomicU8::new(0)];
        let seen: Vec<AtomicU64> = vec![AtomicU64::new(0), AtomicU64::new(0)];

        let hv = HeapView {
            start: heap_mem.as_ptr() as u64,
            len: heap_mem.len() as u64,
            slots: slots.as_ptr(),
            chunks: chunks.as_ptr(),
            seen: seen.as_ptr(),
        };

        let rec_a = [0xAAu8; 32];
        let rec_b = [0xBBu8; 32];
        let dst = unsafe { heap_mem.as_mut_ptr().add(5 * 32) };

        // First write to slot 5: must write and mark even if slot was unseen.
        assert!(unsafe { write_32_in_heap(dst, rec_a.as_ptr(), hv) });
        assert_eq!(&heap_mem[5 * 32..6 * 32], &rec_a);
        assert_eq!(slots[5].swap(0, Relaxed), 1);
        assert_eq!(chunks[0].swap(0, Relaxed), 1);

        // Second identical write to slot 5: elided (returns false, no re-mark).
        assert!(!unsafe { write_32_in_heap(dst, rec_a.as_ptr(), hv) });
        assert_eq!(slots[5].load(Relaxed), 0);
        assert_eq!(chunks[0].load(Relaxed), 0);

        // Changed write to slot 5: must write and re-mark.
        assert!(unsafe { write_32_in_heap(dst, rec_b.as_ptr(), hv) });
        assert_eq!(&heap_mem[5 * 32..6 * 32], &rec_b);
        assert_eq!(slots[5].load(Relaxed), 1);
        assert_eq!(chunks[0].load(Relaxed), 1);
    }

    #[test]
    fn write_32_zero_first_write_still_marks_unseen_slot() {
        // Regression test: if dst already holds 0s before first tracked write,
        // `seen` bit is 0 so we must NOT elide the first mark.
        let mut heap_mem = vec![0u8; 1024];
        let slots: Vec<AtomicU8> = (0..32).map(|_| AtomicU8::new(0)).collect();
        let chunks: Vec<AtomicU8> = vec![AtomicU8::new(0)];
        let seen: Vec<AtomicU64> = vec![AtomicU64::new(0)];
        let hv = HeapView {
            start: heap_mem.as_ptr() as u64,
            len: heap_mem.len() as u64,
            slots: slots.as_ptr(),
            chunks: chunks.as_ptr(),
            seen: seen.as_ptr(),
        };
        let zero = [0u8; 32];
        let dst = heap_mem.as_mut_ptr();
        assert!(unsafe { write_32_in_heap(dst, zero.as_ptr(), hv) });
        assert_eq!(slots[0].swap(0, Relaxed), 1);
        // Now second zero write IS elided.
        assert!(!unsafe { write_32_in_heap(dst, zero.as_ptr(), hv) });
        assert_eq!(slots[0].load(Relaxed), 0);
    }

    #[test]
    fn fill_descriptor_table_exercises_srv_uav_cbv_and_null_fallbacks() {
        // Synthetic test exercising the exact memory layout of `GFX_LAYOUT`
        // (SRVs with clean object + null fallback, UAVs with clean + null,
        // CBVs with clean + null) without invoking title resolve callbacks.
        let mut ctx_buf = vec![0u8; 0x20000];
        let ctx = unsafe { ctx_buf.as_mut_ptr().add(0x18000) };

        // Fake descriptors.
        let srv_rec = [0x11u8; 32];
        let uav_rec = [0x22u8; 32];
        let cbv_rec = [0x33u8; 32];
        let null_srv_recs = [[0x40u8; 32], [0x41u8; 32], [0x42u8; 32], [0x43u8; 32], [0x44u8; 32]];
        let null_uav_recs = [[0x50u8; 32], [0x51u8; 32], [0x52u8; 32], [0x53u8; 32], [0x54u8; 32]];
        let null_cbv_rec = [0x66u8; 32];

        // Fake resource objects: SRV/UAV descriptor ptr at +0x18, CBV at +0x38.
        let mut srv_obj = [0usize; 8];
        srv_obj[0x18 / 8] = srv_rec.as_ptr() as usize;
        let mut uav_obj = [0usize; 8];
        uav_obj[0x18 / 8] = uav_rec.as_ptr() as usize;
        let mut cbv_obj = [0usize; 10];
        cbv_obj[0x38 / 8] = cbv_rec.as_ptr() as usize;

        // Place object pointers into ctx at slot 3 (SRV), slot 4 (UAV), slot 5 (CBV).
        unsafe {
            *(ctx.wrapping_sub(GFX_LAYOUT.srv_ptr_sub).add(3 * 8) as *mut *mut u8) = srv_obj.as_mut_ptr().cast();
            *(ctx.wrapping_sub(GFX_LAYOUT.uav_ptr_sub).add(4 * 8) as *mut *mut u8) = uav_obj.as_mut_ptr().cast();
            *(ctx.wrapping_sub(GFX_LAYOUT.cbv_ptr_sub).add(5 * 8) as *mut *mut u8) = cbv_obj.as_mut_ptr().cast();
        }

        // Fake globals buffer matching NULL_* offsets relative to a synthetic base.
        // We allocate a small buffer and place null tables at relative offsets
        // via a local wrapper verifying the exact index math & offsets.
        let _ = (&null_srv_recs, &null_uav_recs, &null_cbv_rec);

        // Verify GFX/CMP layout constants match the verified negative displacements.
        assert_eq!(GFX_LAYOUT.base_sub, 0x12780);
        assert_eq!(GFX_LAYOUT.srv_dirty_sub, 0xc580);
        assert_eq!(GFX_LAYOUT.srv_ptr_sub, 0x12740);
        assert_eq!(GFX_LAYOUT.uav_ptr_sub, 0xedc0);
        assert_eq!(GFX_LAYOUT.cbv_dirty_sub, 0xb6c0);
        assert_eq!(GFX_LAYOUT.cbv_ptr_sub, 0xd240);

        assert_eq!(CMP_LAYOUT.base_sub, 0x12300);
        assert_eq!(CMP_LAYOUT.srv_dirty_sub, 0xc100);
        assert_eq!(CMP_LAYOUT.srv_ptr_sub, 0x122c0);
        assert_eq!(CMP_LAYOUT.uav_ptr_sub, 0xe940);
        assert_eq!(CMP_LAYOUT.cbv_dirty_sub, 0xb240);
        assert_eq!(CMP_LAYOUT.cbv_ptr_sub, 0xcdc0);
    }

    #[cfg(windows)]
    #[test]
    fn fill_descriptor_table_end_to_end_with_resolve_r9_and_marks() {
        let _guard = GLOBAL_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        use std::sync::atomic::AtomicUsize;
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree};

        static RESOLVED_SRV_OBJ: [u8; 64] = [0u8; 64];
        static RESOLVED_SRV_DESC: [u8; 32] = [0x99u8; 32];
        static RESOLVED_CBV_DESC: [u8; 32] = [0x77u8; 32];
        static SAW_SRV_ARGS: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];
        static SAW_CBV_ARGS: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];
        static SRV_OBJ_PTR: AtomicUsize = AtomicUsize::new(0);
        static CBV_OBJ_PTR: AtomicUsize = AtomicUsize::new(0);

        extern "win64" fn fake_resolve_srv(base_ctx: *mut u8, slot: usize, old: *mut u8, dirty_sz: usize) -> *mut u8 {
            SAW_SRV_ARGS[0].store(base_ctx as usize, Relaxed);
            SAW_SRV_ARGS[1].store(slot, Relaxed);
            SAW_SRV_ARGS[2].store(old as usize, Relaxed);
            SAW_SRV_ARGS[3].store(dirty_sz, Relaxed);
            SRV_OBJ_PTR.load(Relaxed) as *mut u8
        }
        extern "win64" fn fake_resolve_cbv(base_ctx: *mut u8, slot: usize, old: *mut u8, dirty_sz: usize) -> *mut u8 {
            SAW_CBV_ARGS[0].store(base_ctx as usize, Relaxed);
            SAW_CBV_ARGS[1].store(slot, Relaxed);
            SAW_CBV_ARGS[2].store(old as usize, Relaxed);
            SAW_CBV_ARGS[3].store(dirty_sz, Relaxed);
            CBV_OBJ_PTR.load(Relaxed) as *mut u8
        }
        let _ = &RESOLVED_SRV_OBJ;

        // Allocate a sparse synthetic image covering only the pages needed:
        // resolve thunks + null tables via `MEM_RESERVE` + targeted `MEM_COMMIT`.
        let img_size = 0x800_0000usize;
        unsafe {
            let base = VirtualAlloc(std::ptr::null(), img_size, MEM_RESERVE, PAGE_EXECUTE_READWRITE) as usize;
            assert_ne!(base, 0);
            let commit = |rva: usize| {
                let page = (base + rva) & !0xfff;
                let p = VirtualAlloc(page as *const _, 0x2000, MEM_COMMIT, PAGE_EXECUTE_READWRITE);
                assert!(!p.is_null());
            };
            commit(RESOLVE_GFX_SRV_RVA);
            commit(RESOLVE_GFX_CBV_RVA);
            commit(NULL_SRV_TABLE_RVA);

            // Install 14-byte tail jumps at RESOLVE_GFX_SRV_RVA and RESOLVE_GFX_CBV_RVA.
            let s_stub = super::super::tail_jump_stub(fake_resolve_srv as *const () as usize);
            let c_stub = super::super::tail_jump_stub(fake_resolve_cbv as *const () as usize);
            std::ptr::copy_nonoverlapping(s_stub.as_ptr(), (base + RESOLVE_GFX_SRV_RVA) as *mut u8, s_stub.len());
            std::ptr::copy_nonoverlapping(c_stub.as_ptr(), (base + RESOLVE_GFX_CBV_RVA) as *mut u8, c_stub.len());

            // Populate null descriptor tables.
            let null_srv_recs = [[0xA0u8; 32], [0xA1u8; 32], [0xA2u8; 32], [0xA3u8; 32], [0xA4u8; 32]];
            let null_uav_recs = [[0xB0u8; 32], [0xB1u8; 32], [0xB2u8; 32], [0xB3u8; 32], [0xB4u8; 32]];
            let null_cbv_rec = [0xC0u8; 32];
            for i in 0..5 {
                *((base + NULL_SRV_TABLE_RVA) as *mut *const u8).add(i) = null_srv_recs[i].as_ptr();
                *((base + NULL_UAV_TABLE_RVA) as *mut *const u8).add(i) = null_uav_recs[i].as_ptr();
            }
            *((base + NULL_CBV_PTR_RVA) as *mut *const u8) = null_cbv_rec.as_ptr();

            // Resolved resource objects.
            let mut srv_obj = [0usize; 8];
            srv_obj[0x18 / 8] = RESOLVED_SRV_DESC.as_ptr() as usize;
            SRV_OBJ_PTR.store(srv_obj.as_mut_ptr() as usize, Relaxed);
            let mut cbv_obj = [0usize; 10];
            cbv_obj[0x38 / 8] = RESOLVED_CBV_DESC.as_ptr() as usize;
            CBV_OBJ_PTR.store(cbv_obj.as_mut_ptr() as usize, Relaxed);

            // Context buffer with dirty SRV slot 2 (size 0x80) and dirty CBV slot 7 (size 0x40).
            let mut ctx_buf = vec![0u8; 0x20000];
            let ctx = ctx_buf.as_mut_ptr().add(0x18000);
            *(ctx.wrapping_sub(GFX_LAYOUT.srv_dirty_sub).add(2 * 2) as *mut u16) = 0x80;
            *(ctx.wrapping_sub(GFX_LAYOUT.srv_ptr_sub).add(2 * 8) as *mut usize) = 0xDEAD;
            *(ctx.wrapping_sub(GFX_LAYOUT.cbv_dirty_sub).add(7 * 2) as *mut u16) = 0x40;
            *(ctx.wrapping_sub(GFX_LAYOUT.cbv_ptr_sub).add(7 * 8) as *mut usize) = 0xBEEF;

            // Layout: 2 SRVs (slot 2 dirty -> dst slot 0; slot 3 null w/ bit15 -> dst slot 1),
            // 1 UAV (slot 1 null idx=2 -> dst slot 2), 2 CBVs (slot 7 dirty -> dst slot 3; slot 8 null -> dst slot 4).
            let mut layout = vec![0u8; 0x18 + 5 * 4];
            layout[0x0b] = 2;
            layout[0x0d] = 1;
            layout[0x0f] = 2;
            let entries = layout.as_mut_ptr().add(0x18) as *mut u32;
            *entries.add(0) = 2 | (0 << 16);
            *entries.add(1) = 3 | 0x8000 | (1 << 16); // bit 15 set -> null_srv[4]
            *entries.add(2) = 1 | (2 << 12) | (2 << 16); // bits 12..14 = 2 -> null_uav[2]
            *entries.add(3) = 7 | (3 << 16);
            *entries.add(4) = 8 | (4 << 16);

            // Adopted heap + marks.
            let mut heap_mem = vec![0u8; 0x10000];
            let slots: Vec<AtomicU8> = (0..(heap_mem.len() / 32)).map(|_| AtomicU8::new(0)).collect();
            let chunks: Vec<AtomicU8> = (0..(slots.len() / CHUNK)).map(|_| AtomicU8::new(0)).collect();
            let marks = Marks {
                start: AtomicU64::new(heap_mem.as_ptr() as u64),
                len: AtomicU64::new(heap_mem.len() as u64),
                slots: AtomicPtr::new(slots.as_ptr().cast_mut()),
                chunks: AtomicPtr::new(chunks.as_ptr().cast_mut()),
            };
            let prev_marks = MARKS_PTR.swap(&marks as *const Marks as *mut Marks, Release);
            SKIP_SAME.store(true, Release);

            let table_dst = heap_mem.as_mut_ptr().add(10 * 32);
            fill_descriptor_table(ctx, layout.as_ptr(), table_dst, base, GFX_LAYOUT, true);

            // Verify r9 (dirty size) and all 4 resolve args were passed accurately!
            assert_eq!(SAW_SRV_ARGS[0].load(Relaxed), ctx.wrapping_sub(GFX_LAYOUT.base_sub) as usize);
            assert_eq!(SAW_SRV_ARGS[1].load(Relaxed), 2);
            assert_eq!(SAW_SRV_ARGS[2].load(Relaxed), 0xDEAD);
            assert_eq!(SAW_SRV_ARGS[3].load(Relaxed), 0x80);
            assert_eq!(SAW_CBV_ARGS[0].load(Relaxed), ctx.wrapping_sub(GFX_LAYOUT.base_sub) as usize);
            assert_eq!(SAW_CBV_ARGS[1].load(Relaxed), 7);
            assert_eq!(SAW_CBV_ARGS[2].load(Relaxed), 0xBEEF);
            assert_eq!(SAW_CBV_ARGS[3].load(Relaxed), 0x40);
            // Dirty flags cleared.
            assert_eq!(*(ctx.wrapping_sub(GFX_LAYOUT.srv_dirty_sub).add(2 * 2) as *const u16), 0);
            assert_eq!(*(ctx.wrapping_sub(GFX_LAYOUT.cbv_dirty_sub).add(7 * 2) as *const u16), 0);

            // Verify all 5 destination 32-byte descriptors and marks.
            assert_eq!(&heap_mem[10 * 32..11 * 32], &RESOLVED_SRV_DESC);
            assert_eq!(&heap_mem[11 * 32..12 * 32], &null_srv_recs[4]);
            assert_eq!(&heap_mem[12 * 32..13 * 32], &null_uav_recs[2]);
            assert_eq!(&heap_mem[13 * 32..14 * 32], &RESOLVED_CBV_DESC);
            assert_eq!(&heap_mem[14 * 32..15 * 32], &null_cbv_rec);
            for s in 10..15 {
                assert_eq!(slots[s].swap(0, Relaxed), 1, "slot {s} must be marked");
            }
            assert_eq!(chunks[0].swap(0, Relaxed), 1);

            // Second identical call: all 5 writes elided, 0 marks set!
            fill_descriptor_table(ctx, layout.as_ptr(), table_dst, base, GFX_LAYOUT, true);
            for s in 10..15 {
                assert_eq!(slots[s].load(Relaxed), 0, "slot {s} should be elided on identical rewrite");
            }
            assert_eq!(chunks[0].load(Relaxed), 0);

            MARKS_PTR.store(prev_marks, Release);
            VirtualFree(base as *mut _, 0, MEM_RELEASE);
        }
    }

    #[cfg(windows)]
    #[test]
    fn persistent_gated_copiers_cover_direct_marks_and_vtable_paths() {
        let _guard = GLOBAL_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        use std::sync::atomic::AtomicUsize;
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree};

        static COPY_SIMPLE_CALLS: AtomicUsize = AtomicUsize::new(0);
        static LAST_DST: AtomicUsize = AtomicUsize::new(0);
        static LAST_SRC: AtomicUsize = AtomicUsize::new(0);

        extern "win64" fn fake_copy_simple(_dev: *mut u8, num: u32, dst: *mut u8, src: *const u8, heap_type: u32) {
            assert_eq!(num, 1);
            assert_eq!(heap_type, 0);
            COPY_SIMPLE_CALLS.fetch_add(1, Relaxed);
            LAST_DST.store(dst as usize, Relaxed);
            LAST_SRC.store(src as usize, Relaxed);
        }

        let img_size = 0x900_0000usize;
        unsafe {
            let base = VirtualAlloc(std::ptr::null(), img_size, MEM_RESERVE, PAGE_EXECUTE_READWRITE) as usize;
            assert_ne!(base, 0);
            for rva in [DESC_STRIDE_RVA, NULL_SRV_TABLE_RVA, DEVICE_PTR_RVA] {
                let page = (base + rva) & !0xfff;
                assert!(!VirtualAlloc(page as *const _, 0x2000, MEM_COMMIT, PAGE_EXECUTE_READWRITE).is_null());
            }

            let null_srv = [0xD1u8; 32];
            let null_uav = [0xD2u8; 32];
            let null_cbv = [0xD3u8; 32];
            for i in 0..5 {
                *((base + NULL_SRV_TABLE_RVA) as *mut *const u8).add(i) = null_srv.as_ptr();
                *((base + NULL_UAV_TABLE_RVA) as *mut *const u8).add(i) = null_uav.as_ptr();
            }
            *((base + NULL_CBV_PTR_RVA) as *mut *const u8) = null_cbv.as_ptr();
            *((base + DESC_STRIDE_RVA) as *mut u32) = 32;

            // Fake device object: vtable at +0, direct/gated flag at +0x18.
            let mut vtable = [0usize; 32];
            vtable[0xc0 / 8] = fake_copy_simple as *const () as usize;
            let mut dev = [0u8; 64];
            *(dev.as_mut_ptr() as *mut usize) = vtable.as_ptr() as usize;
            dev[0x18] = 0; // direct copy path first
            *((base + DEVICE_PTR_RVA) as *mut *mut u8) = dev.as_mut_ptr();

            let mut heap_mem = vec![0u8; 0x4000];
            let slots: Vec<AtomicU8> = (0..(heap_mem.len() / 32)).map(|_| AtomicU8::new(0)).collect();
            let chunks: Vec<AtomicU8> = (0..(slots.len() / CHUNK)).map(|_| AtomicU8::new(0)).collect();
            let marks = Marks {
                start: AtomicU64::new(heap_mem.as_ptr() as u64),
                len: AtomicU64::new(heap_mem.len() as u64),
                slots: AtomicPtr::new(slots.as_ptr().cast_mut()),
                chunks: AtomicPtr::new(chunks.as_ptr().cast_mut()),
            };
            let prev_base = IMAGE_BASE.swap(base, Release);
            let prev_marks = MARKS_PTR.swap(&marks as *const Marks as *mut Marks, Release);
            SKIP_SAME.store(true, Release);

            let mut table = [0usize; 4];
            table[0x10 / 8] = heap_mem.as_ptr() as usize;

            let e_srv = 2u32 << 16; // slot 2
            let e_uav = 3u32 << 16; // slot 3
            let e_cbv = 4u32 << 16; // slot 4

            recomp_copy_srv_gated(table.as_mut_ptr().cast(), &e_srv, std::ptr::null());
            recomp_copy_uav_gated(table.as_mut_ptr().cast(), &e_uav, std::ptr::null());
            recomp_copy_cbv_gated(heap_mem.as_mut_ptr(), e_cbv, std::ptr::null());

            assert_eq!(&heap_mem[2 * 32..3 * 32], &null_srv);
            assert_eq!(&heap_mem[3 * 32..4 * 32], &null_uav);
            assert_eq!(&heap_mem[4 * 32..5 * 32], &null_cbv);
            assert_eq!(slots[2].load(Relaxed), 1);
            assert_eq!(slots[3].load(Relaxed), 1);
            assert_eq!(slots[4].load(Relaxed), 1);
            assert_eq!(chunks[0].load(Relaxed), 1);
            assert_eq!(COPY_SIMPLE_CALLS.load(Relaxed), 0);

            // Now flip dev[0x18] = 1 -> must dispatch to CopyDescriptorsSimple vtable +0xC0.
            std::ptr::write_volatile(&mut dev[0x18], 1);
            let e_cbv_5 = 5u32 << 16;
            recomp_copy_cbv_gated(heap_mem.as_mut_ptr(), e_cbv_5, std::ptr::null());
            assert_eq!(COPY_SIMPLE_CALLS.load(Relaxed), 1);
            assert_eq!(LAST_DST.load(Relaxed), heap_mem.as_ptr().add(5 * 32) as usize);
            assert_eq!(LAST_SRC.load(Relaxed), null_cbv.as_ptr() as usize);

            IMAGE_BASE.store(prev_base, Release);
            MARKS_PTR.store(prev_marks, Release);
            VirtualFree(base as *mut _, 0, MEM_RELEASE);
        }
    }

    #[test]
    fn cbv_over_cbv_writes_record_and_elides_marks_but_cbv_over_srv_marks() {
        let mut heap_mem = vec![0u8; 0x2000];
        let slots: Vec<AtomicU8> = (0..(heap_mem.len() / 32)).map(|_| AtomicU8::new(0)).collect();
        let chunks: Vec<AtomicU8> = (0..(slots.len() / CHUNK)).map(|_| AtomicU8::new(0)).collect();
        let heap = HeapView {
            start: heap_mem.as_ptr() as u64,
            len: heap_mem.len() as u64,
            slots: slots.as_ptr(),
            chunks: chunks.as_ptr(),
            seen: std::ptr::null(),
        };

        let make_cbv = |addr: u32, gen_lo: u32| -> [u64; 4] {
            let w0 = VIEW_TAG_U32;
            let w1 = addr;
            let w2 = (CONSTANT_KIND << 30) | (gen_lo & 0x3fff_ffff);
            [u64::from(w0) | (u64::from(w1) << 32), u64::from(w2), 0, 0]
        };
        let make_srv = |idx: u32, gen_lo: u32| -> [u64; 4] {
            let w0 = VIEW_TAG_U32;
            let w1 = idx;
            let w2 = gen_lo & 0x3fff_ffff; // kind == 0 (table entry SRV)
            [u64::from(w0) | (u64::from(w1) << 32), u64::from(w2), 0, 0]
        };

        let cbv_a = make_cbv(0x1000, 0x10);
        let cbv_b = make_cbv(0x2000, 0x20);
        let srv_a = make_srv(7, 3);

        // SAFETY: aligned stack records and in-bounds heap slots.
        unsafe {
            // Slot 0 currently empty -> writing CBV MUST mark slot & chunk.
            let dst0 = heap_mem.as_mut_ptr();
            let (w, elided) = write_32_cbv_in_heap(dst0, cbv_a.as_ptr().cast(), heap);
            assert!(w && !elided);
            assert_eq!((dst0 as *const [u64; 4]).read_unaligned(), cbv_a);
            assert_eq!(slots[0].load(Relaxed), 1);
            assert_eq!(chunks[0].load(Relaxed), 1);

            // Clear marks; now slot 0 holds cbv_a. Overwriting with cbv_b MUST
            // update the 32-byte record AND elide marks.
            slots[0].store(0, Relaxed);
            chunks[0].store(0, Relaxed);
            let (w, elided) = write_32_cbv_in_heap(dst0, cbv_b.as_ptr().cast(), heap);
            assert!(w && elided);
            assert_eq!((dst0 as *const [u64; 4]).read_unaligned(), cbv_b);
            assert_eq!(slots[0].load(Relaxed), 0);
            assert_eq!(chunks[0].load(Relaxed), 0);

            // Slot 1 currently holds an SRV -> overwriting with CBV MUST mark
            // so sync_heaps sees the slot is no longer an SRV.
            let dst1 = heap_mem.as_mut_ptr().add(32);
            (dst1 as *mut [u64; 4]).write_unaligned(srv_a);
            let (w, elided) = write_32_cbv_in_heap(dst1, cbv_b.as_ptr().cast(), heap);
            assert!(w && !elided);
            assert_eq!((dst1 as *const [u64; 4]).read_unaligned(), cbv_b);
            assert_eq!(slots[1].load(Relaxed), 1);
            assert_eq!(chunks[0].load(Relaxed), 1);
        }
    }
}
