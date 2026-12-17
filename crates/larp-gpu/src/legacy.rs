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
//!   that is not all of them. UNDEFINED before (the title does not keep the contents) names
//!   no state, but a legacy transition must name the one the texture is in: that is the
//!   state the last barrier recorded here moved it to, or its creation's ([`STATES`],
//!   `LARP_LEGACY_TRACK=0` takes the common state as before), and the common state for a
//!   texture never seen. Two layouts of one state are a UAV barrier where the state has
//!   unordered access, else nothing. The first half of a split barrier is dropped, its
//!   second half recorded whole.
//! - A global barrier, and a buffer barrier (the layer's, naming one buffer), are a UAV
//!   barrier: of no resource for a global (every unordered access before it is done and
//!   seen), of the buffer for a buffer barrier. A buffer has no state to change: buffers in
//!   the common state promote to the state of each use and decay at the end of each
//!   `ExecuteCommandLists`.
//! - One that orders a read of indirect arguments after it (sync `EXECUTE_INDIRECT` or
//!   `ALL`, access `INDIRECT_ARGUMENT` or `COMMON`) also moves a buffer of ours from the
//!   common state to `INDIRECT_ARGUMENT` and back ([`indirect_sync`]). A UAV barrier waits
//!   for the shaders' writes, but only a transition to `INDIRECT_ARGUMENT` makes the driver
//!   hold the command processor's fetch of the arguments until then: without it a Vega 64
//!   ran indirect dispatches with the records of before their writer (the title's culling
//!   chains, records the layer's clamp had bounded, the mesh emulation's conversion) and
//!   hung in them. The title's own buffer is not moved: it is a heap the title's other
//!   passes read and write in other states, and a transition of any resource gives the
//!   whole wait.
//! - A creation in a layout is the legacy creation in that layout's state. Castable formats
//!   (relaxed format casting, which needs enhanced barriers) are left out:
//!   `crate::formatviews` makes no castable texture on such a host.

use std::collections::HashMap;
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;
use windows::core::{Interface, Result};

static LEGACY: AtomicBool = AtomicBool::new(false);

/// Barriers recorded: groups converted, legacy barriers they became (for the log).
static COUNTS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// The state each texture was last moved to, subresource by subresource, by its resource
/// pointer: set by its creation here ([`committed`], [`placed`], [`reserved`]) and by every
/// transition recorded here ([`texture`]), in the order they are recorded. A barrier from
/// UNDEFINED starts at it. A resource made again at a freed one's address is set anew by
/// its creation; one made elsewhere (a swap chain's buffers) is not known, and its
/// UNDEFINED is the common state.
static STATES: LazyLock<Mutex<HashMap<usize, Vec<i32>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// `LARP_LEGACY_TRACK=0`: an UNDEFINED layout before is the common state, as before
/// [`STATES`].
fn tracking() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_LEGACY_TRACK")
            .map_or(true, |v| !matches!(v.trim(), "0" | "off" | "false" | "no"));
        if !on {
            tracing::info!("legacy barriers: UNDEFINED before is the common state (LARP_LEGACY_TRACK=0)");
        }
        on
    })
}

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
const SYNC_ALL: i32 = 0x1;
const SYNC_EXECUTE_INDIRECT: i32 = 0x800;
const ACCESS_COMMON: i32 = 0;
const ACCESS_INDIRECT_ARGUMENT: i32 = 0x200;
const LAYOUT_UNDEFINED: i32 = -1;

// D3D12_RESOURCE_STATES bits.
const COMMON: i32 = 0;
const INDIRECT_ARGUMENT: i32 = 0x200;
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

/// A texture's subresources: mips × array slices (1 for a volume) × planes.
fn subresource_count(desc: &D3D12_RESOURCE_DESC) -> u32 {
    let slices = if desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D { 1 } else { u32::from(desc.DepthOrArraySize) };
    u32::from(desc.MipLevels.max(1)) * slices.max(1) * planes(desc.Format)
}

