use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::TaskResult;
use crate::build_command::validate_relative_path;

const MANIFEST: &str = ".source2rust-managed.json";

#[derive(Default, Deserialize, Serialize)]
struct Manifest {
    files: BTreeSet<String>,
}

pub(super) struct Deployment<'a> {
    addons: &'a Path,
    manifest: Manifest,
}

impl<'a> Deployment<'a> {
    pub(super) fn new(addons: &'a Path) -> Self {
        Self {
            addons,
            manifest: Manifest::default(),
        }
    }

    pub(super) fn copy(&mut self, source: &Path, destination: &Path) -> TaskResult<()> {
        fs::copy(source, destination)?;
        self.record(destination)
    }

    pub(super) fn write(&mut self, destination: &Path, contents: impl AsRef<[u8]>) -> TaskResult<()> {
        fs::write(destination, contents)?;
        self.record(destination)
    }

    fn record(&mut self, path: &Path) -> TaskResult<()> {
        let relative = path
            .strip_prefix(self.addons)
            .map_err(|_| format!("managed file is outside the addons directory: {}", path.display()))?;

        let value = relative
            .components()
            .map(|component| component.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        validate_relative_path(&value)?;

        self.manifest.files.insert(value);
        Ok(())
    }

    pub(super) fn install_addons(&mut self, source: &Path, destination: &Path, paths: &[String]) -> TaskResult<()> {
        for relative in paths {
            validate_relative_path(relative)?;
            let relative = Path::new(relative);
            let preserve_existing = relative.starts_with("configs") || relative.starts_with("translations");

            let source = source.join(relative);
            let destination = destination.join(relative);

            if source.is_dir() {
                self.copy_directory(&source, &destination, preserve_existing)?;
            } else if source.is_file() {
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent)?;
                }

                self.copy_addon_file(&source, &destination, preserve_existing)?;
            } else {
                return Err(format!("configured addon path does not exist: {}", source.display()).into());
            }
        }

        Ok(())
    }

    fn copy_directory(&mut self, source: &Path, destination: &Path, preserve_existing: bool) -> TaskResult<()> {
        fs::create_dir_all(destination)?;

        for entry in fs::read_dir(source)? {
            let entry = entry?;
            let from = entry.path();
            let to = destination.join(entry.file_name());

            if entry.file_type()?.is_dir() {
                self.copy_directory(&from, &to, preserve_existing)?;
            } else {
                self.copy_addon_file(&from, &to, preserve_existing)?;
            }
        }

        Ok(())
    }

    fn copy_addon_file(&mut self, source: &Path, destination: &Path, preserve_existing: bool) -> TaskResult<()> {
        if preserve_existing && destination.extension().is_none_or(|extension| extension != "example") {
            if !destination.try_exists()? {
                fs::copy(source, destination)?;
            }

            return Ok(());
        }

        self.copy(source, destination)
    }

    pub(super) fn finish(self) -> TaskResult<()> {
        let manifest_path = self.addons.join(MANIFEST);
        if manifest_path.is_file() {
            let previous: Manifest = serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;

            for relative in previous.files.difference(&self.manifest.files) {
                validate_relative_path(relative)?;
                let stale = self.addons.join(relative);

                if stale.is_file() || stale.is_symlink() {
                    fs::remove_file(&stale)?;
                    remove_empty_parents(stale.parent(), self.addons);
                }
            }
        }

        fs::write(manifest_path, serde_json::to_vec_pretty(&self.manifest)?)?;
        Ok(())
    }
}

fn remove_empty_parents(mut directory: Option<&Path>, boundary: &Path) {
    while let Some(path) = directory {
        if path == boundary || !path.starts_with(boundary) || fs::remove_dir(path).is_err() {
            break;
        }

        directory = path.parent();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn reinstall_preserves_server_files_and_removes_retired_package_files() -> TaskResult<()> {
        let source = tempdir()?;
        let addons = tempdir()?;
        let configs = addons.path().join("configs");
        let retired = addons.path().join("old/nested.txt");

        fs::create_dir_all(source.path().join("configs"))?;
        fs::write(source.path().join("configs/settings"), "default")?;
        fs::write(source.path().join("configs/settings.example"), "updated example")?;

        fs::create_dir_all(&configs)?;
        fs::write(configs.join("settings"), "server settings")?;
        fs::write(configs.join("settings.example"), "old example")?;
        fs::write(addons.path().join("local.txt"), "server file")?;
        fs::create_dir(addons.path().join("old"))?;
        fs::write(&retired, "obsolete")?;
        fs::write(
            addons.path().join(MANIFEST),
            r#"{"files":["configs/settings.example","old/nested.txt"]}"#,
        )?;

        let mut deployment = Deployment::new(addons.path());
        deployment.install_addons(source.path(), addons.path(), &["configs".into()])?;
        deployment.finish()?;

        assert_eq!(fs::read_to_string(configs.join("settings"))?, "server settings");
        assert_eq!(fs::read_to_string(configs.join("settings.example"))?, "updated example");
        assert_eq!(fs::read_to_string(addons.path().join("local.txt"))?, "server file");
        assert!(!addons.path().join("old").try_exists()?);

        let manifest: Manifest = serde_json::from_slice(&fs::read(addons.path().join(MANIFEST))?)?;
        assert_eq!(manifest.files, BTreeSet::from(["configs/settings.example".into()]));
        Ok(())
    }
}
