//! Runtime hand-written HLSL shader replacement (`shader-replace/` folder).
//!
//! Adapted from `larp` / `larp-gtx-edition` (`crates/larp-gpu/src/shader_replace.rs`,
//! GPL-3) for `victory-gpu`'s `HostShader` binding ABI and live-togglable
//! `HostPipeline` PSO swap.
//!
//! ## Activation (default OFF, `VICTORY_AB`-compatible)
//! - `VICTORY_AB=<sec>,VICTORY_SHADER_REPLACE` (diagnostics builds): toggles
//!   between the original translated PSO and the replacement PSO on every draw
//!   with zero recompilation or hitch.
//! - `@shader_replace=0|1` in `VICTORY_SKIP_FILE` (`skip.txt`): live toggle.
//! - `VICTORY_SHADER_REPLACE=1` (or `<folder>`): enable from startup, optionally
//!   naming a custom folder of compiled `<16hex>.<stage>.dxil` files.
//!
//! ## Binding contract
//! Each replacement container must:
//! - be named `<16 lower-case hex digits>.<compute|vertex|pixel|mesh>.dxil`;
//! - parse as a valid DXBC container whose `DXIL` program matches the filename stage;
//! - carry no `RTS0` root signature part (the host builds one from the translation);
//! - declare only `PSV0` register bindings that are a subset of the translation's
//!   `HostShader` interface:
//!   - `b0, space0` (user data root constants, if `user_data_dwords() > 0`)
//!   - `b<slot>, space1` (`root_cbvs`)
//!   - `t<slot>, space1` (`root_srvs`, raw `ByteAddressBuffer`, incl. `t255` `SLOT_STRIDES` / `t254` `SLOT_MEMORY`)
//!   - `u<slot>, space1` (`root_uavs`, raw `RWByteAddressBuffer`, incl. `u253` `SLOT_FAULTS` / `u251` `SLOT_WAVE_SCRATCH`)
//!   - `s<n>, space0` (`static_samplers[n]`)
//!   - SM 6.6 `ResourceDescriptorHeap[]` and `SamplerDescriptorHeap[]` (directly indexed).

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use victory_shader::emit::{HostShader, ROOT_CBV_SPACE, SAMPLER_SPACE, USER_DATA_SPACE};
use victory_shader::{Container, DxilProgram, FourCC, ShaderKind};

use crate::switch::{LiveFlag, env_override, live_override};

const STAGES: [(&str, ShaderKind); 4] = [
    ("vertex", ShaderKind::Vertex),
    ("pixel", ShaderKind::Pixel),
    ("compute", ShaderKind::Compute),
    ("mesh", ShaderKind::Mesh),
];

/// One `PSV0` resource binding record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Binding {
    /// PSV resource type: 1 sampler, 2 CBV, 4 raw SRV, 7 raw UAV, etc.
    kind: u32,
    space: u32,
    lower: u32,
    upper: u32,
}

impl fmt::Display for Binding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let letter = match self.kind {
            1 => "s",
            2 => "b",
            3 | 4 | 5 => "t",
            6 | 7 | 8 => "u",
            _ => "?",
        };
        let detail = match self.kind {
            1 => "sampler",
            2 => "CBV",
            3 => "typed SRV",
            4 => "raw SRV",
            5 => "structured SRV",
            6 => "typed UAV",
            7 => "raw UAV",
            8 => "structured UAV",
            _ => "unknown resource",
        };
        if self.lower == self.upper {
            write!(f, "{letter}{} space{} ({detail})", self.lower, self.space)
        } else {
            write!(
                f,
                "{letter}{}..{} space{} ({detail})",
                self.lower, self.upper, self.space
            )
        }
    }
}

struct File {
    path: PathBuf,
    bytes: Vec<u8>,
    digest_set: bool,
    bindings: Vec<Binding>,
}