/// Notes the state a texture was made in ([`STATES`]); a buffer has none to keep.
fn created(desc: &D3D12_RESOURCE_DESC, state: D3D12_RESOURCE_STATES, out: &Option<ID3D12Resource>) {
    if desc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER || !tracking() {
        return;
    }
    if let Some(r) = out {
        let n = subresource_count(desc) as usize;
        STATES.lock().unwrap_or_else(|e| e.into_inner()).insert(r.as_raw() as usize, vec![state.0; n]);
    }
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
        device.CreateCommittedResource(heap, flags, &d, state, clear, out)?;
        created(&d, state, out);
        Ok(())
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
        device.CreatePlacedResource(heap, offset, &d, state, clear, out)?;
        created(&d, state, out);
        Ok(())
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
        device.CreateReservedResource(desc, state, clear, out)?;
        created(desc, state, out);
        Ok(())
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

/// One legacy transition of [`moves`]: a subresource (`None`: all of them) and the state it
/// leaves.
#[derive(Debug, PartialEq, Eq)]
struct Move {
    subresource: Option<u32>,
    before: i32,
}

/// The transitions that take `named` (`None`: every one of the `known` states' subresources)
/// to `after`, and the known states as they are then. `before` is the state the title's
/// layout before stands for; where that layout is UNDEFINED (`undefined`) and the states are
/// known, each subresource leaves its own known state instead, unless a list of this kind
/// may not name it (`mask`). A subresource already in `after` needs no transition (`uav`
/// says whether a UAV barrier stands for it). A copy list's moves leave the texture in the
/// common state, to which a resource a copy queue touched decays when its submission ends.
fn moves(
    known: Option<&mut [i32]>,
    named: Option<&[u32]>,
    before: i32,
    after: i32,
    undefined: bool,
    mask: i32,
    copy: bool,
) -> (Vec<Move>, bool) {
    let Some(known) = known else {
        if before == after {
            return (Vec::new(), after & UNORDERED != 0);
        }
        let moves = match named {
            None => vec![Move { subresource: None, before }],
            Some(list) => list.iter().map(|&s| Move { subresource: Some(s), before }).collect(),
        };
        return (moves, false);
    };
    let all: Vec<u32>;
    let list = match named {
        Some(list) => list,
        None => {
            all = (0..known.len() as u32).collect();
            &all
        }
    };
    let mut moves = Vec::new();
    let mut uav = false;
    for &s in list {
        let Some(state) = known.get_mut(s as usize) else {
            continue;
        };
        let from = if undefined && *state & !mask == 0 { *state } else { before };
        if from == after {
            uav |= after & UNORDERED != 0;
        } else {
            moves.push(Move { subresource: Some(s), before: from });
        }
        *state = if copy { COMMON } else { after };
    }
    // every subresource from one state: one transition of them all
    if named.is_none() && moves.len() == list.len() && moves.windows(2).all(|w| w[0].before == w[1].before) {
        let before = moves.first().map_or(before, |m| m.before);
        moves = vec![Move { subresource: None, before }];
    }
    (moves, uav)
}

fn texture(t: &D3D12_TEXTURE_BARRIER, mask: i32, copy: bool, out: &mut Vec<D3D12_RESOURCE_BARRIER>) {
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
    let slices = if desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D { 1 } else { u32::from(desc.DepthOrArraySize) };
    let mips = u32::from(desc.MipLevels.max(1));
    let named = subresources(&t.Subresources, mips, slices, planes(desc.Format));
    let mut states = tracking().then(|| STATES.lock().unwrap_or_else(|e| e.into_inner()));
    let n = subresource_count(&desc) as usize;
    let known = states
        .as_mut()
        .and_then(|m| m.get_mut(&(resource.as_raw() as usize)))
        .filter(|k| k.len() == n)
        .map(Vec::as_mut_slice);
    let undefined = t.LayoutBefore.0 == LAYOUT_UNDEFINED;
    let (moves, uav_barrier) = moves(known, named.as_deref(), before, after, undefined, mask, copy);
    drop(states);
    if uav_barrier {
        out.push(uav(Some(&t.pResource)));
    }
    for m in moves {
        let s = m.subresource.unwrap_or(D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES);
        out.push(transition(&t.pResource, s, m.before, after));
    }
}

/// Whether a barrier whose second half is `sync` / `access` orders a read of indirect
/// arguments after it.
fn before_indirect(sync: i32, access: i32) -> bool {
    sync & (SYNC_ALL | SYNC_EXECUTE_INDIRECT) != 0 && (access == ACCESS_COMMON || access & ACCESS_INDIRECT_ARGUMENT != 0)
}

/// The buffer of ours a barrier before a read of indirect arguments moves to
/// `INDIRECT_ARGUMENT` and back (see the module notes): made once, always in the common
/// state between barriers. None with `LARP_LEGACY_INDIRECT_SYNC=0`, or if it was not made.
struct IndirectSync(ManuallyDrop<Option<ID3D12Resource>>);
// SAFETY: a D3D12 resource, free-threaded; never changed once made.
unsafe impl Send for IndirectSync {}
// SAFETY: as above.
unsafe impl Sync for IndirectSync {}

fn indirect_sync() -> Option<&'static ManuallyDrop<Option<ID3D12Resource>>> {
    static MADE: std::sync::OnceLock<Option<IndirectSync>> = std::sync::OnceLock::new();
    MADE.get_or_init(|| {
        if std::env::var("LARP_LEGACY_INDIRECT_SYNC").is_ok_and(|v| matches!(v.trim(), "0" | "off" | "false" | "no")) {
            tracing::info!("legacy barriers: no transition before indirect arguments are read (LARP_LEGACY_INDIRECT_SYNC=0)");
            return None;
        }
        let device = &crate::host::host()?.device;
        let desc = crate::poolheap::buffer_desc(256);
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let mut resource: Option<ID3D12Resource> = None;
        // SAFETY: the heap, description and out pointer live through the call.
        let made = unsafe {
            device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut resource)
        };
        match (made, resource) {
            (Ok(()), Some(resource)) => {
                crate::host::name(&resource, || "VODKA indirect argument sync (legacy barriers)".into());
                tracing::info!(
                    "legacy barriers: a barrier before indirect arguments are read also moves a buffer of ours to \
                     INDIRECT_ARGUMENT and back, so the command processor reads them after their writers"
                );
                Some(IndirectSync(ManuallyDrop::new(Some(resource))))
            }
            (made, _) => {
                tracing::warn!(error = ?made.err(), "legacy barriers: no buffer for the transition before indirect arguments");
                None
            }
        }
    })
    .as_ref()
    .map(|s| &s.0)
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
        let mut indirect = false;
        let kind = list.GetType();
        let mask = allowed(kind);
        let copy = kind == D3D12_COMMAND_LIST_TYPE_COPY;
        for g in groups {
            let n = g.NumBarriers as usize;
            match g.Type {
                D3D12_BARRIER_TYPE_GLOBAL => {
                    let all = std::slice::from_raw_parts(g.Anonymous.pGlobalBarriers, n);
                    for b in all {
                        if b.SyncBefore.0 != SYNC_NONE && b.SyncAfter.0 != SYNC_NONE && b.SyncAfter.0 != SYNC_SPLIT {
                            global = true;
                            indirect |= before_indirect(b.SyncAfter.0, b.AccessAfter.0);
                        }
                    }
                }
                D3D12_BARRIER_TYPE_BUFFER => {
                    let all = std::slice::from_raw_parts(g.Anonymous.pBufferBarriers, n);
                    for b in all {
                        if b.SyncBefore.0 == SYNC_NONE || b.SyncAfter.0 == SYNC_NONE || b.SyncAfter.0 == SYNC_SPLIT {
                            continue;
                        }
                        indirect |= before_indirect(b.SyncAfter.0, b.AccessAfter.0);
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
                        texture(t, mask, copy, &mut out);
                    }
                }
                _ => {}
            }
        }
        if global {
            out.push(uav(None));
        }
        // (A copy list has no indirect arguments to read.)
        let sync = if indirect && !copy { indirect_sync() } else { None };
        if let Some(sync) = sync {
            out.push(transition(sync, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES, COMMON, INDIRECT_ARGUMENT));
        }
        COUNTS[0].fetch_add(1, Ordering::Relaxed);
        COUNTS[1].fetch_add(out.len() as u64, Ordering::Relaxed);
        if !out.is_empty() {
            list.ResourceBarrier(&out);
        }
        if let Some(sync) = sync {
            // Back to the common state, so that every such barrier moves it from there.
            list.ResourceBarrier(&[transition(sync, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES, INDIRECT_ARGUMENT, COMMON)]);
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
    fn indirect_reads_are_found_by_their_barriers_second_half() {
        // the title's barrier to execute-indirect, and the layer's after a clamp
        assert!(before_indirect(SYNC_EXECUTE_INDIRECT, ACCESS_INDIRECT_ARGUMENT));
        // everything after it, any access
        assert!(before_indirect(SYNC_ALL, ACCESS_COMMON));
        // a compute read only, or all syncs for a shader read only
        assert!(!before_indirect(0x80, 0x8));
        assert!(!before_indirect(SYNC_ALL, 0x8));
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
    fn an_unknown_texture_moves_from_the_layout_before() {
        // never seen: the title's layout before (UNDEFINED is the common state), as before
        let (got, uav) = moves(None, None, COMMON, RENDER_TARGET, true, !0, false);
        assert_eq!(got, vec![Move { subresource: None, before: COMMON }]);
        assert!(!uav);
        let (got, _) = moves_of(None, Some(&[1, 2]), SHADER_READ, UNORDERED);
        assert_eq!(got, vec![Move { subresource: Some(1), before: SHADER_READ }, Move { subresource: Some(2), before: SHADER_READ }]);
        // one state to the same: a UAV barrier where it has unordered access
        assert_eq!(moves_of(None, None, UNORDERED, UNORDERED), (Vec::new(), true));
        assert_eq!(moves_of(None, None, SHADER_READ, SHADER_READ), (Vec::new(), false));
    }

    fn moves_of(known: Option<&mut [i32]>, named: Option<&[u32]>, before: i32, after: i32) -> (Vec<Move>, bool) {
        moves(known, named, before, after, false, !0, false)
    }

    #[test]
    fn undefined_before_leaves_the_state_the_texture_is_in() {
        // a target read last frame, made a target again from UNDEFINED
        let mut known = vec![SHADER_READ; 2];
        let (got, uav) = moves(Some(&mut known), None, COMMON, RENDER_TARGET, true, !0, false);
        assert_eq!(got, vec![Move { subresource: None, before: SHADER_READ }]);
        assert!(!uav);
        assert_eq!(known, vec![RENDER_TARGET; 2]);
        // already there: no transition
        let (got, uav) = moves(Some(&mut known), None, COMMON, RENDER_TARGET, true, !0, false);
        assert!(got.is_empty() && !uav);
        // subresources in different states: one transition each, from its own
        let mut known = vec![UNORDERED, SHADER_READ, RENDER_TARGET];
        let (got, uav) = moves(Some(&mut known), None, COMMON, UNORDERED, true, !0, false);
        assert_eq!(
            got,
            vec![Move { subresource: Some(1), before: SHADER_READ }, Move { subresource: Some(2), before: RENDER_TARGET }]
        );
        assert!(uav, "the one in unordered access already gets a UAV barrier");
        assert_eq!(known, vec![UNORDERED; 3]);
    }

    #[test]
    fn a_named_layout_before_is_kept_and_the_states_follow() {
        // the title names its layout before: that state is the transition's, as before
        let mut known = vec![COMMON; 4];
        let (got, _) = moves(Some(&mut known), Some(&[2]), SHADER_READ, COPY_DEST, false, !0, false);
        assert_eq!(got, vec![Move { subresource: Some(2), before: SHADER_READ }]);
        assert_eq!(known, vec![COMMON, COMMON, COPY_DEST, COMMON]);
        // a later UNDEFINED of that subresource starts at copy dest
        let (got, _) = moves(Some(&mut known), Some(&[2]), COMMON, SHADER_READ, true, !0, false);
        assert_eq!(got, vec![Move { subresource: Some(2), before: COPY_DEST }]);
    }

    #[test]
    fn a_copy_list_leaves_the_common_state_and_names_only_its_own() {
        let copy = allowed(D3D12_COMMAND_LIST_TYPE_COPY);
        // known in a pixel-shader state, which a copy list may not name: the layout's instead
        let mut known = vec![SHADER_READ];
        let (got, _) = moves(Some(&mut known), None, COMMON & copy, COPY_DEST, true, copy, true);
        assert_eq!(got, vec![Move { subresource: None, before: COMMON }]);
        // its submission ends with the texture decayed to the common state
        assert_eq!(known, vec![COMMON]);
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
