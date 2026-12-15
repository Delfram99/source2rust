use std::fs::{File, Metadata};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct FileStamp {
    length: u64,
    modified: SystemTime,
    created: Option<SystemTime>,
}

impl FileStamp {
    pub(super) fn read(metadata: &Metadata) -> io::Result<Self> {
        Ok(Self {
            length: metadata.len(),
            modified: metadata.modified()?,
            created: metadata.created().ok(),
        })
    }
}

pub(super) struct FileWatch {
    pub(super) current: FileStamp,
    pending: Option<FileStamp>,
    pub(super) blocked: Option<String>,
}

impl FileWatch {
    pub(super) fn new(current: FileStamp) -> Self {
        Self {
            current,
            pending: None,
            blocked: None,
        }
    }

    pub(super) fn observe(&mut self, stamp: Option<FileStamp>) -> bool {
        if stamp.is_none() || stamp == Some(self.current) {
            self.pending = None;
            self.blocked = None;
            return false;
        }

        if self.pending != stamp {
            self.pending = stamp;
            self.blocked = None;
            return false;
        }
        true
    }
}

pub(crate) struct ShadowLibrary {
    path: PathBuf,
    _directory: tempfile::TempDir,
}

impl ShadowLibrary {
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

// Keep $ORIGIN-relative paths (including ../lib) inside a private view of the
// installation. Only the branch leading to the plugin needs real directories.
#[cfg(unix)]
fn snapshot_path(root: &Path, package: &Path, installed: &Path) -> io::Result<PathBuf> {
    let package = package.canonicalize()?;
    // Keep parent-relative lookups in this private tree, away from other temp users.
    let mut image = root.join(package.strip_prefix("/").map_err(io::Error::other)?);
    std::fs::create_dir_all(&image)?;
    let relative = installed.strip_prefix(&package).map_err(io::Error::other)?;
    let mut parent = package;
    for component in relative.iter() {
        for entry in parent.read_dir()? {
            let entry = entry?;
            if entry.file_name() != component && entry.path() != root {
                std::os::unix::fs::symlink(entry.path(), image.join(entry.file_name()))?;
            }
        }
        image.push(component);
        parent.push(component);
        if parent != installed {
            std::fs::create_dir(&image)?;
        }
    }
    Ok(image)
}

#[cfg(windows)]
fn snapshot_path(root: &Path, _package: &Path, installed: &Path) -> io::Result<PathBuf> {
    let parent = installed.parent().ok_or_else(|| io::Error::other("missing library directory"))?;
    for entry in parent.read_dir()? {
        let entry = entry?;
        let path = entry.path();
        if path != installed && path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("dll")) && path.is_file() {
            let adjacent = root.join(entry.file_name());
            if std::fs::hard_link(&path, &adjacent).is_err() {
                std::fs::copy(path, adjacent)?;
            }
        }
    }
    Ok(root.join(installed.file_name().ok_or_else(|| io::Error::other("missing library filename"))?))
}

fn shadow_directory(_game_directory: &Path) -> io::Result<tempfile::TempDir> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("source2rust-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }

    let temp = std::env::temp_dir();
    #[cfg(target_os = "linux")]
    {
        use rustix::fs::{StatVfsMountFlags, statvfs};

        // dlopen needs executable mappings. Keep the fallback outside plugin discovery.
        if statvfs(&temp).is_ok_and(|fs| fs.f_flag.contains(StatVfsMountFlags::NOEXEC)) {
            let bin = _game_directory.join("addons/source2rust/bin/linuxsteamrt64");
            return builder.prefix(".source2rust-").tempdir_in(bin).map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!(
                        "{} is mounted noexec and the fallback directory is unavailable ({error}). \
                         Set TMPDIR to a writable directory on a filesystem that allows execution.",
                        temp.display()
                    ),
                )
            });
        }
    }

    builder.tempdir_in(temp)
}

pub(crate) fn copy_library(path: &Path, package: &Path) -> io::Result<(ShadowLibrary, FileStamp)> {
    copy_library_from(path, path, package)
}

pub(super) fn copy_library_from(path: &Path, installed: &Path, package: &Path) -> io::Result<(ShadowLibrary, FileStamp)> {
    let mut source = File::open(path)?;
    let before = FileStamp::read(&source.metadata()?)?;

    let directory = shadow_directory(package)?;
    let snapshot = snapshot_path(directory.path(), package, installed)?;
    let mut copy = File::create_new(&snapshot)?;
    let count = io::copy(&mut source, &mut copy)?;
    copy.flush()?;

    let after = FileStamp::read(&source.metadata()?)?;
    if count != before.length || before != after || before != FileStamp::read(&std::fs::metadata(path)?)? {
        return Err(io::Error::other("plugin changed while copying; finish the build and retry"));
    }

    Ok((
        ShadowLibrary {
            path: snapshot,
            _directory: directory,
        },
        before,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::discovery;

    #[test]
    fn shadow_copies_stay_outside_plugins_and_are_removed_on_drop() {
        let directory = tempfile::tempdir().unwrap();
        let original = directory.path().join(if cfg!(windows) { "plugin.dll" } else { "plugin.so" });
        std::fs::write(&original, b"version one").unwrap();
        let (first, _) = copy_library(&original, directory.path()).unwrap();
        std::fs::write(&original, b"version two").unwrap();
        let (second, _) = copy_library(&original, directory.path()).unwrap();
        assert_ne!(first.path(), second.path());
        assert!(!first.path().starts_with(directory.path()));
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
        assert_eq!(std::fs::read(first.path()).unwrap(), b"version one");
        assert_eq!(std::fs::read(second.path()).unwrap(), b"version two");
        assert_eq!(discovery::discover(directory.path()).unwrap(), [original.canonicalize().unwrap()]);
        let path = first.path().parent().unwrap().to_owned();
        drop(first);
        assert!(!path.exists());
        assert!(second.path().exists());
    }

    #[cfg(unix)]
    #[test]
    fn shadow_resolves_installed_relative_dependencies() {
        let package = tempfile::tempdir().unwrap();
        let plugins = package.path().join("plugins");
        std::fs::create_dir(&plugins).unwrap();
        std::fs::write(package.path().join("shared.so"), b"shared").unwrap();
        std::fs::write(plugins.join("local.so"), b"local").unwrap();
        let installed = plugins.join("plugin.so");
        std::fs::write(&installed, b"plugin").unwrap();

        let (shadow, _) = copy_library(&installed, package.path()).unwrap();
        let origin = shadow.path().parent().unwrap();
        assert_eq!(std::fs::read(origin.join("local.so")).unwrap(), b"local");
        assert_eq!(std::fs::read(origin.join("../shared.so")).unwrap(), b"shared");
    }

    #[test]
    fn watcher_waits_for_stable_changes_and_does_not_retry_the_same_binary() {
        let initial = FileStamp {
            length: 10,
            modified: SystemTime::UNIX_EPOCH,
            created: None,
        };
        let changed = FileStamp { length: 20, ..initial };
        let complete = FileStamp { length: 30, ..initial };
        let mut watch = FileWatch::new(initial);
        assert!(!watch.observe(Some(initial)));
        assert!(!watch.observe(Some(changed)));
        assert!(!watch.observe(Some(complete)));
        assert!(!watch.observe(None));
        assert!(!watch.observe(Some(complete)));
        assert!(watch.observe(Some(complete)));
        watch = FileWatch::new(complete);
        assert!(!watch.observe(Some(complete)));
        assert!(!watch.observe(Some(complete)));
        assert!(!watch.observe(Some(initial)));
        assert!(watch.observe(Some(initial)));
    }
}