static FOLDER: OnceLock<HashMap<(String, &'static str), File>> = OnceLock::new();
static READY: AtomicU64 = AtomicU64::new(0);
static REFUSED: AtomicU64 = AtomicU64::new(0);

/// Whether `VICTORY_SHADER_REPLACE` is active right now.
///
/// Precedence: `VICTORY_AB` > `@shader_replace=0|1` > `VICTORY_SHADER_REPLACE` > ON.
#[inline(always)]
pub(crate) fn on() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(ab) = crate::ab::pick("VICTORY_SHADER_REPLACE") {
        return ab;
    }
    if let Some(live) = live_override(LiveFlag::ShaderReplace) {
        return live;
    }
    static ENV: OnceLock<bool> = OnceLock::new();
    // Default ON since 12-07 (RX 580 still-camera A/B: 7.3 -> 8.4 fps, GPU -20 ms/frame, same picture).
    *ENV.get_or_init(|| env_override("VICTORY_SHADER_REPLACE").unwrap_or(true))
}

/// Optional explicit folder path from `VICTORY_SHADER_REPLACE` when set to
/// something other than a boolean toggle (`0`/`1`/`on`/`off`/`true`/`false`).
fn env_folder() -> Option<PathBuf> {
    let val = std::env::var_os("VICTORY_SHADER_REPLACE")?;
    let s = val.to_string_lossy();
    let t = s.trim();
    if t.is_empty()
        || matches!(
            t.to_ascii_lowercase().as_str(),
            "0" | "1" | "on" | "off" | "true" | "false"
        )
    {
        return None;
    }
    Some(PathBuf::from(val))
}

/// Searches for the `shader-replace` directory beside or above the executable.
fn find_folder() -> Option<PathBuf> {
    if let Some(dir) = env_folder() {
        return Some(dir);
    }
    let exe = std::env::current_exe().ok()?;
    let at = exe.parent()?;
    let candidates = [
        Some(at),
        at.parent(),
        at.parent().and_then(Path::parent),
    ];
    candidates
        .into_iter()
        .flatten()
        .map(|d| d.join("shader-replace"))
        .find(|d| d.is_dir())
}

fn folder() -> &'static HashMap<(String, &'static str), File> {
    FOLDER.get_or_init(|| {
        let Some(dir) = find_folder() else {
            tracing::debug!("shader replacements: no shader-replace folder found");
            return HashMap::new();
        };
        read_dir(&dir)
    })
}

fn read_dir(dir: &Path) -> HashMap<(String, &'static str), File> {
    let mut files = HashMap::new();
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            tracing::warn!(folder = %dir.display(), error = %e, "shader replacements: folder unreadable");
            return files;
        }
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|ext| ext == "dxil"))
        .collect();
    paths.sort();
    let mut refused = 0u64;
    for path in paths {
        match load(&path) {
            Ok((key, file)) => {
                files.insert(key, file);
            }
            Err(why) => {
                refused += 1;
                tracing::warn!(
                    file = %path.display(),
                    "shader replacement refused: {why}; the translation is used"
                );
            }
        }
    }
    if refused > 0 {
        REFUSED.fetch_add(refused, Relaxed);
    }
    if !files.is_empty() || refused > 0 {
        tracing::info!(
            folder = %dir.display(),
            usable = files.len(),
            refused,
            active = on(),
            "shader replacements: folder read"
        );
    }
    files
}

/// Parses `<16 lower-case hex digits>.<stage><suffix>`.
fn key(name: &str, suffix: &str) -> Option<(String, &'static str, ShaderKind)> {
    name.strip_suffix(suffix)
        .and_then(|stem| stem.split_once('.'))
        .filter(|(hash, _)| {
            hash.len() == 16
                && hash
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        })
        .and_then(|(hash, stage)| {
            STAGES
                .iter()
                .find(|s| s.0 == stage)
                .map(|s| (hash.to_owned(), s.0, s.1))
        })
}

fn load(path: &Path) -> Result<((String, &'static str), File), String> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let Some((hash, stage, kind)) = key(name, ".dxil") else {
        return Err(
            "not named <16 lower-case hex digits>.<vertex|pixel|compute|mesh>.dxil".to_owned(),
        );
    };
    let bytes = std::fs::read(path).map_err(|e| format!("unreadable: {e}"))?;
    let file = parse_container(path.to_owned(), bytes, stage, kind)?;
    Ok(((hash, stage), file))
}

