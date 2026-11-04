#[path = "../source2rust-mm/builder/mod.rs"]
mod builder;

use builder::BuildResult;
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("SDK extension build failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> BuildResult<()> {
    let directory = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("CARGO_MANIFEST_DIR is not set")?);
    let root = directory
        .parent()
        .and_then(Path::parent)
        .ok_or("extension is outside the workspace")?;
    let platform = match env::var("TARGET")?.as_str() {
        "x86_64-pc-windows-msvc" => "windows",
        "x86_64-unknown-linux-gnu" => "linux",
        target => return Err(format!("unsupported SDK target {target}").into()),
    };
    println!("cargo::rerun-if-changed={}", root.join("crates/source2rust-sys/native").display());
    let preparing = env::var_os("SOURCE2RUST_PREPARE_SDK").as_deref() == Some(std::ffi::OsStr::new("1"));
    println!("cargo::rerun-if-env-changed=SOURCE2RUST_PLUGIN_BINDINGS");
    let plugin = env::var_os("SOURCE2RUST_PLUGIN_BINDINGS").map(PathBuf::from);
    let sys = root.join("crates/source2rust-sys");
    let project = plugin.as_deref().unwrap_or(&sys);
    let directory = if plugin.is_some() { project.join("generated") } else { sys.clone() };
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?);
    let report = if preparing {
        None
    } else {
        Some(validate_sdk_bindings(root, project, &directory, platform)?)
    };
    let uses_header = |name: &str| report.as_ref().is_none_or(|r| r["binding_inputs"].get(name).is_some());
    let builtin_adapters = uses_header("adapters.hpp");
    let generated = out.join("generated");
    fs::create_dir_all(&generated)?;
    let include = if plugin.is_some() {
        let bindings = directory.join(format!("native/generated/{platform}.inc"));
        println!("cargo::rerun-if-changed={}", bindings.display());
        fs::copy(bindings, generated.join("plugin-bindings.inc"))?;
        "plugin-bindings.inc".to_owned()
    } else {
        format!("generated/{platform}.inc")
    };
    fs::write(
        generated.join("sdk_bindings.hpp"),
        format!(
            "#pragma once\n#define S2R_BINDINGS_INCLUDE {include:?}\nconstexpr bool kBuiltinAdapters = {builtin_adapters};\nconstexpr bool kGeneratedListeners = {};\n",
            uses_header("callbacks.hpp")
        ),
    )?;
    if platform == "windows" {
        let key = "CXXFLAGS_x86_64-pc-windows-msvc";
        let mut flags = env::var_os(key).unwrap_or_default();
        flags.push(" /bigobj");
        // The build script is still single-threaded; cc has not started its workers.
        unsafe { env::set_var(key, flags) };
    }
    let mut sources = vec![
        sys.join("native/bridge.cpp"),
        root.join("external/s2sdk/tier0_perproject/bitbuf.cpp"),
    ];
    if builtin_adapters {
        sources.push(sys.join("native/network_observer.cpp"));
    }
    let protobuf_inputs = report
        .as_ref()
        .map(|r| {
            serde_json::from_value(r["protobuf_inputs"].clone())
                .map_err(|_| "SDK bindings have no valid protobuf input hashes; regenerate bindings with cargo sdk")
        })
        .transpose()?;
    builder::run(Some(&sources), protobuf_inputs.as_ref())?;
    if preparing {
        return Ok(());
    }
    if plugin.is_some() {
        let manifest = directory.join("extension.json");
        println!("cargo::rerun-if-changed={}", manifest.display());
        fs::copy(manifest, out.join("extension.json"))?;
    } else {
        let manifest = serde_json::json!({
            "name": "sdk", "interfaces": ["S2RSdkApi001", "S2RSdkDiagnostics001"], "dependencies": [],
        });
        fs::write(out.join("extension.json"), serde_json::to_vec_pretty(&manifest)?)?;
    }
    Ok(())
}

fn validate_relative(value: &str) -> BuildResult<()> {
    let path = Path::new(value);
    if value.is_empty() || path.is_absolute() || path.components().any(|p| matches!(p, std::path::Component::ParentDir)) {
        return Err(format!("invalid binding input path: {value}").into());
    }
    Ok(())
}

fn validate_sdk_bindings(root: &Path, project: &Path, directory: &Path, platform: &str) -> BuildResult<serde_json::Value> {
    let report_path = directory.join(format!("coverage/{platform}.json"));
    let config_path = project.join("bindings.json");
    println!("cargo:rerun-if-changed={}", report_path.display());
    println!("cargo:rerun-if-changed={}", config_path.display());
    let report: serde_json::Value = serde_json::from_slice(&fs::read(report_path)?)?;
    if report["operation_contracts"]
        .as_object()
        .is_none_or(|operations| operations.is_empty())
    {
        return Err("SDK coverage has no operation contracts; regenerate bindings".into());
    }
    let hash = |path: &Path| -> BuildResult<String> {
        Ok(format!(
            "{:x}",
            Sha256::digest(fs::read_to_string(path)?.replace("\r\n", "\n").as_bytes())
        ))
    };
    if report["config_hash"].as_str() != Some(&hash(&config_path)?) {
        return Err(format!("s2sdk bindings for {platform} are stale; regenerate them with cargo sdk").into());
    }
    let inputs = report["sdk_inputs"]
        .as_object()
        .filter(|inputs| !inputs.is_empty())
        .ok_or("SDK bindings have no input hashes; regenerate them with cargo sdk")?;
    for (relative, expected) in inputs {
        validate_relative(relative)?;
        if expected.as_str() != Some(&hash(&root.join("external/s2sdk").join(relative))?) {
            return Err(format!("s2sdk header {relative} changed; regenerate {platform} bindings with cargo sdk").into());
        }
    }
    let inputs = report["binding_inputs"]
        .as_object()
        .filter(|inputs| inputs.contains_key("safety-exclusions.json"))
        .ok_or("SDK bindings predate the shared safety exclusions; regenerate them with cargo sdk")?;
    for (relative, expected) in inputs {
        validate_relative(relative)?;
        let path = root.join("crates/source2rust-sys/native").join(relative);
        println!("cargo:rerun-if-changed={}", path.display());
        if expected.as_str() != Some(&hash(&path)?) {
            return Err(format!("SDK binding input {relative} changed; regenerate {platform} bindings with cargo sdk").into());
        }
    }
    Ok(report)
}
