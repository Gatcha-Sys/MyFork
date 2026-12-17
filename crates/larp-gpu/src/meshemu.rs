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
//! dispatch runs in parts a side of the scratch buffer holds: the compute
//! part, a barrier, a draw of three vertices for each primitive a group may
//! have, one instance a group (`crate::draw` `dispatch_mesh`). A list's
//! parts take the buffer's two sides in turn, so a part's compute half may
//! run while the last part is still drawn, and only the first part of a
//! list waits for earlier work on the buffer ([`groups_per_part`]).
//!
//! An indirect mesh execution's group counts lie in GPU memory. A pass of
//! ours ([`convert`]) reads its records there and lays their groups one
//! after another over [`indirect_rounds`] rounds, each a side of the
//! scratch buffer (the sides in turn, as parts take them): for each round, a record of
//! each title record it covers, a dispatch of the compute half (with its
//! first place in the buffer and the groups of its record before it, set
//! by the record: [`Half::indirect`]) and a draw of one instance whose
//! first vertex is that place's. The host then executes each round's
//! dispatches, a barrier, and its draws. Groups past the last round are not
//! drawn.
//!
//! `LARP_MESH_EMULATION=0` turns it off (mesh pipelines are refused, as
//! before); `LARP_MESH_SCRATCH_MB` sizes the scratch buffer (default 64,
//! 8 to 512); `LARP_MESH_INDIRECT_ROUNDS` sets the rounds of an indirect
//! execution (default 8, 1 to 16).

use std::sync::OnceLock;

use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::s;

use crate::host::{HostList, host};
use crate::hostmem::Pool;

/// The scratch buffer's size without `LARP_MESH_SCRATCH_MB`: 64 MiB, two
/// sides of a part of about 1,600 groups of the title's usual size
/// (20 KiB) each, on a card of 8 GiB.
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
                exploded_cull = larp_shader::emit::mesh_emu_exploded_cull(),
                "mesh emulation: mesh programs run as compute programs and their outputs are drawn \
                 (the host has no mesh shaders; LARP_MESH_EMULATION=0 refuses them instead); triangles with an exploded \
                 corner are left out (LARP_MESH_EMU_EXPLODED=0 draws them)"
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

/// The groups of a mesh dispatch one part runs: as many as one side of the
/// scratch buffer holds, at most the host's 65,535 (0: a group larger than
/// a side).
///
/// The buffer has two sides, and a list's parts take them in turn
/// ([`side_after`]): a part's compute half writes one side while the last
/// part's draw may still read the other, so one barrier (between a part's
/// dispatch and its draw) orders both the part's own draw and the next
/// part but one, which writes the side that draw read.
pub(crate) fn groups_per_part(layout: &larp_shader::emit::MeshLayout) -> u32 {
    let per = scratch_bytes() / 2 / u64::from(layout.group_bytes().max(1));
    per.min(65_535) as u32
}

/// The side a list's next part writes after one that wrote `last` (none:
/// no part yet in the list, which then waits for all earlier work on the
/// buffer first): the other one.
pub(crate) fn side_after(last: Option<u32>) -> u32 {
    last.map_or(0, |s| 1 - (s & 1))
}

/// The compute half of an emulated mesh pipeline and its scratch layout.
pub(crate) struct Emulated {
    pub(crate) half: std::sync::Arc<Half>,
    pub(crate) layout: larp_shader::emit::MeshLayout,
}

/// The compute half of the emulated pipelines of one mesh program, kept for
/// all of them, and what an indirect execution of it needs (made at the
/// first).
pub(crate) struct Half {
    pub(crate) cs: crate::pipeline::host::HostPipeline,
    /// Where its two words are ([`Words`]; none: its program lacks one, and
    /// its parts all take side 0, each behind a barrier of its own).
    pub(crate) words: Option<Words>,
    indirect: OnceLock<Option<Indirect>>,
}

/// The root parameter and the dwords of a compute half's first group place
/// in the scratch buffer (`larp_shader::emit::USER_MESH_SCRATCH_BASE`) and
/// of the groups of its record before it (`USER_GROUP_BASE`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Words {
    pub(crate) param: u32,
    pub(crate) scratch: u32,
    pub(crate) group: u32,
}

