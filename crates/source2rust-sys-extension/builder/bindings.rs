use crate::builder::BuildResult;
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

pub(super) fn validate(root: &Path, project: &Path, directory: &Path, platform: &str) -> BuildResult<serde_json::Value> {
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

fn validate_relative(value: &str) -> BuildResult<()> {
    let path = Path::new(value);
    if value.is_empty() || path.is_absolute() || path.components().any(|p| matches!(p, std::path::Component::ParentDir)) {
        return Err(format!("invalid binding input path: {value}").into());
    }

    Ok(())
}

fn hash(path: &Path) -> BuildResult<String> {
    let contents = fs::read_to_string(path)?.replace("\r\n", "\n");
    Ok(format!("{:x}", Sha256::digest(contents.as_bytes())))
}
