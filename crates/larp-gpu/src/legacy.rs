//! D3D12 without enhanced barriers (`D3D12_OPTIONS12.EnhancedBarriersSupported` false: AMD's
//! driver for GCN cards, Vega and Polaris).
//!
//! The layer records the title's orderings, and its own waits, as enhanced barrier groups
//! (`crate::barriers`), and makes a title texture in the layout the title names
//! (`crate::resource` `host_texture`). On such a host every one of those goes through here
//! ([`on`]): a group becomes legacy `ResourceBarrier`s, a creation in a layout the legacy
//! creation in the state that layout stands for.
//!
//! - A texture barrier is a transition between the states of its two layouts
//!   ([`state_of`]), legal for the texture's flags, subresource by subresource for a range
//!   that is not all of them. UNDEFINED before (the title does not keep the contents) is taken
//!   as the common state. Two layouts of one state are a UAV barrier where the state has
//!   unordered access, else nothing. The first half of a split barrier is dropped, its
//!   second half recorded whole.
//! - A global barrier, and a buffer barrier (the layer's, naming one buffer), are a UAV
//!   barrier: of no resource for a global (every unordered access before it is done and
//!   seen), of the buffer for a buffer barrier. A buffer has no state to change: buffers in
//!   the common state promote to the state of each use and decay at the end of each
//!   `ExecuteCommandLists`.
//! - A creation in a layout is the legacy creation in that layout's state. Castable formats
//!   (relaxed format casting, which needs enhanced barriers) are left out:
//!   `crate::formatviews` makes no castable texture on such a host.

use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;
use windows::core::{Interface, Result};

static LEGACY: AtomicBool = AtomicBool::new(false);

/// Barriers recorded: groups converted, legacy barriers they became (for the log).
static COUNTS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Whether the host has no enhanced barriers, so that this module records them as legacy
/// barriers. `LARP_LEGACY_BARRIERS=1` asks for it on any host (to try the path on a card
/// that has them).
pub(crate) fn on() -> bool {
    LEGACY.load(Ordering::Relaxed)
}

/// Set when the host device is made (`crate::host` `enhanced_barriers`).
pub(crate) fn set(on: bool) {
    LEGACY.store(on, Ordering::Relaxed);
}