fn words(cs: &crate::pipeline::host::HostPipeline) -> Option<Words> {
    use larp_shader::RootType;
    use larp_shader::emit::{USER_GROUP_BASE, USER_MESH_SCRATCH_BASE};
    let stage = cs.stages.first()?;
    let (param, _) = stage.user_data?;
    let words = &stage.translated().host.user_data;
    let word = |code| words.iter().find(|u| u.root == RootType::Other(code)).map(|u| u.index);
    Some(Words { param, scratch: word(USER_MESH_SCRATCH_BASE)?, group: word(USER_GROUP_BASE)? })
}
// SAFETY: as host pipelines are kept for every thread (`crate::pipeline::make`): D3D12
// pipelines, root signatures and command signatures are free-threaded, and a half is never
// changed once made (its indirect part is made once).
unsafe impl Send for Half {}
// SAFETY: as above.
unsafe impl Sync for Half {}

/// The command signature of an indirect execution's dispatches of a
/// compute half: the dispatch's first group place in the scratch buffer
/// (`larp_shader::emit::USER_MESH_SCRATCH_BASE`), the groups of its record
/// before it (`USER_GROUP_BASE`), then the groups ([`DISPATCH_WORDS`] words
/// a record, as [`convert`] writes them); and the root parameter both words
/// are in.
pub(crate) struct Indirect {
    pub(crate) signature: ID3D12CommandSignature,
    pub(crate) param: u32,
    /// Whether a record holds the group word before the scratch word
    /// ([`convert`] writes them in that order then): the program's group word
    /// comes first in its root constants, and the runtime takes a signature's
    /// constants only in the order of their places.
    pub(crate) group_first: bool,
}

/// The words of a dispatch record [`convert`] writes.
const DISPATCH_WORDS: u32 = larp_shader::emit::MESH_EMU_DISPATCH_WORDS;
/// The words of a draw record.
const DRAW_WORDS: u32 = larp_shader::emit::MESH_EMU_DRAW_WORDS;
/// The conversion's source (`larp_shader::emit::MESH_EMU_CONVERT`).
const CONVERT: &str = larp_shader::emit::MESH_EMU_CONVERT;

impl Half {
    /// The indirect part (none: the half's program lacks either word, or
    /// the host refused the signature; said once for the half).
    pub(crate) fn indirect(&self) -> Option<&Indirect> {
        self.indirect
            .get_or_init(|| {
                let made = self.words.and_then(|w| indirect_signature(&self.cs, w));
                if made.is_none() {
                    tracing::warn!(
                        pipeline = %self.cs.name,
                        "mesh emulation: no indirect dispatch signature; its indirect executions are dropped"
                    );
                }
                made
            })
            .as_ref()
    }
}

fn indirect_signature(cs: &crate::pipeline::host::HostPipeline, words: Words) -> Option<Indirect> {
    let Words { param, scratch, group } = words;
    let constant = |dest, count| D3D12_INDIRECT_ARGUMENT_DESC {
        Type: D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT,
        Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0 {
            Constant: D3D12_INDIRECT_ARGUMENT_DESC_0_1 {
                RootParameterIndex: param,
                DestOffsetIn32BitValues: dest,
                Num32BitValuesToSet: count,
            },
        },
    };
    let dispatch = D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, ..Default::default() };
    // The runtime takes a signature's root constants only sorted by their place
    // (`DestOffsetIn32BitValues`), lowest first, and a record's words are read in the order
    // of the arguments. On a Vega 64 the translator had put the group word (17) before the
    // scratch word (18), and the signature that set the scratch word first was refused
    // (`E_INVALIDARG`) for each program, so every indirect mesh execution was dropped. So the
    // record's order follows the places: group first when its place is lower ([`convert`]
    // writes it so), and two neighbouring words are one argument of two words, naming the
    // root parameter once.
    let group_first = group < scratch;
    let (low, high) = if group_first { (group, scratch) } else { (scratch, group) };
    let mut forms: Vec<Vec<D3D12_INDIRECT_ARGUMENT_DESC>> = Vec::new();
    if high == low + 1 {
        forms.push(vec![constant(low, 2), dispatch]);
    }
    if high != low {
        forms.push(vec![constant(low, 1), constant(high, 1), dispatch]);
    }
    let device = &host()?.device;
    let mut refused = Vec::new();
    for arguments in &forms {
        let desc = D3D12_COMMAND_SIGNATURE_DESC {
            ByteStride: DISPATCH_WORDS * 4,
            NumArgumentDescs: arguments.len() as u32,
            pArgumentDescs: arguments.as_ptr(),
            NodeMask: 0,
        };
        let mut signature: Option<ID3D12CommandSignature> = None;
        // SAFETY: the description and its arguments live through the call; the
        // root signature is the half's, which the constants are of.
        match unsafe { device.CreateCommandSignature(&desc, &cs.root, &mut signature) } {
            Ok(()) => {
                if let Some(signature) = signature {
                    if group_first {
                        static SAID: std::sync::Once = std::sync::Once::new();
                        SAID.call_once(|| {
                            tracing::info!(
                                group,
                                scratch,
                                "mesh emulation: indirect records hold the group word before the scratch word"
                            );
                        });
                    }
                    return Some(Indirect { signature, param, group_first });
                }
            }
            Err(e) => refused.push(format!("{} arguments: {e}", arguments.len())),
        }
    }
    tracing::warn!(
        ?refused,
        param,
        scratch,
        group,
        "mesh emulation: indirect dispatch signature refused"
    );
    None
}

