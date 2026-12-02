use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{Result, input_hash};

#[derive(Deserialize)]
struct BundledReport {
    target: String,
    sdk_revision: String,
    operation_contracts: BTreeMap<String, String>,
}

pub fn bundled_covers(path: &Path, target: &str, revision: &str, operations: &BTreeMap<String, String>) -> Result<bool> {
    let report: BundledReport = serde_json::from_slice(&fs::read(path)?)?;
    Ok(report.target == target
        && report.sdk_revision == revision
        && operations
            .iter()
            .all(|(name, key)| report.operation_contracts.get(name) == Some(key)))
}

pub fn shared_id(root: &Path, build_output: &Path, cpp: &str, revision: &str, libraries: &[PathBuf]) -> Result<String> {
    let mut digest = Sha256::new();
    digest.update(b"Source2Rust plugin bindings v1");
    digest.update(revision);
    digest.update(Sha256::digest(cpp.as_bytes()));

    // Include the implementation and host ABI as well as the selected operations.
    let native = root.join("crates/source2rust-sys/native");
    let mut sources = Vec::new();
    collect_native_sources(&native, &native, &mut sources)?;
    sources.sort();
    for source in sources {
        digest.update(source.to_string_lossy().replace('\\', "/"));
        digest.update([0]);
        digest.update(input_hash::digest(&fs::read(native.join(source))?));
    }

    for source in [
        build_output.join("generated/sdk_abi.hpp"),
        build_output.join("generated/rust_abi.hpp"),
        build_output.join("generated/rust_abi_layout.inl"),
        root.join("crates/source2rust-mm/build_config.json"),
    ] {
        digest.update(input_hash::digest(&fs::read(source)?));
    }
    for library in libraries {
        digest.update(
            library
                .strip_prefix(root.join("external/s2sdk"))?
                .to_string_lossy()
                .replace('\\', "/"),
        );
        digest.update([0]);
        digest.update(Sha256::digest(fs::read(library)?));
    }
    Ok(format!("{:x}", digest.finalize()))
}

fn collect_native_sources(root: &Path, directory: &Path, sources: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            // The bundled operation tables are replaced by the plugin's generated C++ above.
            if directory != root || entry.file_name() != "generated" {
                collect_native_sources(root, &path, sources)?;
            }
        } else if kind.is_file() && matches!(path.extension().and_then(|s| s.to_str()), Some("cpp" | "hpp" | "h" | "inc" | "inl")) {
            sources.push(path.strip_prefix(root)?.to_owned());
        }
    }
    Ok(())
}

pub fn files(directory: &Path) -> Vec<(PathBuf, String)> {
    vec![
        (
            directory.join("LICENSE"),
            include_str!("../../../crates/source2rust-sys/LICENSE").replace("\r\n", "\n"),
        ),
        (
            directory.join("src/lib.rs"),
            format!(
                r#"//! Generated S2SDK bindings.
#![allow(dead_code, unused_imports, reason = "The selected SDK surface may use only part of the generated runtime.")]

{}"#,
                include_str!("../../../crates/source2rust-sys/src/client.rs").replace("\r\n", "\n"),
            ),
        ),
        (
            directory.join("src/error.rs"),
            include_str!("../../../crates/source2rust-sys/src/error.rs").replace("\r\n", "\n"),
        ),
        (
            directory.join("src/object.rs"),
            include_str!("../../../crates/source2rust-sys/src/object.rs").replace("\r\n", "\n"),
        ),
        (
            directory.join("src/subscription.rs"),
            include_str!("../../../crates/source2rust-sys/src/subscription.rs").replace("\r\n", "\n"),
        ),
    ]
}

pub fn package(root: &Path, project: &Path, plugin: Option<&Path>, triple: &str, game: &str, id: Option<&str>) -> Result<()> {
    let (platform, suffix) = if cfg!(windows) {
        ("win64", "dll")
    } else {
        ("linuxsteamrt64", "so")
    };
    let package = plugin.unwrap_or(project).join("target/package").join(platform).join("plugins");
    let providers = package.join("_bindings").join(platform);
    let gameplay_library = plugin.map(|path| crate::compiler::build_plugin(path, triple)).transpose()?;

    if let Some(id) = id {
        let target = project.join("target/source2rust-provider");
        let (out, library) = crate::compiler::run_extension_cargo(
            Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
                .current_dir(root)
                .env("SOURCE2RUST_PLUGIN_BINDINGS", project)
                .env_remove("SOURCE2RUST_PREPARE_SDK")
                .env("SOURCE2RUST_SDK", game)
                .args([
                    "build",
                    "--locked",
                    "--release",
                    "-p",
                    "source2rust-sys-extension",
                    "--no-default-features",
                    "--features",
                    game,
                    "--target",
                    triple,
                    "--target-dir",
                ])
                .arg(&target),
        )?;

        let library = library.ok_or("Cargo did not produce the provider library")?;

        if fs::read_to_string(out.join("bindings-id"))? != id {
            return Err("native build used different bindings; rerun generation".into());
        }
        fs::create_dir_all(&providers)?;
        stage(&library, &providers.join(format!("{id}.{suffix}")))?;
    }

    if let Some(library) = &gameplay_library {
        fs::create_dir_all(&package)?;
        let destination = package.join(library.file_name().unwrap());
        stage(library, &destination)?;

        // This staging directory belongs to one gameplay plugin. Its Cargo target may have been renamed.
        let installed = destination.canonicalize()?;
        for entry in fs::read_dir(&package)? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_file() && path.extension().is_some_and(|ext| ext == suffix) && path.canonicalize()? != installed {
                fs::remove_file(path)?;
            }
        }
    }

    // Retire old providers only after the new gameplay library is in place.
    if providers.is_dir() {
        for entry in fs::read_dir(&providers)? {
            let path = entry?.path();
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
            if path.extension().is_some_and(|ext| ext == suffix)
                && stem.len() == 64
                && stem.bytes().all(|b| b.is_ascii_hexdigit())
                && Some(stem) != id
            {
                fs::remove_file(path)?;
            }
        }
    }

    if gameplay_library.is_some() {
        println!("Plugin package: {}", package.display());
    } else if id.is_some() {
        println!("Include {} in the plugin package", package.display());
    } else {
        println!("All selected operations use the bundled sdk-{game}; ship the plugin library alone.");
    }
    Ok(())
}

fn stage(source: &Path, destination: &Path) -> Result<()> {
    let temp = tempfile::NamedTempFile::new_in(destination.parent().unwrap())?;
    fs::copy(source, temp.path())?;
    temp.persist(destination)?;
    Ok(())
}
