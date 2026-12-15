//! Console wave32 compute programs on a host of 64-lane waves only (AMD GCN: Vega):
//! [`super::split_waves`].

use super::{HostShader, lower};
use crate::native::{
    ComputeIo, HwStage, NativeProgram, ResourceType, RootParam, RootType, StageIo, UsedResource,
};
use crate::{ShaderError, io, ir, resource, structure};

const S_ENDPGM: u32 = 0xBF81_0000;

/// SMEM `s_load_dwordx4 s[dst:dst+3], s[base:base+1], 0`.
const fn s_load_dwordx4(dst: u32, base: u32) -> [u32; 2] {
    [0x3D << 26 | 0x02 << 18 | dst << 6 | base >> 1, 125 << 25]
}

/// SOP1 `s_mov_b32 sdst, src0`.
const fn s_mov_b32(sdst: u32, src0: u32) -> u32 {
    0xBE80_0000 | sdst << 16 | 0x03 << 8 | src0
}

/// VOP1 `op vdst, src0` (`src0`: 0..105 an SGPR, 256.. a VGPR).
const fn vop1(op: u32, vdst: u32, src0: u32) -> u32 {
    0x7E00_0000 | vdst << 17 | op << 9 | src0
}

/// MUBUF `buffer_store_dword v<vdata>, off, s[srsrc:srsrc+3], 0`.
const fn buffer_store_dword(vdata: u32, srsrc: u32) -> [u32; 2] {
    [
        0x38 << 26 | 0x1C << 18,
        0x80 << 24 | (srsrc >> 2 & 0x1F) << 16 | vdata << 8,
    ]
}

/// `v_readlane_b32 s7, v0, s0` then `v_mov_b32 v1, s7`: every lane stores the thread number
/// of the lane of its console wave that the root constant names.
const LANE_AT: [u32; 3] = [0xD760_0007, 0x100, vop1(0x01, 1, 7)];

/// A console wave32 compute program of `threads` threads (root constants in `s0..s3`, a
/// raw buffer's table in `s4`), then `body`, then `v1` stored; on a host that runs waves of
/// 64 and, with `wave64_only`, no others.
fn translated(body: &[u32], threads: u32, wave64_only: bool) -> Result<HostShader, ShaderError> {
    let mut words = vec![s_mov_b32(5, 0x80)];
    words.extend_from_slice(&s_load_dwordx4(8, 4));
    words.extend_from_slice(body);
    words.extend_from_slice(&buffer_store_dword(1, 8));
    words.push(S_ENDPGM);
    let native = NativeProgram {
        stage: HwStage::Cs,
        wave64: false,
        vgprs: 16,
        layout: vec![
            RootParam {
                root: RootType::Constants,
                table_offset_dwords: 0,
                sgprs: 4,
                base_register: 0,
                user_data: 0,
                slot: 0,
            },
            RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 4,
                slot: 1,
            },
        ],
        used: vec![UsedResource {
            kind: ResourceType::Uav,
            root: RootType::Table,
            table_offset_dwords: 0,
            lower_bound: 0,
            stride: 0,
            dwords: 4,
            user_data: 4,
            slot: 1,
        }],
        io: StageIo::Cs(ComputeIo {
            rsrc2: 5 << 1,
            threads: [threads, 1, 1],
        }),
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    };
    let was32 = lower::TEST_HOST_WAVE32.replace(Some(false));
    let was64 = lower::TEST_HOST_WAVE64_ONLY.replace(Some(wave64_only));
    let r = (|| {
        let p = ir::build(&native.code, native.wave64, native.vgprs)?;
        let st = structure::structure(&p)?;
        let res = resource::track(&p, &native.layout, native.stage, Some(&st))?;
        let io = io::raise(&p, &native)?;
        let c = crate::dxbc::Container {
            digest: [0; 16],
            version: (0, 0),
            size: 0,
            parts: Vec::new(),
            raw: &[],
        };
        super::emit(&c, &native, &p, &st, &io, &res)
    })();
    lower::TEST_HOST_WAVE32.set(was32);
    lower::TEST_HOST_WAVE64_ONLY.set(was64);
    r
}

/// The wave size a translation's `PSV0` part declares (`MinimumExpectedWaveLaneCount`,
/// `MaximumExpectedWaveLaneCount`).
fn declared_waves(shader: &HostShader) -> (u32, u32) {
    let c = crate::dxbc::Container::parse(&shader.dxil).expect("a container");
    let psv = c.part(crate::dxbc::FourCC::PSV0).expect("a PSV0 part").data;
    let at = |o: usize| u32::from_le_bytes(psv[4 + o..8 + o].try_into().unwrap());
    (at(16), at(20))
}

/// The DXIL operations (`dx.op.*`) a translation calls.
fn ops(shader: &HostShader) -> Vec<String> {
    let mut names: Vec<String> = lower::int_image_load_tests::dxil_names(&shader.dxil)
        .into_iter()
        .filter(|n| n.starts_with("dx.op."))
        .collect();
    names.sort();
    names.dedup();
    names
}

#[test]
fn a_wave32_lane_read_declares_wave32_where_the_host_runs_it() {
    let s = translated(&LANE_AT, 64, false).expect("translates");
    assert_eq!(declared_waves(&s), (32, 32));
}

#[test]
fn a_wave32_lane_read_runs_in_halves_of_64_lane_waves_on_gcn() {
    for threads in [32, 64, 128] {
        let s = translated(&LANE_AT, threads, true).expect("translates");
        assert_eq!(declared_waves(&s), (64, 64), "{threads} threads");
        let ops = ops(&s);
        // the lane of the reader's half: the host lane `n & 31 | lane & 32`
        assert!(
            ops.iter().any(|o| o.starts_with("dx.op.waveReadLaneAt")),
            "{ops:?}"
        );
        assert!(ops.iter().any(|o| o == "dx.op.waveGetLaneIndex"), "{ops:?}");
    }
}
