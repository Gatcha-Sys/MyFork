//! Mesh programs on a host without mesh shaders (AMD GCN: Vega, Polaris).
//!
//! The console's mesh program is lowered as a compute program of the same
//! thread group ([`super::has_mesh_shaders`]): where it would set its
//! counts, emit a primitive's indices or store a vertex or primitive
//! output, it stores the same values to its group's place in the scratch
//! buffer ([`super::shader::MeshLayout`], at view-heap slot
//! [`super::mesh_scratch_slot`]). The host then draws three vertices for
//! each primitive a group may have, one instance a group, with the vertex
//! program [`mesh_emu_vs`] makes for the pipeline: it reads its primitive's
//! indices and its corner's vertex back and writes what the pipeline's
//! pixel program reads, register for register. Per-primitive outputs go to
//! the three corners alike, so a pixel program reads the same value
//! whichever corner is the provoking one.

use super::bitcode::{Attr, Bin, Cast, Term, V, pred};
use super::container::SigElement;
use super::shader::{MeshLayout, Shader};
use crate::ShaderError;
use crate::dxbc::{Container, FourCC};
use crate::native::MeshIo;

/// The scratch layout of a mesh program with `vertex_elements` vertex and
/// `primitive_elements` primitive signature elements (the console
/// container's, the primitive id and cull flag left out as
/// `super::emit_program` leaves them out).
pub(crate) fn mesh_layout(vertex_elements: usize, primitive_elements: usize, ms: &MeshIo) -> MeshLayout {
    MeshLayout {
        vertex_elements: vertex_elements as u32,
        primitive_elements: primitive_elements as u32,
        max_vertices: ms.max_vertices,
        max_primitives: ms.max_primitives,
    }
}

/// A console mesh program's outputs as its translation has them: the vertex
/// signature, the primitive signature, and its declared counts.
fn console_outputs(ms: &[u8]) -> Result<(Vec<SigElement>, Vec<SigElement>, MeshIo), ShaderError> {
    let c = Container::parse(ms)?;
    let sig = |fourcc| -> Result<Vec<SigElement>, ShaderError> {
        match c.part(fourcc) {
            Some(part) => super::signature(part.data),
            None => Ok(Vec::new()),
        }
    };
    let vertices = sig(FourCC::OSG1)?;
    let mut prims = sig(FourCC::PSG1)?;
    prims.retain(|e| !matches!(e.kind, 10 | 30));
    let native = super::translated_program(&c)?;
    let crate::native::StageIo::Ms(io) = native.io else {
        return Err(ShaderError::Malformed("not a mesh program"));
    };
    Ok((vertices, prims, io))
}

/// The scratch layout the translation of the console mesh program `ms` (its
/// container) stores its groups in on a host without mesh shaders.
pub fn mesh_emu_layout(ms: &[u8]) -> Result<MeshLayout, ShaderError> {
    let (vertices, prims, io) = console_outputs(ms)?;
    Ok(mesh_layout(vertices.len(), prims.len(), &io))
}

/// The words of a dispatch record of an emulated indirect mesh execution
/// ([`MESH_EMU_CONVERT`]): the dispatch's first group place in the scratch
/// buffer (`USER_MESH_SCRATCH_BASE`), the groups of its title record before
/// it (`USER_GROUP_BASE`), then the groups in x, y and z.
pub const MESH_EMU_DISPATCH_WORDS: u32 = 5;
/// The words of a draw record: vertices an instance (the vertex program's
/// vertices a group, times the groups), one instance, the first vertex (the
/// first group place's) and the first instance (0).
pub const MESH_EMU_DRAW_WORDS: u32 = 4;
/// The most rounds [`MESH_EMU_CONVERT`] counts records for.
pub const MESH_EMU_MOST_ROUNDS: u32 = 16;

/// The pass (HLSL for the system's compiler, `cs_5_1`; one group) that turns
/// the records of an indirect mesh execution into the emulation's: its
/// constants (`b0`) are the record stride in words, the records, whether a
/// count (`t1`, its first word) bounds them, the groups a round holds, the
/// vertex program's vertices a group, the rounds, the words where the
/// dispatch and the draw records begin, and the side of the scratch buffer
/// round 0 takes (round k takes side `(side0 + k) & 1`, whose first group
/// place is `side * per`). It writes (`u0`, words) each round's
/// count of records from word 0, then round k's dispatch records from
/// `dispatch_at + k * records * 5`, its draw records from
/// `draw_at + k * records * 4`. The title's records are at `t0`.
///
/// The conversion: one group of 64 lanes walks the title's records in order,
/// 64 at a time. A scan of their group counts gives each record its groups'
/// places, one after another; for each round (`per` groups), a record writes
/// the part of its groups that falls in it at the place after the records
/// wholly before the round. Records past a count buffer's count, over 65,535
/// groups (a slot the title has not filled, all ones) or with no groups in y
/// or z have none. Written for `D3DCompile` (as the host's indirect clamp):
/// structured word buffers, the loop bound in constants (its barriers are in
/// flow every lane takes).
pub const MESH_EMU_CONVERT: &str = r#"
cbuffer Convert : register(b0) {
    uint stride_words;
    uint records;
    uint has_count;
    uint per;
    uint vertices;
    uint rounds;
    uint dispatch_at;
    uint draw_at;
    uint side0;
};
StructuredBuffer<uint> src_args : register(t0);
StructuredBuffer<uint> count_buf : register(t1);
RWStructuredBuffer<uint> dst : register(u0);
static const uint MOST = 65535u;
static const uint CAP = 1u << 30;
groupshared uint sums[64];
groupshared uint firsts[16];
groupshared uint ends[16];
[numthreads(64, 1, 1)]
void main(uint gi : SV_GroupIndex) {
    uint n = records;
    if (has_count != 0u) {
        n = min(n, count_buf[0]);
    }
    if (gi < 16u) {
        firsts[gi] = 0u;
        ends[gi] = 0u;
    }
    GroupMemoryBarrierWithGroupSync();
    uint total = 0u;
    for (uint chunk = 0u; chunk < records; chunk += 64u) {
        uint r = chunk + gi;
        uint x = 0u;
        if (r < n) {
            uint at = r * stride_words;
            uint3 g = uint3(src_args[at], src_args[at + 1u], src_args[at + 2u]);
            if (g.x <= MOST && g.y != 0u && g.z != 0u) {
                x = g.x;
            }
        }
        sums[gi] = x;
        GroupMemoryBarrierWithGroupSync();
        [unroll] for (uint off = 1u; off < 64u; off <<= 1u) {
            uint add = gi >= off ? sums[gi - off] : 0u;
            GroupMemoryBarrierWithGroupSync();
            sums[gi] += add;
            GroupMemoryBarrierWithGroupSync();
        }
        uint start = total + sums[gi] - x;
        uint end = start + x;
        uint was;
        // The records wholly before each round, and those that begin
        // before it ends: both a run from the first record.
        if (r < n) {
            for (uint k = 0u; k < rounds; k++) {
                uint lo = k * per;
                if (end <= lo) {
                    InterlockedAdd(firsts[k], 1u, was);
                }
                if (start < lo + per) {
                    InterlockedAdd(ends[k], 1u, was);
                }
            }
        }
        GroupMemoryBarrierWithGroupSync();
        if (r < n) {
            for (uint k = 0u; k < rounds; k++) {
                uint lo = k * per;
                uint hi = lo + per;
                if (end > lo && start < hi) {
                    uint a = max(start, lo);
                    uint m = min(end, hi) - a;
                    uint j = k * records + r - firsts[k];
                    uint place = ((side0 + k) & 1u) * per + a - lo;
                    uint d = dispatch_at + j * 5u;
                    dst[d] = place;
                    dst[d + 1u] = a - start;
                    dst[d + 2u] = m;
                    dst[d + 3u] = 1u;
                    dst[d + 4u] = 1u;
                    uint w = draw_at + j * 4u;
                    dst[w] = vertices * m;
                    dst[w + 1u] = 1u;
                    dst[w + 2u] = vertices * place;
                    dst[w + 3u] = 0u;
                }
            }
        }
        total = min(total + sums[63], CAP);
        GroupMemoryBarrierWithGroupSync();
    }
    if (gi < rounds) {
        dst[gi] = ends[gi] - firsts[gi];
    }
}
"#;

