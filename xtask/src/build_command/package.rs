mod deployment;

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

use self::deployment::Deployment;
use super::cargo::ExtensionPackage;
use super::{BuildOptions, LIBRARY_EXTENSION, PLATFORM_DIRECTORY, validate_component};
use crate::{TaskResult, plugin_crate};

#[derive(Deserialize)]
struct PluginMetadata {
    name: String,
    alias: String,
}

pub(super) fn install(
    root: &Path,
    sdk: &str,
    options: &BuildOptions,
    addon_paths: &[String],
    extensions: &[ExtensionPackage],
) -> TaskResult<()> {
    let metadata_path = plugin_crate(root).join("plugin-metadata.json");
    let metadata: PluginMetadata = serde_json::from_str(&fs::read_to_string(metadata_path)?)?;
    validate_component(&metadata.alias, "plugin alias")?;

    let profile = if options.release { "release" } else { "debug" };
    let target = target_directory(root).join(profile);
    let source_binary = if cfg!(windows) {
        target.join(format!("{}.dll", metadata.alias))
    } else {
        target.join(format!("lib{}.so", metadata.alias))
    };
    if !source_binary.is_file() {
        return Err(format!("built plugin was not found: {}", source_binary.display()).into());
    }

    let addons = options
        .addons_directory
        .clone()
        .unwrap_or_else(|| root.join("build/package").join(sdk).join("addons"));
    let plugin_directory = addons.join(&metadata.alias);
    let binary_directory = plugin_directory.join("bin").join(PLATFORM_DIRECTORY);
    let metamod_directory = addons.join("metamod");

    fs::create_dir_all(&binary_directory)?;
    fs::create_dir_all(plugin_directory.join("logs"))?;
    fs::create_dir_all(plugin_directory.join("plugins"))?;
    fs::create_dir_all(&metamod_directory)?;

    let mut deployment = Deployment::new(&addons);
    let binary_name = format!("{}.{LIBRARY_EXTENSION}", metadata.alias);
    deployment.copy(&source_binary, &binary_directory.join(binary_name))?;
    install_extensions(&mut deployment, extensions, &plugin_directory.join("extensions"))?;

    if cfg!(windows) {
        let pdb_name = format!("{}.pdb", metadata.alias);
        let source_pdb = target.join(&pdb_name);

        if source_pdb.is_file() {
            deployment.copy(&source_pdb, &binary_directory.join(pdb_name))?;
        }
    }

    install_licenses(&mut deployment, root, &plugin_directory)?;

    let addon_source = root.join("addons").join(sdk).join(&metadata.alias);
    deployment.install_addons(&addon_source, &plugin_directory, addon_paths)?;

    let vdf_path = metamod_directory.join(format!("{}.vdf", metadata.alias));
    deployment.write(&vdf_path, metamod_vdf(&metadata)?)?;

    deployment.finish()?;
    println!("Addons: {}", addons.display());
    Ok(())
}

fn target_directory(root: &Path) -> PathBuf {
    match env::var_os("CARGO_TARGET_DIR") {
        Some(directory) => root.join(directory),
        None => root.join("target"),
    }
}

fn install_extensions(deployment: &mut Deployment<'_>, extensions: &[ExtensionPackage], directory: &Path) -> TaskResult<()> {
    let binary_directory = directory.join(PLATFORM_DIRECTORY);
    let mut names = BTreeSet::new();
    let mut interfaces = BTreeSet::new();

    for extension in extensions {
        let source = extension.manifest_path()?;
        let bytes = fs::read(&source)?;
        let manifest: Value = serde_json::from_slice(&bytes)?;

        let name = manifest["name"].as_str().ok_or("extension manifest has no name")?;
        if name.is_empty()
            || name.len() > 64
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-'))
        {
            return Err(format!("invalid extension name in {}", source.display()).into());
        }

        if !names.insert(name.to_owned()) {
            return Err(format!("duplicate bundled extension {name}").into());
        }

        let provided = manifest["interfaces"]
            .as_array()
            .filter(|items| !items.is_empty())
            .ok_or("extension provides no interfaces")?;
        for interface in provided {
            let interface = interface.as_str().ok_or("invalid extension interface")?;
            if !interfaces.insert(interface.to_owned()) {
                return Err(format!("conflicting extension interface {interface}").into());
            }
        }

        let library = extension.library()?;
        fs::create_dir_all(&binary_directory)?;
        deployment.copy(library, &binary_directory.join(format!("{name}.{LIBRARY_EXTENSION}")))?;
        deployment.write(&directory.join(format!("{name}.json")), bytes)?;
    }

    Ok(())
}

fn install_licenses(deployment: &mut Deployment<'_>, root: &Path, directory: &Path) -> TaskResult<()> {
    let mut notices = fs::read_to_string(root.join("THIRD_PARTY_NOTICES.md"))?;
    notices.push_str("\n## Native license texts\n");

    for (name, path) in [
        ("Metamod:Source", root.join("external/metamod-source/LICENSE.txt")),
        ("KHook", root.join("external/metamod-source/third_party/khook/LICENSE")),
        ("nlohmann/json", root.join("external/nlohmann/LICENSE.MIT")),
        ("Protocol Buffers", find_protobuf_license(root)?),
    ] {
        let text = fs::read_to_string(path)?;
        notices.push_str(&format!("\n### {name}\n\n```text\n{text}\n```\n"));
    }

    deployment.copy(&root.join("LICENSE"), &directory.join("LICENSE.txt"))?;
    deployment.write(&directory.join("THIRD_PARTY_NOTICES.md"), notices)
}

fn find_protobuf_license(root: &Path) -> TaskResult<PathBuf> {
    let third_party = root.join("external/s2sdk/thirdparty");
    let mut licenses = Vec::new();

    for entry in fs::read_dir(&third_party)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() && entry.file_name().to_string_lossy().starts_with("protobuf-") {
            let license = entry.path().join("LICENSE");
            if license.is_file() {
                licenses.push(license);
            }
        }
    }

    match licenses.as_slice() {
        [license] => Ok(license.clone()),
        [] => Err(format!("protobuf license was not found in {}", third_party.display()).into()),
        _ => Err(format!("multiple protobuf licenses were found in {}", third_party.display()).into()),
    }
}

fn metamod_vdf(metadata: &PluginMetadata) -> TaskResult<String> {
    let alias = escape_vdf(&metadata.alias)?;
    let display_name = escape_vdf(&metadata.name)?;

    Ok(format!(
        "\"Metamod Plugin\"\n{{\n    \"alias\"    \"{alias}\"\n    \"file\"     \"addons/{alias}/bin/{PLATFORM_DIRECTORY}/{alias}\"\n    \"name\"     \"{display_name}\"\n}}\n"
    ))
}

fn escape_vdf(value: &str) -> TaskResult<String> {
    if value.contains(['\n', '\r', '\0']) {
        return Err("VDF values cannot contain control line characters".into());
    }

    Ok(value.replace('\\', "\\\\").replace('"', "\\\""))
}
