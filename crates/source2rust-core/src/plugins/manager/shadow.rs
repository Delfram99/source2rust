use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{File, Metadata};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

mod imports;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct FileStamp {
    length: u64,
    modified: SystemTime,
    created: Option<SystemTime>,
}

impl FileStamp {
    pub(super) fn for_file(path: &Path) -> Option<Self> {
        let metadata = path.metadata().ok().filter(Metadata::is_file)?;
        Self::read(&metadata).ok()
    }

    pub(super) fn read(metadata: &Metadata) -> io::Result<Self> {
        Ok(Self {
            length: metadata.len(),
            modified: metadata.modified()?,
            created: metadata.created().ok(),
        })
    }
}

// A missing candidate has no stamp until the file appears.
type ImportPaths = Vec<(PathBuf, Option<FileStamp>)>;

pub(super) struct FileWatch {
    pub(super) current: FileStamp,
    pending: Option<FileStamp>,
    pub(super) last_error: Option<String>,
    pub(super) waiting_for: Option<usize>,
    files: ImportPaths,
}

impl FileWatch {
    pub(super) fn new(current: FileStamp) -> Self {
        Self {
            current,
            pending: None,
            last_error: None,
            waiting_for: None,
            files: Vec::new(),
        }
    }

    pub(super) fn observe(&mut self, stamp: Option<FileStamp>) -> bool {
        let stamp = stamp.filter(|stamp| *stamp != self.current);
        if self.pending != stamp {
            self.pending = stamp;
            self.last_error = None;
            self.waiting_for = None;
            self.files.clear();
            return false;
        }

        // A conflict can clear either by replacing the file or by unloading its owner.
        if self.files.iter().any(|(path, before)| FileStamp::for_file(path) != *before) {
            self.files.clear();
            self.waiting_for = None;
        }
        stamp.is_some() && (self.files.is_empty() || self.waiting_for.is_some())
    }

    pub(super) fn defer(&mut self, error: ImportError) -> String {
        self.waiting_for = error.blocker;
        self.files = error.files;
        error.message
    }
}

pub(crate) struct ShadowLibrary {
    path: PathBuf,
    directory: Rc<tempfile::TempDir>,
    // Keep unresolved names too: a loaded library can mask a missing import.
    imports: BTreeMap<OsString, Import>,
}

#[derive(Default)]
struct Import {
    local: Option<LocalDependency>,
    files: ImportPaths,
}

struct LocalDependency {
    copy: PathBuf,
    // Windows keeps the first copy locked until the last consumer closes.
    owner: Rc<tempfile::TempDir>,
}

pub(super) struct ImportError {
    pub(super) message: String,
    blocker: Option<usize>,
    files: ImportPaths,
}

impl ShadowLibrary {
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn has_local_dependencies(&self) -> bool {
        self.imports.values().any(|import| import.local.is_some())
    }

    pub(super) fn share_imports<'a>(
        &mut self,
        others: impl Iterator<Item = &'a super::LoadedPlugin> + Clone,
        previous: Option<&Self>,
    ) -> Result<(), ImportError> {
        for (name, import) in &mut self.imports {
            let files = std::mem::take(&mut import.files);
            let shared = others
                .clone()
                .find_map(|plugin| plugin.shadow.imports.get(name).map(|dep| (plugin, dep.local.as_ref())));

            let Some(new) = &mut import.local else {
                // Leave system imports to the loader. A known local file may still be in transit.
                let was_local = previous
                    .and_then(|old| old.imports.get(name))
                    .is_some_and(|dep| dep.local.is_some());
                let shared_local = shared.is_some_and(|(_, dep)| dep.is_some());
                if !shared_local && (!was_local || files.is_empty()) {
                    continue;
                }

                return Err(ImportError {
                    message: format!("Missing local dependency '{}'", name.display()),
                    blocker: None,
                    files,
                });
            };

            let Some((plugin, existing)) = shared else {
                // A rollback can become the first user of a previously shared library.
                new.owner = Rc::clone(&self.directory);
                continue;
            };

            let name = name.display();
            if let Some(old) = existing {
                let same = same_contents(&new.copy, &old.copy).map_err(|error| ImportError {
                    message: format!("cannot compare {name}: {error}"),
                    blocker: None,
                    files: Vec::new(),
                })?;
                if same {
                    new.owner = Rc::clone(&old.owner);
                    continue;
                }
            }
            return Err(ImportError {
                message: format!(
                    "Conflicting dependency '{name}'; unload #{} {} first",
                    plugin.slot, plugin.info.name
                ),
                blocker: Some(plugin.id),
                files,
            });
        }
        Ok(())
    }

    // Keep the saved dependencies in place, even if the installed files are gone.
    #[cfg(target_os = "linux")]
    pub(super) fn fresh_image(mut self) -> io::Result<Self> {
        let parent = self.path.parent().ok_or_else(|| io::Error::other("missing snapshot directory"))?;
        let mut fresh = tempfile::Builder::new().suffix(".so").tempfile_in(parent)?;
        io::copy(&mut File::open(&self.path)?, &mut fresh)?;
        std::fs::remove_file(&self.path)?;
        self.path = fresh.into_temp_path().keep().map_err(|error| error.error)?;
        Ok(self)
    }
}