/// Where an output the vertex program writes comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    /// Element n of the mesh program's vertex signature.
    Vertex(u32),
    /// Element n of its primitive signature.
    Primitive(u32),
    /// Nothing the mesh program writes: zeros.
    Zero,
}

/// The vertex program that draws what the translation of the console mesh
/// program `ms` (its container) stored, for a pipeline whose translated
/// pixel program is `ps` (its DXIL container; none: a pipeline without
/// one), and the scratch layout it reads. A direct dispatch's draw has
/// [`MeshLayout::vertices_per_group`] vertices an instance, one instance
/// for each group of a part of the dispatch, the part's groups from the
/// scratch buffer's start; an indirect execution's draws, one instance of
/// that many vertices a group, from the first vertex of the record's first
/// group place (the vertex number's whole groups add to the instance).
pub fn mesh_emu_vs(ms: &[u8], ps: Option<&[u8]>) -> Result<(Vec<u8>, MeshLayout), ShaderError> {
    let (vertices, prims, io) = console_outputs(ms)?;
    let layout = mesh_layout(vertices.len(), prims.len(), &io);
    let unsupported = |what| ShaderError::Unsupported { offset: 0, what };
    if io.topology != 2 {
        return Err(unsupported("an emulated mesh program not drawing triangles"));
    }
    let wanted = match ps {
        Some(ps) => {
            let ps = Container::parse(ps)?;
            let mut wanted = match ps.part(FourCC::ISG1) {
                Some(part) => super::signature(part.data)?,
                None => Vec::new(),
            };
            let modes = ps.part(FourCC::PSV0).and_then(|p| super::psv_interps(p.data, true));
            for e in &mut wanted {
                if let (Some(row), Some(modes)) = (e.row, &modes) {
                    e.interp = modes.get(&(true, row, e.col, 0)).copied().unwrap_or(0);
                }
            }
            wanted
        }
        None => Vec::new(),
    };
    let outputs = plan(&vertices, &prims, &wanted)?;
    Ok((build(layout, &outputs), layout))
}

/// A vertex shader's output's interpolation as `super::emit_program`
/// declares it when the console says none.
fn default_interp(e: &SigElement) -> u8 {
    match (e.kind, e.comp) {
        (3, _) => 4,
        (0 | 6 | 7, 9) => 2,
        (0, _) => 1,
        _ => 0,
    }
}

/// The vertex program's outputs and where each comes from: the pixel
/// program's inputs with a register that the stages before the rasterizer
/// write, register for register, then what the rasterizer needs that the
/// pixel program does not read (the position, clip and cull distances, the
/// render target and viewport index), in the rows after.
fn plan(
    vertices: &[SigElement],
    prims: &[SigElement],
    wanted: &[SigElement],
) -> Result<Vec<(SigElement, Source)>, ShaderError> {
    let same = |a: &SigElement, b: &SigElement| {
        a.index == b.index && if a.kind == 0 { b.kind == 0 && a.name.eq_ignore_ascii_case(&b.name) } else { a.kind == b.kind }
    };
    let find = |e: &SigElement| {
        if let Some(n) = vertices.iter().position(|v| same(v, e)) {
            Source::Vertex(n as u32)
        } else if let Some(n) = prims.iter().position(|p| same(p, e)) {
            Source::Primitive(n as u32)
        } else {
            Source::Zero
        }
    };
    let mut out: Vec<(SigElement, Source)> = Vec::new();
    for e in wanted {
        // Arbitrary values, the position, clip and cull distances, render
        // target and viewport index; the rest (primitive id, front face,
        // sample index, barycentrics, coverage) the rasterizer makes.
        if e.row.is_none() || !matches!(e.kind, 0 | 3 | 4 | 5 | 6 | 7) {
            continue;
        }
        let mut el = e.clone();
        if el.interp == 0 {
            el.interp = default_interp(&el);
        }
        el.usage = (1 << el.cols) - 1;
        out.push((el, find(e)));
    }
    let mut next = out.iter().filter_map(|(e, _)| e.row).max().map_or(0, |r| r + 1);
    let mut extra = |e: &SigElement, source: Source, out: &mut Vec<(SigElement, Source)>| {
        if out.iter().any(|(o, _)| same(o, e)) {
            return;
        }
        let mut el = e.clone();
        el.row = Some(next);
        el.col = 0;
        el.interp = default_interp(&el);
        el.usage = (1 << el.cols) - 1;
        next += 1;
        out.push((el, source));
    };
    for (n, v) in vertices.iter().enumerate() {
        if matches!(v.kind, 3..=7) {
            extra(v, Source::Vertex(n as u32), &mut out);
        }
    }
    for (n, p) in prims.iter().enumerate() {
        if matches!(p.kind, 4 | 5) {
            extra(p, Source::Primitive(n as u32), &mut out);
        }
    }
    match out.iter().find(|(e, _)| e.kind == 3) {
        Some((e, Source::Vertex(_))) if e.comp == 9 && e.cols == 4 => Ok(out),
        _ => Err(ShaderError::Unsupported { offset: 0, what: "an emulated mesh program without a four-component position" }),
    }
}

/// [`build`]'s bound on a corner's position components, as the bits of
/// their magnitude: 2^27. A world the size of a city in clip space stays
/// far below it.
const EXPLODED_BITS: u32 = 0x4d00_0000;

