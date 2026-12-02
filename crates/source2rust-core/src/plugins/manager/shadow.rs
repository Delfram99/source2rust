use std::fs::{File, Metadata};
use std::io::{self, Write};
use std::path::Path;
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

pub(crate) fn copy_library(path: &Path) -> io::Result<(tempfile::TempPath, FileStamp)> {
    let mut source = File::open(path)?;
    let before = FileStamp::read(&source.metadata()?)?;

    let suffix = format!(".{}", path.extension().unwrap_or_default().to_string_lossy());
    let mut copy = tempfile::Builder::new()
        .prefix(".source2rust-")
        .suffix(&suffix)
        .tempfile_in(path.parent().ok_or_else(|| io::Error::other("library has no parent"))?)?;
    let count = io::copy(&mut source, &mut copy)?;
    copy.flush()?;

    let after = FileStamp::read(&source.metadata()?)?;
    if count != before.length || before != after || before != FileStamp::read(&std::fs::metadata(path)?)? {
        return Err(io::Error::other("plugin changed while copying; finish the build and retry"));
    }

    Ok((copy.into_temp_path(), before))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::discovery;

    #[test]
    fn shadow_copies_are_independent_hidden_and_removed_on_drop() {
        let directory = tempfile::tempdir().unwrap();
        let original = directory.path().join(if cfg!(windows) { "plugin.dll" } else { "plugin.so" });
        std::fs::write(&original, b"version one").unwrap();
        let (first, _) = copy_library(&original).unwrap();
        std::fs::write(&original, b"version two").unwrap();
        let (second, _) = copy_library(&original).unwrap();
        assert_ne!(first.to_path_buf(), second.to_path_buf());
        assert_eq!(std::fs::read(&first).unwrap(), b"version one");
        assert_eq!(std::fs::read(&second).unwrap(), b"version two");
        assert_eq!(discovery::discover(directory.path()).unwrap(), [original.canonicalize().unwrap()]);
        let path = first.to_path_buf();
        drop(first);
        assert!(!path.exists());
        assert!(second.exists());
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
