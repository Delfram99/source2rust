mod config;
mod headers;
pub mod input_hash;
mod native;
mod paths;
mod sdk_abi;

use std::collections::BTreeMap;
use std::env;
use std::error::Error;
use std::path::PathBuf;

use config::{BuildConfig, PluginMetadata, SdkManifest, load_json};
use paths::ProjectPaths;

pub type BuildResult<T> = Result<T, Box<dyn Error>>;

pub fn run(
    extension_sources: Option<&[PathBuf]>,
    protobuf_inputs: Option<&BTreeMap<String, String>>,
    expected_sdk: Option<&str>,
) -> BuildResult<()> {
    let directory = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("CARGO_MANIFEST_DIR is not set")?);
    let root = directory
        .parent()
        .and_then(std::path::Path::parent)
        .ok_or("crate is outside the workspace")?;
    let config_path = root.join("crates/source2rust-mm/build_config.json");
    println!("cargo::rerun-if-changed={}", config_path.display());
    println!("cargo::rerun-if-env-changed=SOURCE2RUST_SDK");

    let mut config: BuildConfig = load_json(&config_path)?;
    config.validate()?;

    let sdk_name = env::var("SOURCE2RUST_SDK").unwrap_or_else(|_| config.sdk.clone());
    if let Some(game) = expected_sdk
        && sdk_name != game
    {
        return Err(format!("native SDK {sdk_name:?} does not match the selected game feature ({game})").into());
    }

    let paths = ProjectPaths::discover(&sdk_name)?;
    let manifest: SdkManifest = load_json(&paths.manifest)?;
    if manifest.name != sdk_name || manifest.extension.is_empty() {
        return Err(format!("invalid SDK manifest for {sdk_name}").into());
    }

    let abi_header = if extension_sources.is_some() {
        config.windows_exports.clear();
        config.linux_exports.clear();
        dependency_header("DEP_SOURCE2RUST_ABI_HEADER")?
    } else {
        prepare_plugin_headers(&paths)?
    };

    headers::install_generated_header(&abi_header, &paths.generated.join("rust_abi.hpp"))?;
    headers::generate_abi_layout(&paths.generated.join("rust_abi_layout.inl"))?;

    let engine_defines = manifest.engine_defines(&paths.manifests)?;
    native::build(&paths, &config, &manifest, &engine_defines, extension_sources, protobuf_inputs)
}

fn prepare_plugin_headers(paths: &ProjectPaths) -> BuildResult<PathBuf> {
    println!("cargo::rerun-if-changed={}", paths.plugin_metadata.display());
    let metadata: PluginMetadata = load_json(&paths.plugin_metadata)?;
    metadata.validate()?;

    let package_name = env::var("CARGO_PKG_NAME")?;
    if package_name != metadata.alias {
        return Err(format!("Cargo package name {package_name} does not match plugin alias {}", metadata.alias).into());
    }

    println!("cargo::rerun-if-env-changed=SOURCE2RUST_BUILD_NUMBER");
    let mut version = env::var("CARGO_PKG_VERSION")?;
    if let Some(number) = env::var_os("SOURCE2RUST_BUILD_NUMBER") {
        let number = number.to_str().ok_or("invalid build number")?.parse::<u64>()?;
        version = format!("{version}.{number}");
    }
    headers::generate_version_header(&paths.generated.join("version_gen.hpp"), &metadata, &version)?;

    let ffi_header = dependency_header("DEP_SOURCE2RUST_CORE_FFI_HEADER")?;
    headers::install_generated_header(&ffi_header, &paths.generated.join("source2rust_ffi.hpp"))?;

    dependency_header("DEP_SOURCE2RUST_CORE_ABI_HEADER")
}

fn dependency_header(variable: &str) -> BuildResult<PathBuf> {
    env::var_os(variable)
        .map(PathBuf::from)
        .ok_or_else(|| format!("{variable} is not set").into())
}