/// `LARP_LEGACY_BARRIERS`: `1` forces legacy barriers, `0` refuses a host without enhanced
/// ones (as before); unset, legacy barriers where the host has no enhanced ones.
pub(crate) fn asked() -> Option<bool> {
    match std::env::var("LARP_LEGACY_BARRIERS").ok()?.trim() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// Groups converted and the legacy barriers they became.
pub(crate) fn counts() -> [u64; 2] {
    [COUNTS[0].load(Ordering::Relaxed), COUNTS[1].load(Ordering::Relaxed)]
}

const SYNC_NONE: i32 = 0;
const SYNC_SPLIT: i32 = 0x8000_0000_u32 as i32;
const LAYOUT_UNDEFINED: i32 = -1;

// D3D12_RESOURCE_STATES bits.
const COMMON: i32 = 0;
const RENDER_TARGET: i32 = 0x4;
const UNORDERED: i32 = 0x8;
const NON_PIXEL: i32 = 0x40;
const DEPTH_WRITE: i32 = 0x10;
const DEPTH_READ: i32 = 0x20;
const SHADER_READ: i32 = NON_PIXEL | 0x80;
const COPY_DEST: i32 = 0x400;
const COPY_SOURCE: i32 = 0x800;
const RESOLVE_DEST: i32 = 0x1000;
const RESOLVE_SOURCE: i32 = 0x2000;
const SHADING_RATE_SOURCE: i32 = 0x0100_0000;
const GENERIC_READ_BUFFER: i32 = 0x1 | 0x2 | 0x40 | 0x80 | 0x200 | 0x800;

/// The legacy state a texture layout stands for (`D3D12_BARRIER_LAYOUT`; 31, the console's
/// back buffer handed to the display, and the queue-specific layouts as their kind). The
/// compute queue's layouts (25, 27) have no pixel-shader state: a compute list may not move a
/// texture into one.
pub(crate) fn state_of(layout: i32) -> i32 {
    match layout {
        0 | 18 | 24 | 30 | 31 | LAYOUT_UNDEFINED => COMMON,
        1 | 19 => SHADER_READ | COPY_SOURCE,
        25 => NON_PIXEL | COPY_SOURCE,
        2 => RENDER_TARGET,
        3 | 20 | 26 => UNORDERED,
        4 => DEPTH_WRITE,
        5 => DEPTH_READ | SHADER_READ,
        6 | 21 => SHADER_READ,
        27 => NON_PIXEL,
        7 | 22 | 28 => COPY_SOURCE,
        8 | 23 | 29 => COPY_DEST,
        9 => RESOLVE_SOURCE,
        10 => RESOLVE_DEST,
        11 => SHADING_RATE_SOURCE,
        _ => COMMON,
    }
}

/// The texture states a command list of `kind` may move a resource to or from: a compute list
/// has no target, depth, resolve, shading-rate or pixel-shader state, and a copy list only the
/// copy ones (an invalid barrier there can lose the device on a card that does not check it).
fn allowed(kind: D3D12_COMMAND_LIST_TYPE) -> i32 {
    match kind {
        D3D12_COMMAND_LIST_TYPE_COMPUTE => UNORDERED | NON_PIXEL | COPY_DEST | COPY_SOURCE,
        D3D12_COMMAND_LIST_TYPE_COPY => COPY_DEST | COPY_SOURCE,
        _ => !0,
    }
}

/// `state` without what a resource of `flags` cannot be in (`D3D12_RESOURCE_FLAGS`).
fn legal(flags: D3D12_RESOURCE_FLAGS, state: i32) -> i32 {
    crate::host::legal_for(flags.0 as u32, state as u32) as i32
}

/// The state a creation in `layout` starts a resource in, on a heap of `heap` type.
fn initial(desc: &D3D12_RESOURCE_DESC, layout: D3D12_BARRIER_LAYOUT, heap: D3D12_HEAP_TYPE) -> D3D12_RESOURCE_STATES {
    if desc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER {
        return D3D12_RESOURCE_STATES(match heap {
            D3D12_HEAP_TYPE_UPLOAD => GENERIC_READ_BUFFER,
            D3D12_HEAP_TYPE_READBACK => COPY_DEST,
            _ => COMMON,
        });
    }
    D3D12_RESOURCE_STATES(legal(desc.Flags, state_of(layout.0)))
}

/// `D3D12_RESOURCE_DESC1` without its sampler feedback region.
fn plain(d: &D3D12_RESOURCE_DESC1) -> D3D12_RESOURCE_DESC {
    D3D12_RESOURCE_DESC {
        Dimension: d.Dimension,
        Alignment: d.Alignment,
        Width: d.Width,
        Height: d.Height,
        DepthOrArraySize: d.DepthOrArraySize,
        MipLevels: d.MipLevels,
        Format: d.Format,
        SampleDesc: d.SampleDesc,
        Layout: d.Layout,
        Flags: d.Flags,
    }
}

fn device10(device: &ID3D12Device) -> Result<ID3D12Device10> {
    device.cast::<ID3D12Device10>()
}

/// `ID3D12Device10::CreateCommittedResource3`, or on a host without enhanced barriers the
/// legacy creation in `layout`'s state.
///
/// # Safety
/// As the call it stands for.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn committed(
    device: &ID3D12Device,
    heap: &D3D12_HEAP_PROPERTIES,
    flags: D3D12_HEAP_FLAGS,
    desc: &D3D12_RESOURCE_DESC1,
    layout: D3D12_BARRIER_LAYOUT,
    clear: Option<*const D3D12_CLEAR_VALUE>,
    casts: Option<&[DXGI_FORMAT]>,
    out: &mut Option<ID3D12Resource>,
) -> Result<()> {
    unsafe {
        if !on() {
            return device10(device)?.CreateCommittedResource3(
                heap,
                flags,
                desc,
                layout,
                clear,
                None::<&ID3D12ProtectedResourceSession>,
                casts,
                out,
            );
        }
        let d = plain(desc);
        let state = initial(&d, layout, heap.Type);
        device.CreateCommittedResource(heap, flags, &d, state, clear, out)
    }
}

