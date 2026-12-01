mod cargo;
mod package;

use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use crate::{TaskResult, plugin_crate};

const PLATFORM_DIRECTORY: &str = if cfg!(windows) { "win64" } else { "linuxsteamrt64" };
const LIBRARY_EXTENSION: &str = if cfg!(windows) { "dll" } else { "so" };

#[derive(Deserialize)]
struct BuildConfig {
    #[serde(default = "default_sdk")]
    sdk: String,
    #[serde(default)]
    addon_copy_dirs: Vec<String>,
}

fn default_sdk() -> String {
    "cs2".to_owned()
}

#[derive(Default)]
struct BuildOptions {
    release: bool,
    sdk: Option<String>,
    addons_directory: Option<PathBuf>,
}

impl BuildOptions {
    fn parse(mut arguments: impl Iterator<Item = String>) -> TaskResult<Self> {
        let mut options = Self::default();

        while let Some(argument) = arguments.next() {
            match argument.as_str() {
                "--release" => options.release = true,
                "--sdk" => {
                    if options.sdk.is_some() {
                        return Err("--sdk may only be specified once".into());
                    }

                    options.sdk = Some(arguments.next().ok_or("--sdk requires an SDK name")?);
                }
                "--addons-dir" => {
                    if options.addons_directory.is_some() {
                        return Err("--addons-dir may only be specified once".into());
                    }

                    let directory = arguments.next().ok_or("--addons-dir requires a directory path")?;
                    options.addons_directory = Some(PathBuf::from(directory));
                }
                _ => return Err(format!("unknown option {argument}; expected --release, --sdk, or --addons-dir").into()),
            }
        }

        Ok(options)
    }
}

pub(super) fn run(root: &Path, arguments: impl Iterator<Item = String>) -> TaskResult<()> {
    let options = BuildOptions::parse(arguments)?;
    let config_path = plugin_crate(root).join("build_config.json");
    let config: BuildConfig = serde_json::from_str(&fs::read_to_string(config_path)?)?;

    let sdk = options.sdk.as_deref().unwrap_or(&config.sdk);
    validate_component(sdk, "SDK name")?;

    let output = cargo::build(root, options.release, sdk)?;
    update_compilation_database(root, &output.core_out)?;

    package::install(root, sdk, &options, &config.addon_copy_dirs, &output.extensions)
}

fn update_compilation_database(root: &Path, out_dir: &Path) -> TaskResult<()> {
    let source = out_dir.join("compile_commands.json");
    if !source.is_file() {
        return Err(format!("compile_commands.json was not found in {}", out_dir.display()).into());
    }

    fs::copy(source, root.join("compile_commands.json"))?;
    Ok(())
}

fn validate_relative_path(value: &str) -> TaskResult<()> {
    let path = Path::new(value);
    if value.is_empty() || path.is_absolute() || path.components().any(|part| matches!(part, Component::ParentDir)) {
        return Err(format!("addon path must be relative and cannot contain parent traversal: {value}").into());
    }

    Ok(())
}

fn validate_component(value: &str, kind: &str) -> TaskResult<()> {
    if value.is_empty()
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    {
        return Err(format!("{kind} contains unsupported characters: {value}").into());
    }

    Ok(())
}