type Halves = std::collections::HashMap<(String, bool), std::sync::Arc<Half>>;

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
) -> Option<std::sync::Arc<Half>> {
    let key = (hash.to_owned(), lean);
    if let Some(made) = HALVES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|h| h.get(&key)) {
        return Some(made.clone());
    }
    // (made outside the lock: two threads may make one each, the first kept)
    let cs = make()?;
    let made = std::sync::Arc::new(Half { words: words(&cs), cs, indirect: OnceLock::new() });
    let mut halves = HALVES.lock().unwrap_or_else(|e| e.into_inner());
    Some(halves.get_or_insert_with(Default::default).entry(key).or_insert(made).clone())
}

/// `LARP_MESH_INDIRECT_ROUNDS`: the rounds (each a side of the scratch
/// buffer, the sides in turn) an indirect execution's groups may take
/// (default 8, 1 to [`MOST_ROUNDS`]). Each round costs a barrier whether its
/// groups fill it or not.
pub(crate) fn indirect_rounds() -> u32 {
    static ROUNDS: OnceLock<u32> = OnceLock::new();
    *ROUNDS.get_or_init(|| {
        std::env::var("LARP_MESH_INDIRECT_ROUNDS")
            .ok()
            .and_then(|v| v.trim().parse::<u32>().ok())
            .map_or(8, |n| n.clamp(1, MOST_ROUNDS))
    })
}

/// The most rounds the conversion keeps counts for.
const MOST_ROUNDS: u32 = larp_shader::emit::MESH_EMU_MOST_ROUNDS;
/// The most bytes one conversion writes; past them, fewer rounds.
const MOST_CONVERTED: u64 = 4 << 20;

/// Where [`convert`] writes, in words from its first: each round's count
/// of records first, then the rounds' dispatch records (`records` places
/// each), then their draw records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Converted {
    pub(crate) rounds: u32,
    records: u32,
    dispatch_at: u32,
    draw_at: u32,
    words: u32,
}

impl Converted {
    /// The layout for an execution of at most `records` records over at
    /// most `rounds` rounds: fewer rounds where they would pass
    /// [`MOST_CONVERTED`] (none: not even one fits).
    pub(crate) fn new(rounds: u32, records: u32) -> Option<Self> {
        let per_round = u64::from(records) * u64::from(DISPATCH_WORDS + DRAW_WORDS) * 4;
        let fit = (MOST_CONVERTED / per_round.max(1)).min(u64::from(rounds.clamp(1, MOST_ROUNDS))) as u32;
        if fit == 0 || records == 0 {
            return None;
        }
        let head = fit.next_multiple_of(4);
        let dispatch_at = head;
        let draw_at = dispatch_at + fit * records * DISPATCH_WORDS;
        let words = draw_at + fit * records * DRAW_WORDS;
        Some(Self { rounds: fit, records, dispatch_at, draw_at, words })
    }

    pub(crate) fn bytes(&self) -> u64 {
        u64::from(self.words) * 4
    }

    /// The places a round has for records (its count says how many are
    /// written).
    pub(crate) fn records_per_round(&self) -> u32 {
        self.records
    }