/// `ID3D12Device10::CreatePlacedResource2`, or the legacy creation (see [`committed`]).
///
/// # Safety
/// As the call it stands for.
pub(crate) unsafe fn placed(
    device: &ID3D12Device,
    heap: &ID3D12Heap,
    offset: u64,
    desc: &D3D12_RESOURCE_DESC1,
    layout: D3D12_BARRIER_LAYOUT,
    clear: Option<*const D3D12_CLEAR_VALUE>,
    casts: Option<&[DXGI_FORMAT]>,
    out: &mut Option<ID3D12Resource>,
) -> Result<()> {
    unsafe {
        if !on() {
            return device10(device)?.CreatePlacedResource2(heap, offset, desc, layout, clear, casts, out);
        }
        let d = plain(desc);
        let state = initial(&d, layout, heap.GetDesc().Properties.Type);
        device.CreatePlacedResource(heap, offset, &d, state, clear, out)
    }
}

/// `ID3D12Device10::CreateReservedResource2`, or the legacy creation (see [`committed`]).
///
/// # Safety
/// As the call it stands for.
pub(crate) unsafe fn reserved(
    device: &ID3D12Device,
    desc: &D3D12_RESOURCE_DESC,
    layout: D3D12_BARRIER_LAYOUT,
    clear: Option<*const D3D12_CLEAR_VALUE>,
    casts: Option<&[DXGI_FORMAT]>,
    out: &mut Option<ID3D12Resource>,
) -> Result<()> {
    unsafe {
        if !on() {
            return device10(device)?.CreateReservedResource2(
                desc,
                layout,
                clear,
                None::<&ID3D12ProtectedResourceSession>,
                casts,
                out,
            );
        }
        let state = initial(desc, layout, D3D12_HEAP_TYPE_DEFAULT);
        device.CreateReservedResource(desc, state, clear, out)
    }
}

fn uav(resource: Option<&ManuallyDrop<Option<ID3D12Resource>>>) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            UAV: ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER {
                // SAFETY: a borrowed pointer (or none); the barrier never releases it.
                pResource: match resource {
                    Some(r) => unsafe { std::mem::transmute_copy(r) },
                    None => ManuallyDrop::new(None),
                },
            }),
        },
    }
}

fn transition(
    resource: &ManuallyDrop<Option<ID3D12Resource>>,
    subresource: u32,
    before: i32,
    after: i32,
) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                // SAFETY: a borrowed pointer; the barrier never releases it.
                pResource: unsafe { std::mem::transmute_copy(resource) },
                Subresource: subresource,
                StateBefore: D3D12_RESOURCE_STATES(before),
                StateAfter: D3D12_RESOURCE_STATES(after),
            }),
        },
    }
}

/// The subresource indices of `range` in a texture of `mips` levels, `slices` array slices
/// and `planes` planes, or `None` for all of them.
pub(crate) fn subresources(range: &D3D12_BARRIER_SUBRESOURCE_RANGE, mips: u32, slices: u32, planes: u32) -> Option<Vec<u32>> {
    if range.NumMipLevels == 0 {
        // one subresource by index, or all
        return (range.IndexOrFirstMipLevel != u32::MAX).then(|| vec![range.IndexOrFirstMipLevel]);
    }
    let (m0, nm) = (range.IndexOrFirstMipLevel, range.NumMipLevels.min(mips.saturating_sub(range.IndexOrFirstMipLevel)));
    let ns = if range.NumArraySlices == 0 { slices } else { range.NumArraySlices };
    let s0 = range.FirstArraySlice;
    let ns = ns.min(slices.saturating_sub(s0));
    let np = if range.NumPlanes == 0 { planes } else { range.NumPlanes };
    let p0 = range.FirstPlane;
    let np = np.min(planes.saturating_sub(p0));
    if m0 == 0 && nm == mips && s0 == 0 && ns == slices && p0 == 0 && np == planes {
        return None;
    }
    let mut out = Vec::with_capacity((nm * ns * np) as usize);
    for p in p0..p0 + np {
        for s in s0..s0 + ns {
            for m in m0..m0 + nm {
                out.push(m + s * mips + p * mips * slices);
            }
        }
    }
    Some(out)
}