/// Whether emulated mesh draws leave out a triangle with an exploded
/// corner ([`build`]): `LARP_MESH_EMU_EXPLODED`, on unless `0`.
pub fn exploded_cull() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| super::lower::env_switch_on("LARP_MESH_EMU_EXPLODED"))
}

/// The vertex program of [`mesh_emu_vs`] with `outputs` planned.
fn build(layout: MeshLayout, outputs: &[(SigElement, Source)]) -> Vec<u8> {
    let element = |name: &str, kind: u8, row: u32| SigElement {
        name: name.into(),
        index: 0,
        kind,
        comp: 5,
        interp: 0,
        row: Some(row),
        col: 0,
        cols: 1,
        usage: 1,
        half: false,
    };
    let mut s = Shader::new(false);
    s.inputs = vec![element("SV_VertexID", 1, 0), element("SV_InstanceID", 2, 1)];
    s.outputs = outputs.iter().map(|(e, _)| e.clone()).collect();
    let b = s.entry;
    let input = |s: &mut Shader, id: u32| {
        let undef = s.m.undef(s.t.i32);
        let args = [s.m.i32(id), s.m.i32(0), s.m.i8(0), undef];
        s.op(b, "loadInput.i32", Attr::ReadNone, s.t.i32, 4, &args)
    };
    let vertex_id = input(&mut s, 0);
    let group = input(&mut s, 1);

    let slot = s.m.i32(super::mesh_scratch_slot());
    let (no, nonuniform) = (s.m.bool(false), s.m.bool(false));
    let h = s.op(b, "createHandleFromHeap", Attr::ReadNone, s.t.handle, 218, &[slot, no, nonuniform]);
    // (a raw buffer, writable: the compute program stores through it too)
    let h = s.annotate(b, h, 11 | 0x1000, 0);
    // Four dwords at byte `at`, as integers.
    let load = |s: &mut Shader, at: V| -> [V; 4] {
        let (undef, mask, align) = (s.m.undef(s.t.i32), s.m.i8(0b1111), s.m.i32(4));
        let r = s.op(b, "rawBufferLoad.f32", Attr::ReadOnly, s.t.res_ret, 139, &[h, at, undef, mask, align]);
        [0, 1, 2, 3].map(|c| {
            let f = s.m.extract(b, r, c);
            s.m.cast(b, Cast::Bitcast, f, s.t.i32)
        })
    };
    let k = |s: &mut Shader, v: u32| s.m.i32(v);

    // The group: the instance, after the whole groups the vertex number
    // passes (a direct draw has one group an instance, numbered from 0; an
    // indirect execution's draw, one instance whose first vertex is its
    // record's first group's). Its first byte, the primitive and the corner.
    let per = k(&mut s, layout.vertices_per_group().max(1));
    let past = s.m.bin(b, Bin::UDiv, vertex_id, per);
    let group = s.m.bin(b, Bin::Add, group, past);
    let skipped = s.m.bin(b, Bin::Mul, past, per);
    let vertex_id = s.m.bin(b, Bin::Sub, vertex_id, skipped);
    let bytes = k(&mut s, layout.group_bytes());
    let base = s.m.bin(b, Bin::Mul, group, bytes);
    let three = k(&mut s, 3);
    let primitive = s.m.bin(b, Bin::UDiv, vertex_id, three);
    let thrice = s.m.bin(b, Bin::Mul, primitive, three);
    let corner = s.m.bin(b, Bin::Sub, vertex_id, thrice);

    // The counts the group set, and the primitive's indices.
    let [count_v, count_p, _, _] = load(&mut s, base);
    let stride = k(&mut s, layout.primitive_stride());
    let first = k(&mut s, layout.primitives_at());
    let prim_off = s.m.bin(b, Bin::Mul, primitive, stride);
    let prim_at = s.m.bin(b, Bin::Add, base, prim_off);
    let prim_at = s.m.bin(b, Bin::Add, prim_at, first);
    let [i0, i1, i2, _] = load(&mut s, prim_at);
    // Culled: a primitive at or past the group's count, or one naming a
    // vertex at or past its vertex count (the program set no such vertex).
    // A vertex past the declared most is culled too: the group's places
    // end there, whatever count it set.
    let mut culled = s.m.cmp(b, pred::IUGE, primitive, count_p);
    let most = k(&mut s, layout.max_vertices);
    for i in [i0, i1, i2] {
        let past = s.m.cmp(b, pred::IUGE, i, count_v);
        culled = s.m.bin(b, Bin::Or, culled, past);
        let beyond = s.m.cmp(b, pred::IUGE, i, most);
        culled = s.m.bin(b, Bin::Or, culled, beyond);
    }
    let vstride = k(&mut s, layout.vertex_stride());
    let vfirst = k(&mut s, layout.vertices_at());
    // Exploded: a corner whose position is not finite or past 2^27 in a
    // component (the magnitude of its bits, so a NaN or an infinity is past
    // it too). That is garbage, not geometry: a vertex place the group did
    // not store this time (it holds what another program left there) or
    // data the title had not written yet. One such corner draws a triangle
    // across the whole target, each of its pixels shaded; on a Vega 64 a
    // draw of them ran past the display driver's timeout, every time in an
    // emulated mesh draw. Each corner reads all three positions, so the
    // three agree.
    if exploded_cull()
        && let Some(n) = outputs.iter().find_map(|(e, src)| match *src {
            Source::Vertex(n) if e.kind == 3 => Some(n),
            _ => None,
        })
    {
        let off = k(&mut s, 16 * n);
        let magnitude = k(&mut s, 0x7fff_ffff);
        let most = k(&mut s, EXPLODED_BITS);
        for i in [i0, i1, i2] {
            let at = s.m.bin(b, Bin::Mul, i, vstride);
            let at = s.m.bin(b, Bin::Add, base, at);
            let at = s.m.bin(b, Bin::Add, at, vfirst);
            let at = s.m.bin(b, Bin::Add, at, off);
            for c in load(&mut s, at) {
                let m = s.m.bin(b, Bin::And, c, magnitude);
                let past = s.m.cmp(b, pred::IUGT, m, most);
                culled = s.m.bin(b, Bin::Or, culled, past);
            }
        }
    }
    let (zero, one) = (k(&mut s, 0), k(&mut s, 1));
    let is_first = s.m.cmp(b, pred::EQ, corner, zero);
    let is_second = s.m.cmp(b, pred::EQ, corner, one);
    let index = s.m.select(b, is_second, i1, i2);
    let index = s.m.select(b, is_first, i0, index);
    let index = s.m.select(b, culled, zero, index);
    let vertex_off = s.m.bin(b, Bin::Mul, index, vstride);
    let vertex_at = s.m.bin(b, Bin::Add, base, vertex_off);
    let vertex_at = s.m.bin(b, Bin::Add, vertex_at, vfirst);
    let attr_at = k(&mut s, 16);
    let prim_attrs = s.m.bin(b, Bin::Add, prim_at, attr_at);

    for (id, (e, source)) in outputs.iter().enumerate() {
        let words = match *source {
            Source::Vertex(n) => {
                let off = k(&mut s, 16 * n);
                let at = s.m.bin(b, Bin::Add, vertex_at, off);
                load(&mut s, at)
            }
            Source::Primitive(n) => {
                let off = k(&mut s, 16 * n);
                let at = s.m.bin(b, Bin::Add, prim_attrs, off);
                load(&mut s, at)
            }
            Source::Zero => [zero; 4],
        };
        // A culled primitive's corners all go to one place outside the
        // view: no area, nothing drawn.
        let clipped = [0x4000_0000, 0x4000_0000, 0, 0x3f80_0000].map(|bits| s.m.i32(bits));
        for col in 0..e.cols {
            let mut x = words[usize::from(col)];
            if e.kind == 3 {
                x = s.m.select(b, culled, clipped[usize::from(col)], x);
            }
            let (name, x) = if e.comp == 9 {
                ("storeOutput.f32", s.m.cast(b, Cast::Bitcast, x, s.t.f32))
            } else {
                ("storeOutput.i32", x)
            };
            let args = [s.m.i32(id as u32), s.m.i32(0), s.m.i8(col), x];
            s.op(b, name, Attr::NoUnwind, s.t.void, 5, &args);
        }
    }
    s.m.terminate(b, Term::Ret);
    // (no declared raw buffer: the validator wants no `RAW_BUFFERS` flag)
    s.flags |= super::shader::flags::RESOURCE_HEAP;
    s.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn el(name: &str, kind: u8, row: u32, cols: u8) -> SigElement {
        SigElement {
            name: name.into(),
            index: 0,
            kind,
            comp: 9,
            interp: 0,
            row: Some(row),
            col: 0,
            cols,
            usage: (1 << cols) - 1,
            half: false,
        }
    }

    #[test]
    fn the_layout_keeps_each_group_on_its_own_lines() {
        let l = MeshLayout { vertex_elements: 3, primitive_elements: 1, max_vertices: 64, max_primitives: 126 };
        assert_eq!(l.vertex_stride(), 48);
        assert_eq!(l.primitive_stride(), 32);
        assert_eq!(l.vertices_at(), 16);
        assert_eq!(l.primitives_at(), 16 + 64 * 48);
        assert_eq!(l.group_bytes(), (16 + 64 * 48 + 126 * 32u32).next_multiple_of(256));
        assert_eq!(l.group_bytes() % 256, 0);
        assert_eq!(l.vertices_per_group(), 378);
    }

    #[test]
    fn the_pixel_inputs_come_first_register_for_register() {
        let vertices = [el("SV_Position", 3, 0, 4), el("TEXCOORD", 0, 1, 2), el("SV_ClipDistance", 6, 2, 1)];
        let prims = [el("PRIM_COLOR", 0, 0, 4), el("SV_RenderTargetArrayIndex", 4, 1, 1)];
        // The pixel program reads the position, the texture coordinate at
        // another row than the mesh program's, a per-primitive colour, its
        // front face (no register) and a value nobody writes.
        let mut texcoord = el("texcoord", 0, 3, 2);
        texcoord.interp = 3;
        let wanted = [
            el("SV_Position", 3, 0, 4),
            texcoord,
            el("PRIM_COLOR", 0, 4, 4),
            SigElement { row: None, ..el("SV_IsFrontFace", 13, 0, 1) },
            el("UNWRITTEN", 0, 5, 1),
        ];
        let out = plan(&vertices, &prims, &wanted).expect("planned");
        let rows: Vec<_> = out.iter().map(|(e, s)| (e.name.as_str(), e.row, *s)).collect();
        assert_eq!(
            rows,
            [
                ("SV_Position", Some(0), Source::Vertex(0)),
                ("texcoord", Some(3), Source::Vertex(1)),
                ("PRIM_COLOR", Some(4), Source::Primitive(0)),
                ("UNWRITTEN", Some(5), Source::Zero),
                ("SV_ClipDistance", Some(6), Source::Vertex(2)),
                ("SV_RenderTargetArrayIndex", Some(7), Source::Primitive(1)),
            ]
        );
        // The pixel program's interpolation stays; outputs it had none for get the vertex defaults.
        assert_eq!(out[1].0.interp, 3);
        assert_eq!(out[0].0.interp, 4);
        assert!(out.iter().all(|(e, _)| e.usage == (1 << e.cols) - 1));
    }

    #[test]
    fn a_pipeline_without_a_pixel_program_draws_the_position() {
        let vertices = [el("TEXCOORD", 0, 0, 2), el("SV_Position", 3, 1, 4)];
        let out = plan(&vertices, &[], &[]).expect("planned");
        assert_eq!(out.len(), 1);
        assert_eq!((out[0].0.kind, out[0].0.row, out[0].1), (3, Some(0), Source::Vertex(1)));
        assert!(plan(&[el("TEXCOORD", 0, 0, 2)], &[], &[]).is_err());
    }

    /// A console mesh program of one wave of 32: every lane exports a
    /// position, one parameter and a primitive (indices all 0).
    fn mesh_program() -> (crate::native::NativeProgram, Vec<SigElement>) {
        use crate::native::{HwStage, NativeProgram, StageIo, Usage, VsOutput};
        let words = [
            0x7E00_0280u32, // v_mov_b32 v0, 0
            0x7E02_02F2,    // v_mov_b32 v1, 1.0
            0xF800_08CF,    // exp pos0 v0, v0, v0, v1 done
            0x0100_0000,
            0xF800_020F, // exp param0 v1, v1, v1, v1
            0x0101_0101,
            0xF800_0941, // exp prim v0 done
            0x0000_0000,
            0xBF81_0000, // s_endpgm
        ];
        let native = NativeProgram {
            stage: HwStage::Ms,
            wave64: false,
            vgprs: 8,
            layout: Vec::new(),
            used: Vec::new(),
            io: StageIo::Ms(MeshIo {
                outputs: vec![VsOutput { usage: Usage::Generic, row: 1, param: 0, fp16: false, pack2: false }],
                clip_cntl: 0,
                threads: 32,
                max_vertices: 32,
                max_primitives: 32,
                topology: 2,
                lds_bytes: 0,
            }),
            code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
        };
        let mut position = el("SV_Position", 3, 0, 4);
        position.interp = 4;
        let mut texcoord = el("TEXCOORD", 0, 1, 4);
        texcoord.interp = 2;
        (native, vec![position, texcoord])
    }

    fn validate(dxil: &[u8]) {
        use super::super::validator::Validator;
        match Validator::load(Validator::default_path().as_deref()) {
            Ok(mut v) => v.validate(&mut dxil.to_vec()).expect("DXIL validation"),
            Err(e) if std::env::var_os("LARP_DXIL").is_some() => panic!("LARP_DXIL: {e}"),
            Err(_) => {}
        }
    }

    /// [`mesh_program`] translated with and without host mesh shaders.
    fn translations() -> (super::super::HostShader, super::super::HostShader) {
        use crate::{io, ir, resource, structure};
        let (native, outputs) = mesh_program();
        let osg1 = super::super::container::signature(&outputs, false);
        let c = Container {
            digest: [0; 16],
            version: (0, 0),
            size: 0,
            parts: vec![crate::dxbc::Part { fourcc: FourCC::OSG1, offset: 0, data: &osg1 }],
            raw: &[],
        };
        let p = ir::build(&native.code, native.wave64, native.vgprs).expect("IR");
        let st = structure::structure(&p).expect("structure");
        let res = resource::track(&p, &native.layout, native.stage, Some(&st)).expect("resources");
        let io = io::raise(&p, &native).expect("IO");
        let emit = |mesh: bool| {
            crate::with_translation_setting(&super::super::lower::TEST_MESH_SHADERS, Some(mesh), || {
                super::super::emit(&c, &native, &p, &st, &io, &res).expect("emit")
            })
        };
        (emit(true), emit(false))
    }

    /// The vertex program [`mesh_program`]'s pipeline gets for a pixel
    /// program that reads all it writes.
    fn vertex_program() -> Vec<u8> {
        let (native, outputs) = mesh_program();
        let crate::native::StageIo::Ms(ms) = &native.io else { unreachable!() };
        let layout = mesh_layout(outputs.len(), 0, ms);
        build(layout, &plan(&outputs, &[], &outputs).expect("planned"))
    }

    #[test]
    fn a_mesh_program_lowers_as_a_compute_program_without_host_mesh_shaders() {
        let (native_ms, emulated) = translations();
        let kind = |dxil: &[u8]| {
            let c = Container::parse(dxil).expect("a container");
            let code = c.part(FourCC::DXIL).expect("code").data;
            u32::from_le_bytes(code[..4].try_into().unwrap()) >> 16
        };
        assert_eq!(kind(&native_ms.dxil), 13);
        assert_eq!(kind(&emulated.dxil), 5);
        let parsed = Container::parse(&emulated.dxil).expect("a container");
        assert!(parsed.part(FourCC::PSG1).is_none());
        let outputs = super::super::signature(parsed.part(FourCC::OSG1).expect("outputs").data).expect("signature");
        assert!(outputs.is_empty());
        // Both words an indirect execution's records set, the program's
        // group read or not; the mesh program asks for neither.
        let asks = |s: &super::super::HostShader, code| {
            s.user_data.iter().any(|u| u.root == crate::RootType::Other(code))
        };
        for code in [super::super::shader::USER_MESH_SCRATCH_BASE, super::super::shader::USER_GROUP_BASE] {
            assert!(asks(&emulated, code), "{code:#x}");
            assert!(!asks(&native_ms, code), "{code:#x}");
        }
        validate(&emulated.dxil);
        validate(&vertex_program());
    }

    /// The compute half and the vertex program with a pixel stage, made on
    /// the host device (WARP with `LARP_WARP=1`; none: nothing to check).
    #[cfg(feature = "host")]
    #[test]
    fn the_emulated_pipelines_are_made_on_a_host() {
        use windows::Win32::Graphics::Direct3D12::D3D12_SHADER_VISIBILITY_PIXEL;
        let host = match super::super::host::Host::new() {
            Ok(host) => host,
            Err(e) if std::env::var_os("LARP_WARP").is_some() => panic!("LARP_WARP: {e}"),
            Err(_) => return,
        };
        let (_, emulated) = translations();
        host.compute_pipeline(&emulated).expect("the compute half");
        let vs = vertex_program();
        let ps = super::super::quad_mask_ps(&vs).expect("a pixel stage");
        let root = host.root_signature_for(&[(&ps, D3D12_SHADER_VISIBILITY_PIXEL)]).expect("a root signature");
        host.pipeline_with(&root, &vs, &ps.dxil).expect("the graphics half");
    }

    #[test]
    fn the_output_ops_become_stores_at_the_groups_place() {
        use super::super::shader::{Mesh, MeshEmu};
        let layout = MeshLayout { vertex_elements: 2, primitive_elements: 1, max_vertices: 64, max_primitives: 32 };
        let mut s = Shader::new(false);
        s.threads = Some([64, 1, 1]);
        s.mesh = Some(Mesh { max_vertices: 64, max_primitives: 32, topology: 2 });
        s.mesh_emu = Some(MeshEmu::new(layout));
        let b = s.entry;
        let void = s.t.void;
        let lane = s.op(b, "flattenedThreadIdInGroup.i32", Attr::ReadNone, s.t.i32, 96, &[]);
        let (v, p) = (s.m.i32(64), s.m.i32(32));
        s.op(b, "setMeshOutputCounts", Attr::NoUnwind, void, 168, &[v, p]);
        let z = s.m.i32(0);
        s.op(b, "emitIndices", Attr::NoUnwind, void, 169, &[lane, z, z, z]);
        let x = s.m.f32(0x3f80_0000);
        let args = [s.m.i32(1), s.m.i32(0), s.m.i8(2), x, lane];
        s.op(b, "storeVertexOutput.f32", Attr::NoUnwind, void, 171, &args);
        let args = [s.m.i32(0), s.m.i32(0), s.m.i8(1), z, lane];
        s.op(b, "storePrimitiveOutput.i32", Attr::NoUnwind, void, 172, &args);
        for name in ["dx.op.setMeshOutputCounts", "dx.op.emitIndices", "dx.op.storeVertexOutput", "dx.op.storePrimitiveOutput"] {
            assert!(s.m.calls_to(name).is_empty(), "{name} left");
        }
        // One handle, one group read, four stores.
        assert_eq!(s.m.calls_to("dx.op.createHandleFromHeap").len(), 1);
        assert_eq!(s.m.calls_to("dx.op.groupId").len(), 1);
        let stores = [s.m.calls_to("dx.op.rawBufferStore.i32"), s.m.calls_to("dx.op.rawBufferStore.f32")].concat();
        assert_eq!(stores.len(), 4);
        // Masks: the two counts, the three indices and a pad, one component each.
        let masks: Vec<i64> = stores.iter().map(|a| s.m.int_value(a[8]).expect("a constant mask")).collect();
        let mut sorted = masks.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, [1, 1, 3, 15]);
    }

    #[test]
    fn a_corner_past_two_to_the_27th_or_not_finite_is_exploded() {
        let layout = MeshLayout { vertex_elements: 2, primitive_elements: 1, max_vertices: 64, max_primitives: 64 };
        let vertices = [el("SV_Position", 3, 0, 4), el("TEXCOORD", 0, 1, 2)];
        let prims = [el("PRIM", 0, 0, 1)];
        let wanted = [el("SV_Position", 3, 0, 4), el("TEXCOORD", 0, 1, 2), el("PRIM", 0, 2, 1)];
        let out = plan(&vertices, &prims, &wanted).expect("planned");
        let dxil = build(layout, &out);
        let c = Container::parse(&dxil).expect("a container");
        assert!(c.part(FourCC::DXIL).is_some());
        // On unless `LARP_MESH_EMU_EXPLODED=0`.
        assert!(exploded_cull() || std::env::var_os("LARP_MESH_EMU_EXPLODED").is_some());
        // 2^27 as float bits.
        assert_eq!(f32::from_bits(EXPLODED_BITS), 134_217_728.0);
        // Past it: NaN, infinity and 2^28 (by magnitude, either sign); not 2^27 itself.
        let past = |f: f32| f.to_bits() & 0x7fff_ffff > EXPLODED_BITS;
        assert!(past(f32::NAN) && past(f32::INFINITY) && past(-f32::INFINITY) && past(2.0f32.powi(28)) && past(-2.0f32.powi(28)));
        assert!(!past(2.0f32.powi(27)) && !past(-1.0e7) && !past(0.0) && !past(-0.0) && !past(1.0e-30));
    }

    #[test]
    fn the_vertex_program_is_a_vertex_container() {
        let layout = MeshLayout { vertex_elements: 2, primitive_elements: 1, max_vertices: 64, max_primitives: 64 };
        let vertices = [el("SV_Position", 3, 0, 4), el("TEXCOORD", 0, 1, 2)];
        let prims = [el("PRIM", 0, 0, 1)];
        let wanted = [el("SV_Position", 3, 0, 4), el("TEXCOORD", 0, 1, 2), el("PRIM", 0, 2, 1)];
        let out = plan(&vertices, &prims, &wanted).expect("planned");
        let dxil = build(layout, &out);
        let c = Container::parse(&dxil).expect("a container");
        let osg1 = super::super::signature(c.part(FourCC::OSG1).expect("outputs").data).expect("signature");
        assert_eq!(osg1.len(), 3);
        let isg1 = super::super::signature(c.part(FourCC::ISG1).expect("inputs").data).expect("signature");
        assert_eq!(isg1.iter().map(|e| e.kind).collect::<Vec<_>>(), [1, 2]);
        let program = c.part(FourCC::DXIL).expect("code").data;
        // Program kind 1 (vertex), shader model 6.6.
        assert_eq!(u32::from_le_bytes(program[..4].try_into().unwrap()), 1 << 16 | 0x66);
        assert!(c.part(FourCC::PSG1).is_none());
    }

    /// One conversion's case: the title's records (x, y, z; a fourth word
    /// of padding each), its count, the groups a round holds, the vertices
    /// a group and the rounds.
    struct Case {
        records: Vec<[u32; 3]>,
        count: Option<u32>,
        per: u32,
        vertices: u32,
        rounds: u32,
        side0: u32,
    }

    /// Where a case's conversion writes, in words: as the host lays it out.
    fn places(c: &Case) -> (u32, u32, usize) {
        let n = c.records.len() as u32;
        let dispatch_at = c.rounds.next_multiple_of(4);
        let draw_at = dispatch_at + c.rounds * n * MESH_EMU_DISPATCH_WORDS;
        (dispatch_at, draw_at, (draw_at + c.rounds * n * MESH_EMU_DRAW_WORDS) as usize)
    }

    fn source(c: &Case) -> Vec<u32> {
        c.records.iter().flat_map(|r| [r[0], r[1], r[2], 0xdead_beef]).collect()
    }

    /// [`MESH_EMU_CONVERT`] on the CPU, step for step (64 lanes, a chunk at
    /// a time); unwritten words are `u32::MAX`.
    fn convert_model(c: &Case) -> Vec<u32> {
        let (dispatch_at, draw_at, words) = places(c);
        let src = source(c);
        let (records, stride) = (c.records.len() as u32, 4);
        let mut dst = vec![u32::MAX; words];
        let n = c.count.map_or(records, |k| records.min(k));
        let (mut firsts, mut ends) = ([0u32; 16], [0u32; 16]);
        let mut total = 0u32;
        let mut chunk = 0;
        while chunk < records {
            let x: Vec<u32> = (0..64)
                .map(|gi| {
                    let r = chunk + gi;
                    if r >= n {
                        return 0;
                    }
                    let at = (r * stride) as usize;
                    let g = [src[at], src[at + 1], src[at + 2]];
                    if g[0] <= 65_535 && g[1] != 0 && g[2] != 0 { g[0] } else { 0 }
                })
                .collect();
            let mut sums = x.clone();
            for gi in 1..64 {
                sums[gi] += sums[gi - 1];
            }
            let span = |gi: usize| {
                let start = total + sums[gi] - x[gi];
                (start, start + x[gi])
            };
            for gi in 0..64 {
                if chunk + gi as u32 >= n {
                    continue;
                }
                let (start, end) = span(gi);
                for k in 0..c.rounds {
                    let lo = k * c.per;
                    firsts[k as usize] += u32::from(end <= lo);
                    ends[k as usize] += u32::from(start < lo + c.per);
                }
            }
            for gi in 0..64 {
                let r = chunk + gi as u32;
                if r >= n {
                    continue;
                }
                let (start, end) = span(gi);
                for k in 0..c.rounds {
                    let (lo, hi) = (k * c.per, (k + 1) * c.per);
                    if end > lo && start < hi {
                        let a = start.max(lo);
                        let m = end.min(hi) - a;
                        let j = k * records + r - firsts[k as usize];
                        let place = ((c.side0 + k) & 1) * c.per + a - lo;
                        let d = (dispatch_at + j * MESH_EMU_DISPATCH_WORDS) as usize;
                        dst[d..d + 5].copy_from_slice(&[place, a - start, m, 1, 1]);
                        let w = (draw_at + j * MESH_EMU_DRAW_WORDS) as usize;
                        dst[w..w + 4].copy_from_slice(&[c.vertices * m, 1, c.vertices * place, 0]);
                    }
                }
            }
            total = (total + sums[63]).min(1 << 30);
            chunk += 64;
        }
        for k in 0..c.rounds as usize {
            dst[k] = ends[k] - firsts[k];
        }
        dst
    }

    /// Round k's records as the conversion wrote them: (dispatch, draw).
    fn rounds_of(c: &Case, dst: &[u32]) -> Vec<Vec<([u32; 5], [u32; 4])>> {
        let (dispatch_at, draw_at, _) = places(c);
        let records = c.records.len() as u32;
        (0..c.rounds)
            .map(|k| {
                (0..dst[k as usize])
                    .map(|j| {
                        let i = k * records + j;
                        let d = (dispatch_at + i * MESH_EMU_DISPATCH_WORDS) as usize;
                        let w = (draw_at + i * MESH_EMU_DRAW_WORDS) as usize;
                        (dst[d..d + 5].try_into().unwrap(), dst[w..w + 4].try_into().unwrap())
                    })
                    .collect()
            })
            .collect()
    }

    /// What the emulation must make of a case: every group of every record
    /// the title counts drawn once, in title order, while the rounds hold
    /// them; each round's places apart, within the round's side of the
    /// buffer (the sides in turn), and its draw on its dispatch's places.
    fn check(c: &Case, dst: &[u32]) {
        let n = c.count.map_or(c.records.len(), |k| c.records.len().min(k as usize));
        let groups: Vec<u32> = c
            .records
            .iter()
            .enumerate()
            .map(|(r, g)| if r < n && g[0] <= 65_535 && g[1] != 0 && g[2] != 0 { g[0] } else { 0 })
            .collect();
        let starts: Vec<u32> = groups.iter().scan(0, |t, &x| Some(std::mem::replace(t, *t + x))).collect();
        let held = c.rounds * c.per;
        let mut drawn: Vec<Vec<u32>> = groups.iter().map(|&x| vec![0; x as usize]).collect();
        for (k, round) in rounds_of(c, dst).into_iter().enumerate() {
            let lo = k as u32 * c.per;
            let side = ((c.side0 + k as u32) & 1) * c.per;
            let mut next = side;
            let mut last = 0;
            for (dispatch, draw) in round {
                let [place, before, m, y, z] = dispatch;
                assert_eq!((y, z), (1, 1));
                assert_eq!(draw, [c.vertices * m, 1, c.vertices * place, 0]);
                if m == 0 {
                    continue;
                }
                // In order, apart, within the round's side.
                assert_eq!(place, next, "round {k}: places one after another");
                next = place + m;
                assert!(next <= side + c.per);
                let at = lo + place - side;
                let r = starts.iter().rposition(|&s| s <= at).expect("a record");
                let r = (r..groups.len()).find(|&r| groups[r] > before && starts[r] + before == at).expect("its record");
                assert!(r >= last, "title order");
                last = r;
                for g in before..before + m {
                    drawn[r][g as usize] += 1;
                }
            }
        }
        for (r, d) in drawn.iter().enumerate() {
            for (g, &times) in d.iter().enumerate() {
                let want = u32::from(starts[r] + (g as u32) < held);
                assert_eq!(times, want, "record {r} group {g}");
            }
        }
    }

    fn cases() -> Vec<Case> {
        let mut seed = 0x2545_f491_u32;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        let mut out = vec![
            Case { records: vec![[7, 1, 1]], count: None, per: 100, vertices: 384, rounds: 4, side0: 0 },
            // One spans the rounds, one is past the count.
            Case {
                records: vec![[3, 1, 1], [250, 1, 1], [5, 1, 1]],
                count: Some(2),
                per: 100,
                vertices: 6,
                rounds: 2,
                side0: 1,
            },
            // Unfilled slots, no groups in y, empty ones.
            Case {
                records: vec![[u32::MAX, u32::MAX, u32::MAX], [4, 0, 1], [0, 1, 1], [9, 1, 1], [0, 1, 1]],
                count: None,
                per: 9,
                vertices: 3,
                rounds: 3,
                side0: 0,
            },
            // Nothing counted.
            Case { records: vec![[5, 1, 1]; 3], count: Some(0), per: 10, vertices: 3, rounds: 4, side0: 1 },
        ];
        for _ in 0..24 {
            let len = 1 + next() % 300;
            let records = (0..len).map(|_| [if next() % 7 == 0 { 0 } else { next() % 90 }, 1, 1]).collect();
            let count = (next() % 3 == 0).then(|| next() % (len + 20));
            out.push(Case {
                records,
                count,
                per: 1 + next() % 2000,
                vertices: 3 * (1 + next() % 128),
                rounds: 1 + next() % 16,
                side0: next() & 1,
            });
        }
        out
    }

    #[test]
    fn an_indirect_executions_groups_are_drawn_once_in_order_while_the_rounds_hold_them() {
        for c in cases() {
            check(&c, &convert_model(&c));
        }
    }

    /// The conversion compiled by the system's compiler and run on the host
    /// device (WARP with `LARP_WARP=1`; none: nothing to check), word for
    /// word as on the CPU.
    #[cfg(feature = "host")]
    #[test]
    fn the_conversion_runs_on_a_host_as_on_the_cpu() {
        let host = match super::super::host::Host::new() {
            Ok(host) => host,
            Err(e) if std::env::var_os("LARP_WARP").is_some() => panic!("LARP_WARP: {e}"),
            Err(_) => return,
        };
        let run = gpu::Run::new(&host.device);
        for c in cases().iter().take(12) {
            let got = run.convert(c);
            let want = convert_model(c);
            assert_eq!(&got[..c.rounds as usize], &want[..c.rounds as usize], "counts");
            assert_eq!(rounds_of(c, &got), rounds_of(c, &want));
            check(c, &got);
        }
    }

    #[cfg(feature = "host")]
    mod gpu {
        use std::mem::ManuallyDrop;

        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
        use windows::Win32::Graphics::Direct3D::ID3DBlob;
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::*;
        use windows::core::{Interface, s};

        use super::{Case, places, source};
        use crate::emit::MESH_EMU_CONVERT;

        pub(super) struct Run<'a> {
            device: &'a ID3D12Device,
            root: ID3D12RootSignature,
            pso: ID3D12PipelineState,
            queue: ID3D12CommandQueue,
        }

        fn bytes(blob: &ID3DBlob) -> &[u8] {
            // SAFETY: the blob's own bytes, borrowed with it.
            unsafe { std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize()) }
        }

        fn view(kind: D3D12_ROOT_PARAMETER_TYPE, register: u32) -> D3D12_ROOT_PARAMETER {
            D3D12_ROOT_PARAMETER {
                ParameterType: kind,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Descriptor: D3D12_ROOT_DESCRIPTOR { ShaderRegister: register, RegisterSpace: 0 },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            }
        }

        impl<'a> Run<'a> {
            pub(super) fn new(device: &'a ID3D12Device) -> Self {
                // SAFETY: plain D3D12 calls with descriptions and out
                // pointers that live through them.
                unsafe {
                    let (mut code, mut errors): (Option<ID3DBlob>, Option<ID3DBlob>) = (None, None);
                    let compiled = D3DCompile(
                        MESH_EMU_CONVERT.as_ptr().cast(),
                        MESH_EMU_CONVERT.len(),
                        s!("mesh conversion"),
                        None,
                        None,
                        s!("main"),
                        s!("cs_5_1"),
                        0,
                        0,
                        &mut code,
                        Some(&mut errors),
                    );
                    if let Err(e) = compiled {
                        let text = errors.as_ref().map(|b| String::from_utf8_lossy(bytes(b)).into_owned());
                        panic!("the conversion did not compile: {e}: {}", text.unwrap_or_default());
                    }
                    let code = code.expect("code");
                    let params = [
                        D3D12_ROOT_PARAMETER {
                            ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                            Anonymous: D3D12_ROOT_PARAMETER_0 {
                                Constants: D3D12_ROOT_CONSTANTS { ShaderRegister: 0, RegisterSpace: 0, Num32BitValues: 9 },
                            },
                            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
                        },
                        view(D3D12_ROOT_PARAMETER_TYPE_SRV, 0),
                        view(D3D12_ROOT_PARAMETER_TYPE_SRV, 1),
                        view(D3D12_ROOT_PARAMETER_TYPE_UAV, 0),
                    ];
                    let desc = D3D12_ROOT_SIGNATURE_DESC {
                        NumParameters: params.len() as u32,
                        pParameters: params.as_ptr(),
                        ..Default::default()
                    };
                    let mut blob: Option<ID3DBlob> = None;
                    D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None)
                        .expect("a root signature");
                    let root: ID3D12RootSignature =
                        device.CreateRootSignature(0, bytes(blob.as_ref().expect("blob"))).expect("a root signature");
                    let code = bytes(&code);
                    let pso: ID3D12PipelineState = device
                        .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                            pRootSignature: std::mem::transmute_copy(&root),
                            CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                            ..Default::default()
                        })
                        .expect("the conversion's pipeline");
                    let queue: ID3D12CommandQueue = device
                        .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                            Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                            ..Default::default()
                        })
                        .expect("a queue");
                    Run { device, root, pso, queue }
                }
            }

            fn buffer(&self, heap: D3D12_HEAP_TYPE, len: u64, state: D3D12_RESOURCE_STATES) -> ID3D12Resource {
                let flags = if heap == D3D12_HEAP_TYPE_DEFAULT {
                    D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS
                } else {
                    D3D12_RESOURCE_FLAG_NONE
                };
                let desc = D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                    Width: len.max(256),
                    Height: 1,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    Flags: flags,
                    ..Default::default()
                };
                let mut made: Option<ID3D12Resource> = None;
                // SAFETY: descriptions that live through the call.
                unsafe {
                    self.device
                        .CreateCommittedResource(
                            &D3D12_HEAP_PROPERTIES { Type: heap, ..Default::default() },
                            D3D12_HEAP_FLAG_NONE,
                            &desc,
                            state,
                            None,
                            &mut made,
                        )
                        .expect("a buffer");
                }
                made.expect("a buffer")
            }

            fn upload(&self, words: &[u32]) -> ID3D12Resource {
                let b = self.buffer(D3D12_HEAP_TYPE_UPLOAD, (words.len() * 4) as u64, D3D12_RESOURCE_STATE_GENERIC_READ);
                // SAFETY: an upload buffer at least as long, mapped while written.
                unsafe {
                    let mut at = std::ptr::null_mut();
                    b.Map(0, None, Some(&mut at)).expect("mapped");
                    std::ptr::copy_nonoverlapping(words.as_ptr(), at.cast::<u32>(), words.len());
                    b.Unmap(0, None);
                }
                b
            }

            /// The words the conversion writes for `c`.
            pub(super) fn convert(&self, c: &Case) -> Vec<u32> {
                let (dispatch_at, draw_at, words) = places(c);
                let src = self.upload(&source(c));
                let count = self.upload(&[c.count.unwrap_or(0)]);
                let len = (words * 4) as u64;
                let dst = self.buffer(D3D12_HEAP_TYPE_DEFAULT, len, D3D12_RESOURCE_STATE_COMMON);
                let back = self.buffer(D3D12_HEAP_TYPE_READBACK, len, D3D12_RESOURCE_STATE_COPY_DEST);
                let constants = [
                    4,
                    c.records.len() as u32,
                    u32::from(c.count.is_some()),
                    c.per,
                    c.vertices,
                    c.rounds,
                    dispatch_at,
                    draw_at,
                    c.side0,
                ];
                // SAFETY: an open list of our own; every buffer lives
                // until the queue has finished with it (waited below).
                unsafe {
                    let allocator: ID3D12CommandAllocator =
                        self.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).expect("an allocator");
                    let list: ID3D12GraphicsCommandList = self
                        .device
                        .CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, &self.pso)
                        .expect("a list");
                    list.SetComputeRootSignature(&self.root);
                    list.SetComputeRoot32BitConstants(0, constants.len() as u32, constants.as_ptr().cast(), 0);
                    list.SetComputeRootShaderResourceView(1, src.GetGPUVirtualAddress());
                    list.SetComputeRootShaderResourceView(2, count.GetGPUVirtualAddress());
                    list.SetComputeRootUnorderedAccessView(3, dst.GetGPUVirtualAddress());
                    list.Dispatch(1, 1, 1);
                    let barrier = D3D12_RESOURCE_BARRIER {
                        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
                        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
                        Anonymous: D3D12_RESOURCE_BARRIER_0 {
                            Transition: ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                                pResource: ManuallyDrop::new(Some(dst.clone())),
                                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                                StateBefore: D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                                StateAfter: D3D12_RESOURCE_STATE_COPY_SOURCE,
                            }),
                        },
                    };
                    list.ResourceBarrier(std::slice::from_ref(&barrier));
                    // (the barrier's reference to the buffer, given back)
                    let transition = ManuallyDrop::into_inner(barrier.Anonymous.Transition);
                    drop(ManuallyDrop::into_inner(transition.pResource));
                    list.CopyBufferRegion(&back, 0, &dst, 0, len);
                    list.Close().expect("closed");
                    let lists = [Some(list.cast::<ID3D12CommandList>().expect("a list"))];
                    self.queue.ExecuteCommandLists(&lists);
                    let fence: ID3D12Fence = self.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).expect("a fence");
                    self.queue.Signal(&fence, 1).expect("signalled");
                    // (no event: waits here until the fence reaches 1)
                    fence.SetEventOnCompletion(1, HANDLE::default()).expect("finished");
                    let mut at = std::ptr::null_mut();
                    back.Map(0, None, Some(&mut at)).expect("mapped");
                    let got = std::slice::from_raw_parts(at.cast::<u32>(), words).to_vec();
                    back.Unmap(0, None);
                    got
                }
            }
        }
    }
}
