use std::env;
use std::ffi::OsStr;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;
use serde_json::Value;

use super::{LIBRARY_EXTENSION, validate_relative_path};
use crate::TaskResult;

pub(super) struct BuildOutput {
    pub(super) core_out: PathBuf,
    pub(super) extensions: Vec<ExtensionPackage>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum ManifestSource {
    Manifest(String),
    GeneratedManifest(String),
}

pub(super) struct ExtensionPackage {
    id: String,
    name: String,
    directory: PathBuf,
    manifest: ManifestSource,
    out_dir: Option<PathBuf>,
    binary: Option<PathBuf>,
}

impl ExtensionPackage {
    fn from_metadata(package: &Value, config: &Value) -> TaskResult<Self> {
        let manifest = serde_json::from_value(config.clone())?;
        let path = match &manifest {
            ManifestSource::Manifest(path) | ManifestSource::GeneratedManifest(path) => path,
        };
        validate_relative_path(path)?;

        let targets = package["targets"].as_array().ok_or("missing extension targets")?;
        if targets.iter().filter(|target| is_cdylib(target)).count() != 1 {
            return Err("each bundled extension must have one cdylib target".into());
        }

        let manifest_path = package["manifest_path"].as_str().ok_or("missing Cargo manifest path")?;
        let directory = Path::new(manifest_path).parent().ok_or("invalid Cargo manifest path")?;

        Ok(Self {
            id: package["id"].as_str().ok_or("missing package ID")?.into(),
            name: package["name"].as_str().ok_or("missing package name")?.into(),
            directory: directory.to_owned(),
            manifest,
            out_dir: None,
            binary: None,
        })
    }

    fn record_artifact(&mut self, message: &Value) {
        match message["reason"].as_str() {
            Some("build-script-executed") => {
                self.out_dir = message["out_dir"].as_str().map(PathBuf::from);
            }
            Some("compiler-artifact") if is_cdylib(&message["target"]) => {
                if let Some(files) = message["filenames"].as_array() {
                    self.binary = files
                        .iter()
                        .filter_map(Value::as_str)
                        .map(PathBuf::from)
                        .find(|path| path.extension() == Some(OsStr::new(LIBRARY_EXTENSION)));
                }
            }
            _ => {}
        }
    }

    pub(super) fn manifest_path(&self) -> TaskResult<PathBuf> {
        match &self.manifest {
            ManifestSource::Manifest(path) => Ok(self.directory.join(path)),
            ManifestSource::GeneratedManifest(path) => {
                let out_dir = self
                    .out_dir
                    .as_ref()
                    .ok_or_else(|| format!("{} did not produce a manifest output directory", self.name))?;
                Ok(out_dir.join(path))
            }
        }
    }

    pub(super) fn library(&self) -> TaskResult<&Path> {
        self.binary
            .as_deref()
            .ok_or_else(|| format!("Cargo did not produce a library for {}", self.name).into())
    }
}

pub(super) fn build(root: &Path, release: bool, sdk: &str) -> TaskResult<BuildOutput> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let (core_id, mut extensions) = workspace_packages(root, &cargo)?;

    let mut command = Command::new(cargo);
    command
        .current_dir(root)
        .env("SOURCE2RUST_SDK", sdk)
        .args(["build", "--package", "source2rust", "--message-format=json-render-diagnostics"])
        .stdout(Stdio::piped());

    // Recompute on every xtask invocation, including builds after a Git-only change.
    if let Some(number) = build_number(root)? {
        command.env("SOURCE2RUST_BUILD_NUMBER", number.to_string());
    }

    for extension in &extensions {
        command.args(["--package", &extension.name]);
    }

    if release {
        command.arg("--release");
    }

    let mut child = command.spawn()?;
    let stdout = child.stdout.take().ok_or("failed to capture Cargo output")?;
    let core_out = read_build_messages(BufReader::new(stdout), &core_id, &mut extensions)?;

    let status = child.wait()?;
    if !status.success() {
        return Err(format!("cargo build failed with status {status}").into());
    }

    Ok(BuildOutput {
        core_out: core_out.ok_or("Cargo did not report the source2rust build output directory")?,
        extensions,
    })
}

fn build_number(root: &Path) -> TaskResult<Option<u64>> {
    let git = |args: &[&str]| -> TaskResult<String> {
        let output = Command::new("git").current_dir(root).args(args).output()?;
        if !output.status.success() {
            return Err(format!("git {} failed: {}", args.join(" "), String::from_utf8_lossy(&output.stderr)).into());
        }
        Ok(String::from_utf8(output.stdout)?.trim().to_owned())
    };

    // A partial history would give a misleading build number.
    if !root.join(".git").exists() || git(&["rev-parse", "--is-shallow-repository"])? == "true" {
        return Ok(None);
    }
    Ok(Some(git(&["rev-list", "--count", "HEAD"])?.parse()?))
}

fn workspace_packages(root: &Path, cargo: &OsStr) -> TaskResult<(String, Vec<ExtensionPackage>)> {
    let output = Command::new(cargo)
        .current_dir(root)
        .args(["metadata", "--format-version=1", "--no-deps", "--locked"])
        .output()?;

    if !output.status.success() {
        return Err(format!("cargo metadata failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }

    let metadata: Value = serde_json::from_slice(&output.stdout)?;
    let members = metadata["workspace_members"].as_array().ok_or("missing workspace members")?;
    let packages = metadata["packages"].as_array().ok_or("missing workspace packages")?;

    let mut core_id = None;
    let mut extensions = Vec::new();
    for package in packages.iter().filter(|package| members.contains(&package["id"])) {
        if package["name"] == "source2rust" {
            core_id = package["id"].as_str();
        } else if let Some(config) = package.pointer("/metadata/source2rust-extension") {
            extensions.push(ExtensionPackage::from_metadata(package, config)?);
        }
    }

    Ok((core_id.ok_or("missing source2rust workspace package")?.to_owned(), extensions))
}

fn read_build_messages(stdout: impl BufRead, core_id: &str, extensions: &mut [ExtensionPackage]) -> TaskResult<Option<PathBuf>> {
    let mut core_out = None;

    for line in stdout.lines() {
        let line = line?;
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            println!("{line}");
            continue;
        };

        let reason = message["reason"].as_str();
        if reason == Some("compiler-message")
            && let Some(rendered) = message.pointer("/message/rendered").and_then(Value::as_str)
        {
            eprint!("{rendered}");
        }

        let package_id = message["package_id"].as_str();
        if let Some(extension) = extensions.iter_mut().find(|extension| Some(extension.id.as_str()) == package_id) {
            extension.record_artifact(&message);
        } else if package_id == Some(core_id) && reason == Some("build-script-executed") {
            core_out = message["out_dir"].as_str().map(PathBuf::from);
        }
    }

    Ok(core_out)
}

fn is_cdylib(target: &Value) -> bool {
    target["crate_types"]
        .as_array()
        .is_some_and(|types| types.iter().any(|kind| kind == "cdylib"))
}
