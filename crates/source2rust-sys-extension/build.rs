#[path = "builder/bindings.rs"]
mod bindings;
#[path = "builder/libraries.rs"]
mod libraries;

#[path = "../source2rust-mm/builder/mod.rs"]
mod builder;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use builder::BuildResult;

fn main() {
    if let Err(error) = run() {
        eprintln!("SDK extension build failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> BuildResult<()> {
    if !cfg!(feature = "cs2") {
        return Err("select exactly one game feature; currently supported: cs2".into());
    }

    let game = "cs2";

    let crate_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("CARGO_MANIFEST_DIR is not set")?);
    let root = crate_dir
        .parent()
        .and_then(Path::parent)
        .ok_or("extension is outside the workspace")?;

    let platform = match env::var("TARGET")?.as_str() {
        "x86_64-pc-windows-msvc" => "windows",
        "x86_64-unknown-linux-gnu" => "linux",
        target => return Err(format!("unsupported SDK target {target}").into()),
    };

    println!("cargo::rerun-if-changed={}", root.join("crates/source2rust-sys/native").display());
    println!("cargo::rerun-if-env-changed=SOURCE2RUST_PLUGIN_BINDINGS");

    let plugin = env::var_os("SOURCE2RUST_PLUGIN_BINDINGS").map(PathBuf::from);
    let sys = root.join("crates/source2rust-sys");
    let project = plugin.as_deref().unwrap_or(&sys);
    let plugin_bindings = plugin.as_ref().map(|project| project.join("generated"));
    let bindings_dir = plugin_bindings.as_deref().unwrap_or(&sys);
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?);

    let preparing = env::var_os("SOURCE2RUST_PREPARE_SDK").as_deref() == Some(std::ffi::OsStr::new("1"));
    let report = if preparing {
        None
    } else {
        Some(bindings::validate(root, project, bindings_dir, platform, game)?)
    };

    let uses_header = |name: &str| report.as_ref().is_none_or(|r| r["binding_inputs"].get(name).is_some());
    let builtin_adapters = uses_header("adapters.hpp");

    bindings::write_header(
        &out,
        platform,
        plugin_bindings.as_deref(),
        builtin_adapters,
        uses_header("callbacks.hpp"),
    )?;

    if platform == "windows" {
        let key = "CXXFLAGS_x86_64-pc-windows-msvc";
        let mut flags = env::var_os(key).unwrap_or_default();
        flags.push(" /bigobj");

        // SAFETY: The build script is single-threaded here; cc has not started its workers.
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

    builder::run(Some(&sources), protobuf_inputs.as_ref(), Some(game))?;

    if !preparing {
        write_manifest(&out, plugin_bindings.as_deref(), game)?;
    }

    Ok(())
}

fn write_manifest(out: &Path, plugin_bindings: Option<&Path>, game: &str) -> BuildResult<()> {
    let destination = out.join("extension.json");

    if let Some(directory) = plugin_bindings {
        let manifest = directory.join("extension.json");
        println!("cargo::rerun-if-changed={}", manifest.display());
        fs::copy(manifest, destination)?;
    } else {
        let manifest = serde_json::json!({
            "name": format!("sdk-{game}"),
            "interfaces": [format!("RS.Sdk.{game}.Api001"), format!("RS.Sdk.{game}.Diagnostics001")],
            "dependencies": [],
        });
        fs::write(destination, serde_json::to_vec_pretty(&manifest)?)?;
    }

    Ok(())
}
