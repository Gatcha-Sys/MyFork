//! Mesh pipelines on a host without mesh shaders (AMD GCN: Vega 56/64,
//! Polaris; `D3D12_OPTIONS7.MeshShaderTier` none).
//!
//! The title draws much of its world with mesh shaders. Without them every
//! such pipeline was refused and its geometry was missing. On such a host
//! the translator lowers each mesh program as a compute program that stores
//! its vertices and primitives in one scratch buffer
//! (`larp_shader::emit::MeshLayout`), at a fixed view-heap slot every view
//! heap shows (`larp_shader::emit::mesh_scratch_slot`). A title mesh
//! pipeline becomes two host pipelines (`crate::pipeline::host`): that
//! compute program, bound with the title's graphics roots, and a graphics
//! pipeline of a vertex program made for it
//! (`larp_shader::emit::mesh_emu_vs`) and the title's pixel program. A mesh
//! dispatch runs in parts the scratch buffer holds: the compute part, a
//! barrier, a draw of three vertices for each primitive a group may have,
//! one instance a group (`crate::draw` `dispatch_mesh`).
//!
//! `LARP_MESH_EMULATION=0` turns it off (mesh pipelines are refused, as
//! before); `LARP_MESH_SCRATCH_MB` sizes the scratch buffer (default 64,
//! 8 to 512).

use std::sync::OnceLock;

use windows::Win32::Graphics::Direct3D12::ID3D12Resource;

use crate::host::host;
use crate::hostmem::Pool;

/// The scratch buffer's size without `LARP_MESH_SCRATCH_MB`: 64 MiB, a part
/// of about three thousand groups of the title's usual size (20 KiB), on a
/// card of 8 GiB.
const DEFAULT_MB: u64 = 64;

/// `LARP_MESH_EMULATION`: on unless `0`, `off`, `false` or `no`.
pub(crate) fn switch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        !matches!(
            std::env::var("LARP_MESH_EMULATION").ok().map(|v| v.trim().to_ascii_lowercase()).as_deref(),
            Some("0" | "off" | "false" | "no")
        )
    })
}

/// Whether mesh programs run as compute programs on this host: the
/// translator was told the host has no mesh shaders
/// (`crate::host` at device creation, with [`switch`] on).
pub(crate) fn on() -> bool {
    !larp_shader::emit::has_mesh_shaders()
}

/// The scratch buffer's bytes.
pub(crate) fn scratch_bytes() -> u64 {
    static BYTES: OnceLock<u64> = OnceLock::new();
    *BYTES.get_or_init(|| {
        let mb = std::env::var("LARP_MESH_SCRATCH_MB")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map_or(DEFAULT_MB, |mb| mb.clamp(8, 512));
        mb << 20
    })
}

struct Scratch(ID3D12Resource);
// SAFETY: D3D12 resources are free-threaded; the buffer is never released.
unsafe impl Send for Scratch {}
// SAFETY: as above.
unsafe impl Sync for Scratch {}

static SCRATCH: OnceLock<Option<Scratch>> = OnceLock::new();

/// The scratch buffer, made at the first ask (none: it could not be made).
pub(crate) fn scratch() -> Option<&'static ID3D12Resource> {
    SCRATCH
        .get_or_init(|| {
            let bytes = scratch_bytes();
            // Device-local, in the common state: a buffer is promoted to
            // unordered access at its first use in a list, and decays back
            // after it.
            let buffer = host()?.uav_buffer(Pool::Bind, bytes)?;
            crate::host::name(&buffer, || "mesh emulation scratch".into());
            tracing::info!(
                mib = bytes >> 20,
                slot = larp_shader::emit::mesh_scratch_slot(),
                "mesh emulation: mesh programs run as compute programs and their outputs are drawn \
                 (the host has no mesh shaders; LARP_MESH_EMULATION=0 refuses them instead)"
            );
            Some(Scratch(buffer))
        })
        .as_ref()
        .map(|s| &s.0)
}

/// Shows the scratch buffer in view heap `heap` at the slot shaders store
/// through, if `first_dynamic`, the heap's first dynamic slot, puts that
/// slot where shaders know it.
pub(crate) fn show(heap: &crate::descriptor::host::HostHeap, first_dynamic: u32) {
    if !on() {
        return;
    }
    let slot = larp_shader::emit::mesh_scratch_slot();
    if first_dynamic + 3 != slot {
        tracing::warn!(first_dynamic, slot, "mesh emulation: no scratch view in a view heap whose slots lie elsewhere");
        return;
    }
    if let Some(buffer) = scratch() {
        heap.raw_uav_at(slot, buffer, 0, scratch_bytes());
    }
}

/// The groups of a mesh dispatch one part runs: as many as the scratch
/// buffer holds, at most the host's 65,535 (0: a group larger than the
/// buffer).
pub(crate) fn groups_per_part(layout: &larp_shader::emit::MeshLayout) -> u32 {
    let per = scratch_bytes() / u64::from(layout.group_bytes().max(1));
    per.min(65_535) as u32
}

/// The compute half of an emulated mesh pipeline and its scratch layout.
pub(crate) struct Emulated {
    pub(crate) cs: std::sync::Arc<crate::pipeline::host::HostPipeline>,
    pub(crate) layout: larp_shader::emit::MeshLayout,
}

/// A compute half kept for other pipelines of its mesh program.
struct Half(std::sync::Arc<crate::pipeline::host::HostPipeline>);
// SAFETY: as host pipelines are kept for every thread (`crate::pipeline::make`): D3D12
// pipelines and root signatures are free-threaded, and a half is never changed once made.
unsafe impl Send for Half {}
// SAFETY: as above.
unsafe impl Sync for Half {}

type Halves = std::collections::HashMap<(String, bool), Half>;

/// The compute halves made, by mesh program (its hash) and whether it was
/// made without promoted bindings: a program the title pairs with many
/// pixel programs runs as one compute pipeline.
static HALVES: std::sync::Mutex<Option<Halves>> = std::sync::Mutex::new(None);

/// The compute half for mesh program `hash` (`lean`: without promoted
/// bindings), made by `make` the first time.
pub(crate) fn compute_half(
    hash: &str,
    lean: bool,
    make: impl FnOnce() -> Option<crate::pipeline::host::HostPipeline>,
) -> Option<std::sync::Arc<crate::pipeline::host::HostPipeline>> {
    let key = (hash.to_owned(), lean);
    if let Some(made) = HALVES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|h| h.get(&key)) {
        return Some(made.0.clone());
    }
    // (made outside the lock: two threads may make one each, the first kept)
    let made = std::sync::Arc::new(make()?);
    let mut halves = HALVES.lock().unwrap_or_else(|e| e.into_inner());
    Some(halves.get_or_insert_with(Default::default).entry(key).or_insert(Half(made)).0.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_what_the_scratch_buffer_holds() {
        let layout = larp_shader::emit::MeshLayout {
            vertex_elements: 8,
            primitive_elements: 1,
            max_vertices: 128,
            max_primitives: 128,
        };
        let per = groups_per_part(&layout);
        assert!(per > 0);
        assert!(u64::from(per) * u64::from(layout.group_bytes()) <= scratch_bytes());
        assert!(u64::from(per + 1) * u64::from(layout.group_bytes()) > scratch_bytes() || per == 65_535);
    }
}
