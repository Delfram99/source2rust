use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub(super) fn discover(directory: &Path) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(directory)?;
    let mut directories = vec![directory.canonicalize()?];
    let mut libraries = Vec::new();

    while let Some(directory) = directories.pop() {
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) => {
                log::error!("Cannot read plugin directory '{}': {error}", directory.display());
                continue;
            }
        };

        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    log::error!("Cannot read entry in '{}': {error}", directory.display());
                    continue;
                }
            };
            let path = entry.path();
            let metadata = match fs::symlink_metadata(&path) {
                Ok(metadata) => metadata,
                Err(error) => {
                    log::error!("Cannot inspect '{}': {error}", path.display());
                    continue;
                }
            };

            if is_link(&metadata) {
                continue;
            }

            if metadata.is_dir() {
                directories.push(path);
            } else if metadata.is_file() && is_library(&path) {
                libraries.push(path);
            }
        }
    }

    libraries.sort();
    Ok(libraries)
}

fn is_library(path: &Path) -> bool {
    let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
        return false;
    };

    if cfg!(windows) {
        extension.eq_ignore_ascii_case("dll")
    } else {
        extension == "so"
    }
}

fn is_link(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}