fn parse_container(
    path: PathBuf,
    mut bytes: Vec<u8>,
    stage: &'static str,
    kind: ShaderKind,
) -> Result<File, String> {
    let c = Container::parse(&bytes).map_err(|e| format!("container does not parse ({e})"))?;
    let declared_size = bytes
        .get(0x18..0x1c)
        .map(|b| u32::from_le_bytes(b.try_into().expect("4 bytes")) as usize)
        .ok_or_else(|| "container header truncated".to_owned())?;
    if declared_size != bytes.len() {
        return Err(format!("{} bytes, container header says {declared_size}", bytes.len()));
    }
    let part = c
        .part(FourCC::DXIL)
        .ok_or_else(|| "container without a DXIL part".to_owned())?;
    let program =
        DxilProgram::parse(part.data).map_err(|e| format!("DXIL part does not parse: {e}"))?;
    if program.kind != kind {
        return Err(format!("a {:?} program, named {stage}", program.kind));
    }
    if c.part(FourCC::RTS0).is_some() {
        return Err(
            "it has a root signature of its own (RTS0); the host's is made from the translation"
                .to_owned(),
        );
    }
    let bindings = parse_psv0_bindings(&c)?;
    let digest = victory_shader::emit::container_digest(&bytes);
    let digest_set = bytes[4..20] != digest;
    if digest_set {
        bytes[4..20].copy_from_slice(&digest);
    }
    Ok(File {
        path,
        bytes,
        digest_set,
        bindings,
    })
}

/// Parses resource binding records from the `PSV0` container part.
fn parse_psv0_bindings(c: &Container<'_>) -> Result<Vec<Binding>, String> {
    let psv = c
        .part(FourCC::PSV0)
        .ok_or_else(|| "no PSV0 part: its bindings cannot be checked".to_owned())?
        .data;
    let word = |at: usize| {
        psv.get(at..at + 4)
            .map(|b| u32::from_le_bytes(b.try_into().expect("4 bytes")))
            .ok_or_else(|| "PSV0 part cut short".to_owned())
    };
    let info = word(0)? as usize;
    let count = word(4 + info)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let stride = word(8 + info)? as usize;
    if stride < 16 {
        return Err(format!("PSV0 resource records of {stride} bytes"));
    }
    (0..count)
        .map(|i| {
            let at = 12 + info + i * stride;
            Ok(Binding {
                kind: word(at)?,
                space: word(at + 4)?,
                lower: word(at + 8)?,
                upper: word(at + 12)?,
            })
        })
        .collect()
}

/// Whether our host root signature for `host` declares register `register` of
/// binding `b`'s kind (`pipeline::host::add_stage_bindings`).
fn declared(host: &HostShader, b: &Binding, register: u32) -> bool {
    let root = |slots: &[u8]| {
        b.space == ROOT_CBV_SPACE && u8::try_from(register).is_ok_and(|r| slots.contains(&r))
    };
    match b.kind {
        // CBV: b0 space0 (user data) or root CBVs in space1.
        2 => {
            (b.space == USER_DATA_SPACE && register == 0 && host.user_data_dwords() > 0)
                || root(&host.root_cbvs)
        }
        // Raw SRV (ByteAddressBuffer): root SRVs in space1 (incl. t255 SLOT_STRIDES, t254 SLOT_MEMORY).
        4 => root(&host.root_srvs),
        // Raw UAV (RWByteAddressBuffer): root UAVs in space1 (incl. u253 SLOT_FAULTS, u251 SLOT_WAVE_SCRATCH).
        7 => root(&host.root_uavs),
        // Static immediate sampler: s<n> space0.
        1 => b.space == SAMPLER_SPACE && (register as usize) < host.static_samplers.len(),
        _ => false,
    }
}

fn validate_bindings(host: &HostShader, bindings: &[Binding]) -> Result<(), Binding> {
    for &b in bindings {
        let unbounded = b.upper < b.lower || b.upper - b.lower >= 256;
        if unbounded || (b.lower..=b.upper).any(|r| !declared(host, &b, r)) {
            return Err(b);
        }
    }
    Ok(())
}