    /// Round `k`'s count of records, its dispatch records and its draw
    /// records, in bytes from the first.
    pub(crate) fn round(&self, k: u32) -> (u64, u64, u64) {
        let at = |w: u32| u64::from(w) * 4;
        (
            at(k),
            at(self.dispatch_at + k * self.records * DISPATCH_WORDS),
            at(self.draw_at + k * self.records * DRAW_WORDS),
        )
    }
}


struct Converter {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
}
// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Converter {}
// SAFETY: as above.
unsafe impl Sync for Converter {}

/// The conversion's source for records of the group word before the scratch
/// word ([`Indirect::group_first`]): [`CONVERT`] with those two stores
/// swapped (none if its text no longer has them as written here).
fn group_first_source() -> Option<String> {
    const SCRATCH_FIRST: &str = "dst[d] = place;\n                    dst[d + 1u] = a - start;";
    const GROUP_FIRST: &str = "dst[d] = a - start;\n                    dst[d + 1u] = place;";
    (CONVERT.matches(SCRATCH_FIRST).count() == 1).then(|| CONVERT.replace(SCRATCH_FIRST, GROUP_FIRST))
}

fn converter(group_first: bool) -> Option<&'static Converter> {
    static MADE: [OnceLock<Option<Converter>>; 2] = [OnceLock::new(), OnceLock::new()];
    MADE[usize::from(group_first)].get_or_init(|| {
        let source = if group_first {
            let Some(source) = group_first_source() else {
                tracing::warn!("mesh emulation: no conversion for records of the group word first; their indirect mesh executions are dropped");
                return None;
            };
            std::borrow::Cow::Owned(source)
        } else {
            std::borrow::Cow::Borrowed(CONVERT)
        };
        match make_converter(&source) {
        Ok(c) => Some(c),
        Err(e) => {
            tracing::warn!(error = %e, "mesh emulation: no conversion pass; indirect mesh executions are dropped");
            None
        }
        }
    })
    .as_ref()
}

fn make_converter(source: &str) -> windows::core::Result<Converter> {
    let device = &host().ok_or_else(windows::core::Error::empty)?.device;
    let mut code: Option<ID3DBlob> = None;
    let mut errors: Option<ID3DBlob> = None;
    // SAFETY: the source and names live through the call; out pointers ours.
    let compiled = unsafe {
        D3DCompile(
            source.as_ptr().cast(),
            source.len(),
            s!("mesh conversion"),
            None,
            None,
            s!("main"),
            s!("cs_5_1"),
            0,
            0,
            &mut code,
            Some(&mut errors),
        )
    };
    if let Err(e) = compiled {
        if let Some(errors) = errors {
            // SAFETY: the blob's own bytes.
            let text =
                unsafe { std::slice::from_raw_parts(errors.GetBufferPointer().cast::<u8>(), errors.GetBufferSize()) };
            tracing::warn!("mesh emulation: the conversion did not compile: {}", String::from_utf8_lossy(text));
        }
        return Err(e);
    }
    let code = code.ok_or_else(windows::core::Error::empty)?;
    let root = crate::host::root_signature_from_params(
        device,
        &[
            crate::host::root_param_constants(0, 9),
            crate::host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_SRV, 0),
            crate::host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_SRV, 1),
            crate::host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 0),
        ],
    )?;
    // SAFETY: the blob's own bytes; our root signature.
    unsafe {
        let bytes = std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize());
        let pso = device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
            pRootSignature: std::mem::transmute_copy(&root),
            CS: D3D12_SHADER_BYTECODE { pShaderBytecode: bytes.as_ptr().cast(), BytecodeLength: bytes.len() },
            ..Default::default()
        })?;
        crate::host::name(&pso, || "mesh emulation: indirect conversion".into());
        Ok(Converter { root, pso })
    }
}