/// The planes of a format (2 for the depth-stencil formats with stencil, else 1).
fn planes(format: DXGI_FORMAT) -> u32 {
    use windows::Win32::Graphics::Dxgi::Common::*;
    match format {
        DXGI_FORMAT_D24_UNORM_S8_UINT
        | DXGI_FORMAT_D32_FLOAT_S8X24_UINT
        | DXGI_FORMAT_R24G8_TYPELESS
        | DXGI_FORMAT_R32G8X24_TYPELESS
        | DXGI_FORMAT_NV12
        | DXGI_FORMAT_P010
        | DXGI_FORMAT_P016 => 2,
        _ => 1,
    }
}

fn texture(t: &D3D12_TEXTURE_BARRIER, mask: i32, out: &mut Vec<D3D12_RESOURCE_BARRIER>) {
    // the first half of a split barrier: its second half is recorded whole
    if t.SyncAfter.0 == SYNC_SPLIT {
        return;
    }
    // a discard to UNDEFINED: nothing to keep
    if t.LayoutAfter.0 == LAYOUT_UNDEFINED {
        return;
    }
    let Some(resource) = t.pResource.as_ref() else {
        return;
    };
    // SAFETY: a live resource the caller holds through the call.
    let desc = unsafe { resource.GetDesc() };
    let before = legal(desc.Flags, state_of(t.LayoutBefore.0)) & mask;
    let after = legal(desc.Flags, state_of(t.LayoutAfter.0)) & mask;
    if before == after {
        if after & UNORDERED != 0 {
            out.push(uav(Some(&t.pResource)));
        }
        return;
    }
    let slices = if desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D { 1 } else { u32::from(desc.DepthOrArraySize) };
    let mips = u32::from(desc.MipLevels.max(1));
    match subresources(&t.Subresources, mips, slices, planes(desc.Format)) {
        None => out.push(transition(&t.pResource, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES, before, after)),
        Some(list) => {
            for s in list {
                out.push(transition(&t.pResource, s, before, after));
            }
        }
    }
}

