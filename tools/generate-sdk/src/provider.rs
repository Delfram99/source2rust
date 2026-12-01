use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::Result;

pub struct Provider {
    name: String,
    game: String,
    pub interface: String,
    pub diagnostics: String,
}

impl Provider {
    pub fn new(id: &str, game: &str) -> Result<Self> {
        if id.is_empty()
            || id.len() + game.len() > 54
            || !id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        {
            return Err(
                "extension ID must contain lowercase ASCII letters, digits, hyphens or underscores and fit a 64-byte provider name".into(),
            );
        }

        Ok(Self {
            name: format!("bindings-{game}-{id}"),
            game: game.into(),
            interface: format!("RS.Bindings.{game}.{id}.Api001"),
            diagnostics: format!("RS.Bindings.{game}.{id}.Diagnostics001"),
        })
    }

    fn manifest(&self) -> serde_json::Value {
        serde_json::json!({
            "name": self.name, "interfaces": [&self.interface, &self.diagnostics], "dependencies": [],
        })
    }

    pub fn files(&self, directory: &Path) -> Vec<(PathBuf, String)> {
        vec![
            (directory.join("extension.json"), format!("{:#}\n", self.manifest())),
            (
                directory.join("LICENSE"),
                include_str!("../../../crates/source2rust-sys/LICENSE").replace("\r\n", "\n"),
            ),
            (
                directory.join("src/lib.rs"),
                format!(
                    r#"//! Generated S2SDK bindings for `{}`.
#![allow(dead_code, unused_imports, reason = "The selected SDK surface may use only part of the generated runtime.")]

{}"#,
                    self.name,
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

    pub fn check_identity(&self, directory: &Path) -> Result<()> {
        let manifest = match fs::read(directory.join("extension.json")) {
            Ok(bytes) => serde_json::from_slice::<serde_json::Value>(&bytes)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error.into()),
        };

        if manifest["name"].as_str() != Some(&self.name) {
            return Err("extension name changed; use a fresh generated directory for the new provider on both platforms".into());
        }

        Ok(())
    }

    pub fn package(&self, root: &Path, project: &Path, triple: &str) -> Result<()> {
        let target = project.join("target/source2rust-provider");
        let (out, library) = crate::compiler::run_extension_cargo(
            Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
                .current_dir(root)
                .env("SOURCE2RUST_PLUGIN_BINDINGS", project)
                .env_remove("SOURCE2RUST_PREPARE_SDK")
                .env("SOURCE2RUST_SDK", &self.game)
                .args([
                    "build",
                    "--locked",
                    "--release",
                    "-p",
                    "source2rust-sys-extension",
                    "--no-default-features",
                    "--features",
                    &self.game,
                    "--target",
                    triple,
                    "--target-dir",
                ])
                .arg(&target),
        )?;

        let library = library.ok_or("Cargo did not produce the provider library")?;
        let manifest = out.join("extension.json");
        if serde_json::from_slice::<serde_json::Value>(&fs::read(&manifest)?)? != self.manifest() {
            return Err("native build produced a different provider manifest; check the Source2Rust toolchain revision".into());
        }

        let (platform, suffix) = if cfg!(windows) {
            ("win64", "dll")
        } else {
            ("linuxsteamrt64", "so")
        };

        let package = project.join("target/package").join(platform).join("extensions");
        let binary = package.join(platform);

        fs::create_dir_all(&binary)?;
        fs::copy(library, binary.join(format!("{}.{suffix}", self.name)))?;
        fs::copy(manifest, package.join(format!("{}.json", self.name)))?;

        println!("{}: {}", self.name, package.display());

        Ok(())
    }
}
