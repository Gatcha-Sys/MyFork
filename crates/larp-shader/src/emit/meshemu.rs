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
/// one), and the scratch layout it reads. The host draws
/// [`MeshLayout::vertices_per_group`] vertices an instance, one instance
/// for each group of a part of the dispatch, the part's groups from the
/// scratch buffer's start.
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

    // The group's first byte, the primitive and the corner.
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
    let mut culled = s.m.cmp(b, pred::IUGE, primitive, count_p);
    for i in [i0, i1, i2] {
        let past = s.m.cmp(b, pred::IUGE, i, count_v);
        culled = s.m.bin(b, Bin::Or, culled, past);
    }
    let (zero, one) = (k(&mut s, 0), k(&mut s, 1));
    let is_first = s.m.cmp(b, pred::EQ, corner, zero);
    let is_second = s.m.cmp(b, pred::EQ, corner, one);
    let index = s.m.select(b, is_second, i1, i2);
    let index = s.m.select(b, is_first, i0, index);
    let index = s.m.select(b, culled, zero, index);
    let vstride = k(&mut s, layout.vertex_stride());
    let vfirst = k(&mut s, layout.vertices_at());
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
    s.flags |= super::shader::flags::RESOURCE_HEAP | super::shader::flags::RAW_BUFFERS;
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
}