/// `groups` recorded into `list`: as they are where the host has enhanced barriers, else as
/// the legacy barriers they stand for (see the module notes).
///
/// # Safety
/// An open list; the groups' barriers, and the resources they name, live through the call.
pub(crate) unsafe fn barrier(list: &ID3D12GraphicsCommandList7, groups: &[D3D12_BARRIER_GROUP]) {
    unsafe {
        if !on() {
            list.Barrier(groups);
            return;
        }
        let mut out: Vec<D3D12_RESOURCE_BARRIER> = Vec::new();
        let mut global = false;
        let mask = allowed(list.GetType());
        for g in groups {
            let n = g.NumBarriers as usize;
            match g.Type {
                D3D12_BARRIER_TYPE_GLOBAL => {
                    let all = std::slice::from_raw_parts(g.Anonymous.pGlobalBarriers, n);
                    global |= all.iter().any(|b| {
                        b.SyncBefore.0 != SYNC_NONE && b.SyncAfter.0 != SYNC_NONE && b.SyncAfter.0 != SYNC_SPLIT
                    });
                }
                D3D12_BARRIER_TYPE_BUFFER => {
                    let all = std::slice::from_raw_parts(g.Anonymous.pBufferBarriers, n);
                    for b in all {
                        if b.SyncBefore.0 == SYNC_NONE || b.SyncAfter.0 == SYNC_NONE || b.SyncAfter.0 == SYNC_SPLIT {
                            continue;
                        }
                        if b.pResource.is_some() {
                            out.push(uav(Some(&b.pResource)));
                        } else {
                            global = true;
                        }
                    }
                }
                D3D12_BARRIER_TYPE_TEXTURE => {
                    let all = std::slice::from_raw_parts(g.Anonymous.pTextureBarriers, n);
                    for t in all {
                        texture(t, mask, &mut out);
                    }
                }
                _ => {}
            }
        }
        if global {
            out.push(uav(None));
        }
        COUNTS[0].fetch_add(1, Ordering::Relaxed);
        COUNTS[1].fetch_add(out.len() as u64, Ordering::Relaxed);
        if !out.is_empty() {
            list.ResourceBarrier(&out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(m0: u32, nm: u32, s0: u32, ns: u32, p0: u32, np: u32) -> D3D12_BARRIER_SUBRESOURCE_RANGE {
        D3D12_BARRIER_SUBRESOURCE_RANGE {
            IndexOrFirstMipLevel: m0,
            NumMipLevels: nm,
            FirstArraySlice: s0,
            NumArraySlices: ns,
            FirstPlane: p0,
            NumPlanes: np,
        }
    }

    #[test]
    fn ranges_become_legacy_subresource_indices() {
        // all, by index or by a full range
        assert_eq!(subresources(&range(u32::MAX, 0, 0, 0, 0, 0), 4, 2, 1), None);
        assert_eq!(subresources(&range(0, 4, 0, 2, 0, 1), 4, 2, 1), None);
        // one by index
        assert_eq!(subresources(&range(5, 0, 0, 0, 0, 0), 4, 2, 1), Some(vec![5]));
        // mip 1 of every slice: mip + slice * mips
        assert_eq!(subresources(&range(1, 1, 0, 2, 0, 1), 4, 2, 1), Some(vec![1, 5]));
        // the stencil plane of a depth texture of 3 mips
        assert_eq!(subresources(&range(0, 3, 0, 1, 1, 1), 3, 1, 2), Some(vec![3, 4, 5]));
    }

    #[test]
    fn layouts_map_to_their_states() {
        assert_eq!(state_of(2), RENDER_TARGET);
        assert_eq!(state_of(3), UNORDERED);
        assert_eq!(state_of(6), SHADER_READ);
        assert_eq!(state_of(21), SHADER_READ);
        assert_eq!(state_of(LAYOUT_UNDEFINED), COMMON);
        assert_eq!(state_of(31), COMMON);
        assert_eq!(state_of(5) & DEPTH_READ, DEPTH_READ);
    }

    #[test]
    fn the_compute_queues_layouts_have_no_pixel_shader_state() {
        // 21 and 27: the direct and the compute queue's shader resource layouts
        assert_eq!(state_of(21), NON_PIXEL | 0x80);
        assert_eq!(state_of(27), NON_PIXEL);
        assert_eq!(state_of(25), NON_PIXEL | COPY_SOURCE);
        for layout in [24, 25, 26, 27, 28, 29] {
            assert_eq!(state_of(layout) & !allowed(D3D12_COMMAND_LIST_TYPE_COMPUTE), 0, "layout {layout}");
        }
    }

    #[test]
    fn a_compute_or_copy_list_is_kept_to_its_states() {
        let compute = allowed(D3D12_COMMAND_LIST_TYPE_COMPUTE);
        // generic layouts used on a compute list lose the pixel-shader bit, not the rest
        assert_eq!(state_of(6) & compute, NON_PIXEL);
        assert_eq!(state_of(1) & compute, NON_PIXEL | COPY_SOURCE);
        assert_eq!(state_of(2) & compute, 0);
        assert_eq!(state_of(4) & compute, 0);
        assert_eq!(state_of(3) & compute, UNORDERED);
        let copy = allowed(D3D12_COMMAND_LIST_TYPE_COPY);
        assert_eq!(state_of(8) & copy, COPY_DEST);
        assert_eq!(state_of(3) & copy, 0);
        assert_eq!(allowed(D3D12_COMMAND_LIST_TYPE_DIRECT), !0);
    }
}
