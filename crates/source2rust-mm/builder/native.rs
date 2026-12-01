mod compiler;
mod linker;
mod protobuf;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::config::{ArchitectureSdk, BuildConfig, PlatformSdk, SdkManifest};
use super::headers::write_if_changed;
use super::paths::{ProjectPaths, validate_relative};
use super::{BuildResult, input_hash, sdk_abi};
use protobuf::ProtoInput;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Target {
    WindowsX64,
    LinuxX64,
}

impl Target {
    fn from_environment() -> BuildResult<Self> {
        match std::env::var("TARGET")?.as_str() {
            "x86_64-pc-windows-msvc" => Ok(Self::WindowsX64),
            "x86_64-unknown-linux-gnu" => Ok(Self::LinuxX64),
            target => Err(format!(
                "unsupported target {target}; supported targets are x86_64-pc-windows-msvc and x86_64-unknown-linux-gnu"
            )
            .into()),
        }
    }

    fn platform(self, sdk: &SdkManifest) -> BuildResult<&PlatformSdk> {
        match self {
            Self::WindowsX64 => sdk.windows.as_ref(),
            Self::LinuxX64 => sdk.linux.as_ref(),
        }
        .ok_or_else(|| format!("SDK {} does not define the requested target platform", sdk.name).into())
    }

    fn architecture<'a>(self, platform: &'a PlatformSdk, sdk_name: &str) -> BuildResult<&'a ArchitectureSdk> {
        platform
            .x86_64
            .as_ref()
            .ok_or_else(|| format!("SDK {sdk_name} does not define x86_64 for the requested platform").into())
    }
}

pub fn build(
    paths: &ProjectPaths,
    config: &BuildConfig,
    sdk: &SdkManifest,
    engine_defines: &[String],
    extension_sources: Option<&[PathBuf]>,
    protobuf_inputs: Option<&BTreeMap<String, String>>,
) -> BuildResult<()> {
    let target = Target::from_environment()?;
    let platform = target.platform(sdk)?;
    let architecture = target.architecture(platform, &sdk.name)?;

    let project_sources = if let Some(sources) = extension_sources {
        sources.to_vec()
    } else {
        resolve_sources(&paths.crate_root, &config.project_sources, "project source")?
    };
    let sdk_sources = resolve_sources(&paths.sdk, &config.sdk_sources, "SDK source")?;

    let protobuf = protobuf::generate(paths, config, sdk, platform)?;
    write_sdk_abi_header(paths, sdk, protobuf.headers, protobuf_inputs)?;

    let mut dependency_sources = sdk_sources;
    if extension_sources.is_none() {
        dependency_sources.extend(protobuf.sources);
    }

    let includes = compiler::collect_includes(paths, config, sdk, extension_sources)?;
    let defines = compiler::collect_defines(config, platform, engine_defines, target);
    compiler::compile(paths, config, target, &project_sources, &dependency_sources, &includes, &defines)?;

    linker::configure(paths, config, platform, architecture, target)?;
    emit_rerun_directives(paths, &project_sources, &dependency_sources, &protobuf.inputs);
    Ok(())
}

fn write_sdk_abi_header(
    paths: &ProjectPaths,
    sdk: &SdkManifest,
    headers: Vec<PathBuf>,
    expected_headers: Option<&BTreeMap<String, String>>,
) -> BuildResult<()> {
    if let Some(expected) = expected_headers {
        sdk_abi::validate_protobuf_inputs(&paths.protobuf, &headers, expected)?;
    }

    let abi = sdk_abi::fingerprint(
        &std::env::var("TARGET")?,
        &format!("{}:{}", sdk.name, sdk.code),
        &paths.sdk,
        &sdk.include_paths,
        &paths.protobuf,
        headers,
    )?;
    let khook_abi = input_hash::digest(&fs::read(paths.khook_include.join("khook.hpp"))?);
    let contents = format!("#pragma once\n#define RS_SDK_ABI \"{abi}\"\n#define RS_KHOOK_ABI \"{khook_abi}\"\n");

    write_if_changed(&paths.generated.join("sdk_abi.hpp"), contents.as_bytes())
}

fn resolve_sources(root: &Path, sources: &[String], kind: &str) -> BuildResult<Vec<PathBuf>> {
    sources
        .iter()
        .map(|source| {
            validate_relative(source)?;
            let path = root.join(source);
            if !path.is_file() {
                return Err(format!("{kind} does not exist: {}", path.display()).into());
            }

            Ok(path)
        })
        .collect()
}

fn emit_rerun_directives(paths: &ProjectPaths, project_sources: &[PathBuf], dependency_sources: &[PathBuf], proto_inputs: &[ProtoInput]) {
    for source in project_sources.iter().chain(dependency_sources) {
        if !source.starts_with(&paths.out_dir) {
            println!("cargo::rerun-if-changed={}", source.display());
        }
    }

    println!("cargo::rerun-if-changed={}", paths.cpp_dir.display());
    println!(
        "cargo::rerun-if-changed={}",
        paths.root.join("crates/source2rust-sys/native/protobuf_reflection.hpp").display()
    );

    for file in [&paths.plugin_metadata, &paths.manifest] {
        println!("cargo::rerun-if-changed={}", file.display());
    }
    for proto in proto_inputs {
        println!("cargo::rerun-if-changed={}", proto.path.display());
    }

    println!("cargo::rerun-if-changed={}", paths.sdk.display());
    println!("cargo::rerun-if-changed={}", paths.metamod.join("core").display());
    println!("cargo::rerun-if-changed={}", paths.khook_include.display());
    println!("cargo::rerun-if-changed={}", paths.manifests.display());
    println!("cargo::rerun-if-changed={}", paths.root.join("external/nlohmann").display());
}