fn same_contents(left: &Path, right: &Path) -> io::Result<bool> {
    let mut left = File::open(left)?;
    let mut right = File::open(right)?;
    if left.metadata()?.len() != right.metadata()?.len() {
        return Ok(false);
    }

    // Bound memory use even for large native libraries.
    let (mut a, mut b) = ([0; 16 * 1024], [0; 16 * 1024]);
    loop {
        let n = left.read(&mut a)?;
        if n == 0 {
            return Ok(true);
        }
        right.read_exact(&mut b[..n])?;
        if a[..n] != b[..n] {
            return Ok(false);
        }
    }
}

// Fill in resources only after copying the plugin and its imports. No writes
// through links to the installation, including for $ORIGIN/../lib.
#[cfg(unix)]
fn link_resources(source: &Path, image: &Path, root: &Path) -> io::Result<()> {
    for entry in source.read_dir()? {
        let entry = entry?;
        let path = entry.path();
        if path == root {
            continue;
        }

        let target = image.join(entry.file_name());
        // Never follow directory links already mirrored by import discovery.
        match target.symlink_metadata() {
            Ok(meta) if meta.is_dir() => link_resources(&path, &target, root)?,
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => std::os::unix::fs::symlink(path, target)?,
            Err(error) => return Err(error),
        }
    }
    Ok(())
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

#[cfg(test)]
thread_local! {
    pub(super) static FILE_COPIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn copy_stable(path: &Path, snapshot: &Path) -> io::Result<FileStamp> {
    let mut source = File::open(path)?;
    let before = FileStamp::read(&source.metadata()?)?;

    std::fs::create_dir_all(snapshot.parent().ok_or_else(|| io::Error::other("missing snapshot directory"))?)?;
    let mut copy = File::create_new(snapshot)?;
    let count = io::copy(&mut source, &mut copy)?;
    #[cfg(test)]
    FILE_COPIES.set(FILE_COPIES.get() + 1);
    copy.flush()?;

    let after = FileStamp::read(&source.metadata()?)?;
    if count != before.length || before != after || before != FileStamp::read(&std::fs::metadata(path)?)? {
        return Err(io::Error::other("plugin changed while copying; finish the build and retry"));
    }

    Ok(before)
}

pub(crate) fn copy_library(path: &Path, package: &Path) -> io::Result<(ShadowLibrary, FileStamp)> {
    let directory = Rc::new(shadow_directory(package)?);
    #[cfg(unix)]
    let package = &package.canonicalize()?;
    // Preserve the installation depth for parent-relative $ORIGIN paths.
    #[cfg(unix)]
    let image = &directory.path().join(package.strip_prefix("/").map_err(io::Error::other)?);
    #[cfg(windows)]
    let (package, image) = (
        path.parent().ok_or_else(|| io::Error::other("missing library directory"))?,
        directory.path(),
    );

    let relative = path.strip_prefix(package).map_err(io::Error::other)?;
    let snapshot = image.join(relative);
    let stamp = copy_stable(path, &snapshot)?;
    let imports = imports::copy(package, image, relative, &directory)?;
    #[cfg(unix)]
    link_resources(package, image, directory.path())?;

    Ok((
        ShadowLibrary {
            path: snapshot,
            directory,
            imports,
        },
        stamp,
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
        watch.waiting_for = Some(42);
        assert!(!watch.observe(Some(changed)));
        assert!(watch.waiting_for.is_none());
        watch = FileWatch::new(complete);
        assert!(!watch.observe(Some(complete)));
        assert!(!watch.observe(Some(complete)));
        assert!(!watch.observe(Some(initial)));
        assert!(watch.observe(Some(initial)));
    }
}
