use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::builder::BuildResult;
use crate::builder::config::{BuildConfig, PlatformSdk, SdkManifest};
use crate::builder::paths::{ProjectPaths, validate_relative};

pub(super) struct GeneratedProtobuf {
    pub(super) inputs: Vec<ProtoInput>,
    pub(super) sources: Vec<PathBuf>,
    pub(super) headers: Vec<PathBuf>,
}

pub(super) fn generate(
    paths: &ProjectPaths,
    config: &BuildConfig,
    sdk: &SdkManifest,
    platform: &PlatformSdk,
) -> BuildResult<GeneratedProtobuf> {
    let mut roots = config
        .proto_include_paths
        .iter()
        .map(|path| paths.resolve_workspace_path(path))
        .collect::<BuildResult<Vec<_>>>()?;
    roots.extend(sdk.include_paths.iter().map(|include| paths.sdk.join(include)));

    let mut inputs = resolve_proto_sources(&roots, &config.proto_files, false)?;
    inputs.extend(resolve_proto_sources(&roots, &config.proto_optional_files, true)?);
    let (sources, headers) = compile(paths, sdk, platform, &roots, &inputs)?;

    Ok(GeneratedProtobuf { inputs, sources, headers })
}

#[derive(Debug)]
pub(super) struct ProtoInput {
    pub(super) path: PathBuf,
    relative: PathBuf,
}

fn resolve_proto_sources(roots: &[PathBuf], sources: &[String], optional: bool) -> BuildResult<Vec<ProtoInput>> {
    let mut resolved = Vec::new();
    for source in sources {
        validate_relative(source)?;
        let relative = PathBuf::from(source);
        if let Some(path) = roots.iter().map(|root| root.join(&relative)).find(|path| path.is_file()) {
            resolved.push(ProtoInput { path, relative });
        } else if !optional {
            return Err(format!("protobuf source does not exist in an SDK protobuf root: {source}").into());
        }
    }

    Ok(resolved)
}

fn compile(
    paths: &ProjectPaths,
    sdk: &SdkManifest,
    platform: &PlatformSdk,
    roots: &[PathBuf],
    inputs: &[ProtoInput],
) -> BuildResult<(Vec<PathBuf>, Vec<PathBuf>)> {
    if inputs.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }

    let protoc_relative = platform
        .protoc_path
        .as_deref()
        .ok_or("the selected SDK platform does not define protoc_path")?;
    validate_relative(protoc_relative)?;
    let protoc = paths.sdk.join(protoc_relative);
    if !protoc.is_file() {
        return Err(format!("protoc does not exist: {}", protoc.display()).into());
    }

    fs::create_dir_all(&paths.protobuf)?;
    let sources = protobuf_outputs(inputs, &paths.protobuf, "pb.cc")?;
    let headers = protobuf_outputs(inputs, &paths.protobuf, "pb.h")?;

    if !sdk
        .include_paths
        .iter()
        .any(|include| paths.sdk.join(include).join("google/protobuf/descriptor.proto").is_file())
    {
        return Err(format!("SDK {} does not expose a protobuf include directory", sdk.name).into());
    }

    let mut command = Command::new(&protoc);
    for include in roots {
        command.arg(format!("--proto_path={}", include.display()));
    }

    let status = command
        .arg(format!("--cpp_out={}", paths.protobuf.display()))
        .args(inputs.iter().map(|input| &input.path))
        .status()
        .map_err(|error| format!("failed to run {}: {error}", protoc.display()))?;
    if !status.success() {
        return Err(format!("protoc failed with status {status}").into());
    }

    for output in sources.iter().chain(&headers) {
        if !output.is_file() {
            return Err(format!("protoc did not generate expected output: {}", output.display()).into());
        }
    }

    Ok((sources, headers))
}

fn protobuf_outputs(inputs: &[ProtoInput], output: &Path, extension: &str) -> BuildResult<Vec<PathBuf>> {
    let mut unique = BTreeSet::new();
    let mut outputs = Vec::new();
    for input in inputs {
        let path = output.join(&input.relative).with_extension(extension);
        if !unique.insert(path.clone()) {
            return Err(format!("multiple protobuf inputs produce the same output: {}", path.display()).into());
        }
        outputs.push(path);
    }

    Ok(outputs)
}