/// Formats `host`'s declared binding interface for diagnostics and shader authoring.
pub(crate) fn interface(host: &HostShader) -> String {
    let slots = |s: &[u8]| s.iter().map(u8::to_string).collect::<Vec<_>>().join(",");
    let user = host
        .user_data
        .iter()
        .map(|u| format!("{}:{}/{:?}/{}", u.index, u.slot, u.root, u.dword))
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "user_data b0 space0 {} dwords [{}]; root_cbvs b space1 [{}]; raw_srvs t space1 [{}]; raw_uavs u space1 [{}]; static_samplers s0..s{} space0",
        host.user_data_dwords(),
        user,
        slots(&host.root_cbvs),
        slots(&host.root_srvs),
        slots(&host.root_uavs),
        host.static_samplers.len() as i64 - 1,
    )
}

/// Looks up and validates a replacement DXIL container for `(hash, stage)`
/// against `host`'s binding interface.
///
/// The bundled GPU9/GPU10 compute replacements bake literal `2^21 - 1` clamps
/// and `2^21` raw twin offsets from the uncapped AMD layout; refuse them on a
/// capped NVIDIA heap so the host falls back to the guarded translator output
/// (guard by Taliban, extended to all 17 bundled compute replacements).
fn bundled_nvidia_layout_compatible(hash: &str, stage: &str, nvidia: bool, limit: u32, raw: u32) -> bool {
    let bundled = stage == "compute"
        && matches!(
            hash,
            "22f4971293b8fdcc"
                | "2dc364df5d3278b8"
                | "34fb51b8a0312e82"
                | "577248728544d74b"
                | "6697dff15287e544"
                | "776d835da5ffa646"
                | "7c1419b5888b6d38"
                | "87df99711607dd60"
                | "8bbcbda6008eaa37"
                | "8cb27ccf2d50c606"
                | "8f9eb68d0c6dd5cf"
                | "940c2635dc1312f4"
                | "982f3cccd5c04294"
                | "a1f6cdf8874960a9"
                | "be6ce5d849d51127"
                | "c7feccae4e01e454"
                | "e71c92f2a86c8760"
                | "39f0e9aeb156a61c"
                | "5cf00dc39042edaf"
                | "a3d1a26ad0c8c2cd"
                | "f22a76fcb967ee59"
        );
    !nvidia || !bundled || (limit == (1 << 21) - 1 && raw == 1 << 21)
}

/// The bundled replacements were lifted from the RX 580's wave64 translations
/// (`lane = flat & 63`, no `WaveSize`), so a GPU whose smallest wave is 32 lanes
/// (RDNA, NVIDIA) can run them as wave32 and break them (12-08: RX 5600 XT
/// striped picture). Such GPUs keep the translated shaders, which the emitter
/// lowers to wave32. `min_wave == 0` (not queried yet) is allowed.
/// `VICTORY_SHADER_REPLACE_ANY_WAVE=1` restores the old behaviour.
fn wave64_host_ok(min_wave: u32) -> bool {
    static ANY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let any = *ANY.get_or_init(|| env_override("VICTORY_SHADER_REPLACE_ANY_WAVE").unwrap_or(false));
    any || min_wave == 0 || min_wave >= 64
}

/// Returns the validated DXIL bytes ready for `CreateComputePipelineState` /
/// `CreateGraphicsPipelineState` under the exact same host root signature.
pub(crate) fn lookup(hash: &str, stage: &'static str, host: &HostShader) -> Option<&'static [u8]> {
    let files = folder();
    if files.is_empty() {
        return None;
    }
    let file = files.get(&(hash.to_owned(), stage))?;
    if !wave64_host_ok(victory_shader::emit::host_min_wave()) {
        REFUSED.fetch_add(1, Relaxed);
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            tracing::warn!(
                min_wave = victory_shader::emit::host_min_wave(),
                "hand-written shaders refused: they were made from wave64 translations and this GPU can run \
                 waves of 32 (RDNA / NVIDIA); the translated shaders are used (VICTORY_SHADER_REPLACE_ANY_WAVE=1 forces them)"
            );
        });
        return None;
    }
    if !bundled_nvidia_layout_compatible(
        hash,
        stage,
        crate::host::is_nvidia_adapter(),
        victory_shader::emit::view_heap_limit(),
        victory_shader::emit::raw_views(),
    ) {
        REFUSED.fetch_add(1, Relaxed);
        tracing::warn!(
            hash,
            stage,
            "NVIDIA replacement refused: incompatible bundled heap layout; using translated shader"
        );
        return None;
    }
    if let Err(b) = validate_bindings(host, &file.bindings) {
        REFUSED.fetch_add(1, Relaxed);
        tracing::warn!(
            hash,
            stage,
            file = %file.path.display(),
            "shader replacement refused: it binds {b}, which the host does not declare for this program (declares: {}); the translation is used",
            interface(host)
        );
        return None;
    }
    READY.fetch_add(1, Relaxed);
    tracing::info!(
        hash,
        stage,
        file = %file.path.display(),
        size = file.bytes.len(),
        blake3 = %&blake3::hash(&file.bytes).to_hex()[..16],
        digest = if file.digest_set { "set" } else { "kept" },
        interface = %interface(host),
        "shader replacement validated and ready"
    );
    Some(&file.bytes)
}

