use crate::builder::{BuildResult, input_hash};
use crate::libraries::{SdkLibraries, is_linux_shared};
use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Deserialize)]
struct LinkConfig {
    game: Option<String>,
    #[serde(default)]
    sdk_libraries: SdkLibraries,
}

pub(super) fn validate(root: &Path, project: &Path, directory: &Path, platform: &str, game: &str) -> BuildResult<serde_json::Value> {
    let report_path = directory.join(format!("coverage/{platform}.json"));
    let config_path = project.join("bindings.json");
    println!("cargo:rerun-if-changed={}", report_path.display());
    println!("cargo:rerun-if-changed={}", config_path.display());

    let report: serde_json::Value = serde_json::from_slice(&fs::read(report_path)?)?;
    if report["game"].as_str() != Some(game) {
        return Err(format!("SDK bindings must target {game}; regenerate bindings for the selected game").into());
    }

    if report["operation_contracts"]
        .as_object()
        .is_none_or(|operations| operations.is_empty())
    {
        return Err("SDK coverage has no operation contracts; regenerate bindings".into());
    }

    let config = fs::read(&config_path)?;
    if report["config_hash"].as_str() != Some(&input_hash::digest(&config)) {
        return Err(format!("s2sdk bindings for {platform} are stale; regenerate them with cargo sdk").into());
    }

    let inputs = report["sdk_inputs"]
        .as_object()
        .filter(|inputs| !inputs.is_empty())
        .ok_or("SDK bindings have no input hashes; regenerate them with cargo sdk")?;

    for (relative, expected) in inputs {
        validate_relative(relative)?;
        if expected.as_str() != Some(&input_hash::digest(&fs::read(root.join("external/s2sdk").join(relative))?)) {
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

        if expected.as_str() != Some(&input_hash::digest(&fs::read(&path)?)) {
            return Err(format!("SDK binding input {relative} changed; regenerate {platform} bindings with cargo sdk").into());
        }
    }

    let config: LinkConfig = serde_json::from_slice(&config)?;
    if config.game.as_deref().unwrap_or("cs2") != game {
        return Err("bindings.json game does not match the selected game feature".into());
    }
    for library in config.sdk_libraries.resolve(&root.join("external/s2sdk"), platform)? {
        println!("cargo::rerun-if-changed={}", library.display());
        if is_linux_shared(&library) {
            // A full path would become a runtime dependency for ELF libraries without a SONAME.
            println!("cargo::rustc-link-search=native={}", library.parent().unwrap().display());
            println!("cargo::rustc-link-arg-cdylib=-l:{}", library.file_name().unwrap().to_string_lossy());
        } else {
            println!("cargo::rustc-link-arg-cdylib={}", library.display());
        }
    }

    Ok(report)
}

fn validate_relative(value: &str) -> BuildResult<()> {
    let path = Path::new(value);
    if value.is_empty() || path.is_absolute() || path.components().any(|p| matches!(p, std::path::Component::ParentDir)) {
        return Err(format!("invalid binding input path: {value}").into());
    }

    Ok(())
}
