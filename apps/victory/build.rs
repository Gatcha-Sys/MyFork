use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    // The D3D12 Agility SDK exports (src/agility.rs): D3D12 finds them on
    // the executable. Only the MSVC linker takes /EXPORT on a binary.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKVersion,DATA");
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKPath,DATA");
    }

    compile_shader_replacements();
}

/// Compiles any `shaders/replace/<16hex>.<compute|vertex|pixel|mesh>.hlsl`
/// hand-written shader replacements into `<CARGO_TARGET_DIR>/shader-replace/`
/// using `dxc.exe` (adapted from `larp`'s `apps/larp/build.rs`, GPL-3).
fn compile_shader_replacements() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let src_dir = manifest_dir
        .parent()
        .and_then(Path::parent)
        .unwrap_or(&manifest_dir)
        .join("shaders")
        .join("replace");
    println!("cargo:rerun-if-changed={}", src_dir.display());
    println!("cargo:rerun-if-env-changed=DXC");
    if !src_dir.is_dir() {
        return;
    }

    let mut sources: Vec<PathBuf> = std::fs::read_dir(&src_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    sources.sort();

    for p in &sources {
        if matches!(p.extension().and_then(|e| e.to_str()), Some("hlsl" | "hlsli")) {
            println!("cargo:rerun-if-changed={}", p.display());
        }
    }

    let hlsl_files: Vec<PathBuf> = sources
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "hlsl"))
        .collect();
    if hlsl_files.is_empty() {
        return;
    }

    let dxc = find_dxc().unwrap_or_else(|| {
        panic!(
            "shaders/replace has {} .hlsl file(s) but dxc.exe was not found (set DXC=<path>)",
            hlsl_files.len()
        )
    });
    let has_dxil_dll = dxc.parent().is_some_and(|d| d.join("dxil.dll").is_file());

    // OUT_DIR is `<target>/<profile>/build/<pkg>-<hash>/out` -> 4 parents up is `<target>`.
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let target_dir = out_dir
        .ancestors()
        .nth(4)
        .unwrap_or(&out_dir)
        .join("shader-replace");
    std::fs::create_dir_all(&target_dir).expect("create target shader-replace directory");

    for src in hlsl_files {
        let name = src.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        let Some(stem) = name.strip_suffix(".hlsl") else {
            continue;
        };
        let Some((hash, stage)) = stem.split_once('.') else {
            panic!("shaders/replace/{name}: expected <16hex>.<compute|vertex|pixel|mesh>.hlsl");
        };
        if hash.len() != 16 || !hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            panic!("shaders/replace/{name}: hash must be 16 lower-case hex digits");
        }
        let target = match stage {
            "compute" => "cs_6_6",
            "vertex" => "vs_6_6",
            "pixel" => "ps_6_6",
            "mesh" => "ms_6_6",
            _ => panic!("shaders/replace/{name}: unsupported stage {stage}"),
        };
        let dst = target_dir.join(format!("{stem}.dxil"));
        if let (Ok(sm), Ok(dm)) = (
            std::fs::metadata(&src).and_then(|m| m.modified()),
            std::fs::metadata(&dst).and_then(|m| m.modified()),
        ) && dm >= sm
        {
            continue;
        }
        let mut cmd = Command::new(&dxc);
        cmd.args([
            "-T",
            target,
            "-E",
            "main",
            "-HV",
            "2021",
            "-O3",
            "-Qstrip_debug",
            "-Qstrip_reflect",
            "-I",
        ])
        .arg(&src_dir);
        if !has_dxil_dll {
            cmd.arg("-Vd");
        }
        let out = cmd
            .arg("-Fo")
            .arg(&dst)
            .arg(&src)
            .output()
            .unwrap_or_else(|e| panic!("failed to run {}: {e}", dxc.display()));
        if !out.status.success() {
            panic!(
                "dxc failed on {}:\n{}\n{}",
                src.display(),
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }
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
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(rd) = std::fs::read_dir(kits) {
        let mut candidates: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path().join("x64").join("dxc.exe"))
            .filter(|p| p.is_file())
            .collect();
        candidates.sort();
        if let Some(last) = candidates.pop() {
            return Some(last);
        }
    }
    if Command::new("dxc.exe").arg("--version").output().is_ok() {
        return Some(PathBuf::from("dxc.exe"));
    }
    None
}