/// `(validated_ready, refused)` replacement counts since startup.
#[allow(dead_code)]
pub(crate) fn counts() -> [u64; 2] {
    [READY.load(Relaxed), REFUSED.load(Relaxed)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use victory_shader::emit::{SLOT_STRIDES, StaticSampler, UserData};
    use victory_shader::{HwStage, RootType};

    #[test]
    fn nvidia_bundled_layout_guard_v2() {
        for hash in [
            "22f4971293b8fdcc",
            "2dc364df5d3278b8",
            "34fb51b8a0312e82",
            "577248728544d74b",
            "6697dff15287e544",
            "776d835da5ffa646",
            "7c1419b5888b6d38",
            "87df99711607dd60",
            "8bbcbda6008eaa37",
            "8cb27ccf2d50c606",
            "8f9eb68d0c6dd5cf",
            "940c2635dc1312f4",
            "982f3cccd5c04294",
            "a1f6cdf8874960a9",
            "be6ce5d849d51127",
            "c7feccae4e01e454",
            "e71c92f2a86c8760",
        ] {
            assert!(!bundled_nvidia_layout_compatible(hash, "compute", true, 999_999, 0));
            assert!(bundled_nvidia_layout_compatible(hash, "compute", false, 999_999, 0));
            assert!(bundled_nvidia_layout_compatible(hash, "compute", true, (1 << 21) - 1, 1 << 21));
        }
        assert!(bundled_nvidia_layout_compatible("0000000000000000", "pixel", true, 999_999, 0));
    }

    fn sample_host() -> HostShader {
        HostShader {
            stage: HwStage::Cs,
            dxil: Vec::new(),
            user_data: vec![
                UserData {
                    index: 0,
                    slot: 0,
                    root: RootType::Constants,
                    dword: 0,
                },
                UserData {
                    index: 1,
                    slot: 1,
                    root: RootType::Table,
                    dword: 0,
                },
            ],
            samplers: vec![[0; 4]],
            static_samplers: vec![StaticSampler::from_words([0; 4])],
            root_cbvs: vec![2],
            root_srvs: vec![3, SLOT_STRIDES],
            root_uavs: vec![4],
            root_indexed_views: Vec::new(),
            mesh_emulation: None,
        }
    }

    #[test]
    fn key_parser_accepts_valid_and_rejects_bad_names() {
        assert_eq!(
            key("87df99711607dd60.compute.dxil", ".dxil"),
            Some(("87df99711607dd60".into(), "compute", ShaderKind::Compute))
        );
        assert_eq!(
            key("0123456789abcdef.pixel.dxil", ".dxil"),
            Some(("0123456789abcdef".into(), "pixel", ShaderKind::Pixel))
        );
        // Upper-case hex rejected
        assert_eq!(key("87DF99711607DD60.compute.dxil", ".dxil"), None);
        // Wrong length
        assert_eq!(key("87df9971.compute.dxil", ".dxil"), None);
        // Unknown stage
        assert_eq!(key("87df99711607dd60.geometry.dxil", ".dxil"), None);
    }

    #[test]
    fn binding_subset_validation_accepts_declared_and_rejects_extra() {
        let host = sample_host();
        let ok = vec![
            Binding { kind: 2, space: USER_DATA_SPACE, lower: 0, upper: 0 },
            Binding { kind: 2, space: ROOT_CBV_SPACE, lower: 2, upper: 2 },
            Binding { kind: 4, space: ROOT_CBV_SPACE, lower: 3, upper: 3 },
            Binding { kind: 4, space: ROOT_CBV_SPACE, lower: u32::from(SLOT_STRIDES), upper: u32::from(SLOT_STRIDES) },
            Binding { kind: 7, space: ROOT_CBV_SPACE, lower: 4, upper: 4 },
            Binding { kind: 1, space: SAMPLER_SPACE, lower: 0, upper: 0 },
        ];
        assert!(validate_bindings(&host, &ok).is_ok());

        // Undeclared root CBV
        let bad_cbv = vec![Binding { kind: 2, space: ROOT_CBV_SPACE, lower: 9, upper: 9 }];
        assert!(validate_bindings(&host, &bad_cbv).is_err());

        // Typed SRV (kind 3) is never declared as a root view
        let bad_typed = vec![Binding { kind: 3, space: ROOT_CBV_SPACE, lower: 3, upper: 3 }];
        assert!(validate_bindings(&host, &bad_typed).is_err());

        // Sampler out of bounds
        let bad_sampler = vec![Binding { kind: 1, space: SAMPLER_SPACE, lower: 1, upper: 1 }];
        assert!(validate_bindings(&host, &bad_sampler).is_err());

        // Unbounded range
        let bad_range = vec![Binding { kind: 4, space: ROOT_CBV_SPACE, lower: 3, upper: u32::MAX }];
        assert!(validate_bindings(&host, &bad_range).is_err());
    }

    fn find_dxc() -> Option<PathBuf> {
        if let Some(p) = std::env::var_os("DXC") {
            let pb = PathBuf::from(p);
            if pb.is_file() {
                return Some(pb);
            }
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let devtools = PathBuf::from(local).join("RpfViewer").join("devtools");
            if let Ok(rd) = std::fs::read_dir(&devtools) {
                let mut candidates: Vec<PathBuf> = rd
                    .flatten()
                    .map(|e| e.path().join("bin").join("x64").join("dxc.exe"))
                    .filter(|p| p.is_file())
                    .collect();
                candidates.sort();
                if let Some(last) = candidates.pop() {
                    return Some(last);
                }
            }
        }
        None
    }

    #[test]
    fn dxc_compiled_compute_container_parses_validates_and_fixes_digest() {
        let Some(dxc) = find_dxc() else {
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("test.hlsl");
        let out = dir.path().join("87df99711607dd60.compute.dxil");
        std::fs::write(
            &src,
            r#"
cbuffer UserData : register(b0, space0) { uint ud[2]; };
ByteAddressBuffer strides : register(t255, space1);
RWByteAddressBuffer dst : register(u4, space1);
[numthreads(64, 1, 1)]
void main(uint3 tid : SV_DispatchThreadID) {
    uint s = strides.Load(0);
    dst.Store(tid.x * 4, ud[0] + s);
}
"#,
        )
        .unwrap();
        let status = std::process::Command::new(&dxc)
            .args(["-T", "cs_6_6", "-E", "main", "-HV", "2021", "-O3", "-Vd", "-Qstrip_reflect"])
            .arg("-Fo")
            .arg(&out)
            .arg(&src)
            .status()
            .expect("spawn dxc");
        assert!(status.success(), "dxc failed");

        let raw = std::fs::read(&out).unwrap();
        // With -Vd, DXC leaves the digest zeroed; parse_container must fix it.
        assert_eq!(&raw[4..20], &[0u8; 16]);
        let file = parse_container(out.clone(), raw, "compute", ShaderKind::Compute).unwrap();
        assert!(file.digest_set);
        assert_eq!(
            &file.bytes[4..20],
            &victory_shader::emit::container_digest(&file.bytes)
        );
        let host = sample_host();
        assert!(validate_bindings(&host, &file.bindings).is_ok());

        // Stage mismatch must be refused.
        let raw2 = std::fs::read(&out).unwrap();
        assert!(parse_container(out, raw2, "pixel", ShaderKind::Pixel).is_err());

        // Missing u4 in HostShader must be refused.
        let mut no_u4 = host;
        no_u4.root_uavs.clear();
        assert!(validate_bindings(&no_u4, &file.bindings).is_err());
    }
}