/// Records, in `list`, the conversion of an indirect mesh execution's
/// `records` records of `stride` bytes at `src` (its count at `count`, if
/// any) into a place of the list's indirect scratch buffer of its own, for
/// a program whose groups take `per` groups a round (a side of the scratch
/// buffer, round 0 side `first_side`, the sides in turn) and draw
/// `vertices` vertices each, and the barrier before the executions read it. The
/// buffer, the place's first byte and its layout; none, with nothing
/// recorded, if it does not fit. Replaces the list's compute root signature
/// and pipeline (callers bind theirs after).
pub(crate) fn convert(
    list: &HostList,
    (src, src_at): (&ID3D12Resource, u64),
    count: Option<(&ID3D12Resource, u64)>,
    (stride, records): (u32, u32),
    per: u32,
    vertices: u32,
    first_side: u32,
    group_first: bool,
) -> Option<(ID3D12Resource, u64, Converted)> {
    if stride < 12 || !stride.is_multiple_of(4) || !src_at.is_multiple_of(4) {
        return None;
    }
    let layout = Converted::new(indirect_rounds(), records)?;
    let c = converter(group_first)?;
    let (dst, at) = list.indirect_slot(layout.bytes())?;
    // SAFETY: live D3D12 buffer resources.
    let (src_gpu, dst_gpu) = unsafe { (src.GetGPUVirtualAddress() + src_at, dst.GetGPUVirtualAddress() + at) };
    let count_gpu = match count {
        // SAFETY: as above.
        Some((buffer, off)) if off.is_multiple_of(4) => Some(unsafe { buffer.GetGPUVirtualAddress() } + off),
        Some(_) => return None,
        None => None,
    };
    if !src_gpu.is_multiple_of(4) || !dst_gpu.is_multiple_of(4) {
        return None;
    }
    let constants = [
        stride / 4,
        records,
        u32::from(count_gpu.is_some()),
        per,
        vertices,
        layout.rounds,
        layout.dispatch_at,
        layout.draw_at,
        first_side & 1,
    ];
    list.note_gpu_work();
    #[cfg(feature = "diagnostics")]
    list.note_op(|| format!("mesh conversion (ours): {records} record(s), {} round(s) of {per} groups", layout.rounds));
    // SAFETY: an open list; our root signature and pipeline; the title
    // records' host copy, its count and the list's scratch, live. The
    // scratch stays common (promoted to unordered access here), as
    // `crate::indirect`'s clamp leaves it.
    unsafe {
        let l = &list.list;
        l.SetComputeRootSignature(&c.root);
        l.SetPipelineState(&c.pso);
        l.SetComputeRoot32BitConstants(0, constants.len() as u32, constants.as_ptr().cast(), 0);
        l.SetComputeRootShaderResourceView(1, src_gpu);
        l.SetComputeRootShaderResourceView(2, count_gpu.unwrap_or(src_gpu));
        l.SetComputeRootUnorderedAccessView(3, dst_gpu);
        l.Dispatch(1, 1, 1);
    }
    crate::barriers::clamp_after(list, &dst);
    Some((dst, at, layout))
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
        // A side each: both sides' groups in the buffer.
        assert!(2 * u64::from(per) * u64::from(layout.group_bytes()) <= scratch_bytes());
        assert!(2 * u64::from(per + 1) * u64::from(layout.group_bytes()) > scratch_bytes() || per == 65_535);
    }

    #[test]
    fn a_lists_parts_take_the_sides_in_turn() {
        assert_eq!(side_after(None), 0);
        assert_eq!(side_after(Some(0)), 1);
        assert_eq!(side_after(Some(1)), 0);
    }

    #[test]
    fn the_group_first_conversion_swaps_only_the_two_words() {
        let source = group_first_source().expect("the stores as written");
        assert_eq!(source.len(), CONVERT.len());
        assert!(source.contains("dst[d] = a - start;") && source.contains("dst[d + 1u] = place;"));
        assert!(!source.contains("dst[d] = place;"));
    }

    #[test]
    fn a_conversion_keeps_to_its_bytes() {
        let c = Converted::new(8, 100).expect("fits");
        assert_eq!(c.rounds, 8);
        let (count, dispatches, draws) = c.round(7);
        assert_eq!(count, 28);
        assert!(dispatches < draws && draws + 100 * u64::from(DRAW_WORDS) * 4 <= c.bytes());
        // Fewer rounds where they would pass the bytes; none where one does.
        let wide = Converted::new(16, 20_000).expect("one round fits");
        assert!(wide.rounds < 16 && wide.bytes() <= MOST_CONVERTED + 64);
        assert!(Converted::new(4, 1 << 20).is_none());
        assert!(Converted::new(4, 0).is_none());
    }
}
