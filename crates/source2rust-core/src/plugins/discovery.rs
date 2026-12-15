use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use object::read::{NameOrOrdinal, Object, ReadCache};

pub(super) fn discover(directory: &Path) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(directory)?;
    let root = directory.canonicalize()?;
    let mut directories = vec![root.clone()];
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
                let name = entry.file_name();
                if directory == root
                    && (name == super::BINDINGS_DIRECTORY || (cfg!(windows) && name.eq_ignore_ascii_case(super::BINDINGS_DIRECTORY)))
                {
                    continue;
                }
                directories.push(path);
            } else if metadata.is_file() && is_library(&path) && exports_plugin_entry(&path).unwrap_or(true) {
                libraries.push(path);
            }
        }
    }

    libraries.sort();

    Ok(libraries)
}

// Reload already knows the file. Check its path without following links
// introduced in a parent directory since the last discovery.
pub(super) fn is_installed_file(root: &Path, path: &Path) -> bool {
    for part in path.ancestors() {
        let Ok(metadata) = fs::symlink_metadata(part) else { return false };
        if is_link(&metadata) || (part == path && !metadata.is_file()) {
            return false;
        }
        if part == root {
            return true;
        }
    }

    false
}

// Skip dependencies without running their initializers. If inspection fails,
// keep the candidate so the normal loader can report the underlying error.
pub(super) fn exports_plugin_entry(path: &Path) -> Option<bool> {
    let data = ReadCache::new(fs::File::open(path).ok()?);
    let file = object::File::parse(&data).ok()?;

    for export in file.exports().ok()? {
        if export.ok()?.name() == NameOrOrdinal::Name(super::PLUGIN_ENTRY.to_bytes()) {
            return Some(true);
        }
    }

    Some(false)
}

fn is_library(path: &Path) -> bool {
    if path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with(".source2rust-"))
    {
        return false;
    }

    let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
        return false;
    };

    if cfg!(windows) {
        extension.eq_ignore_ascii_case("dll")
    } else {
        extension == "so"
    }
}

fn equal(value: &str, selector: &str) -> bool {
    if cfg!(windows) {
        value.eq_ignore_ascii_case(selector)
    } else {
        value == selector
    }
}

pub(super) fn matches_file(directory: &Path, path: &Path, selector: &str) -> bool {
    let selector = selector.replace('\\', "/");
    let relative = path.strip_prefix(directory).unwrap_or(path).to_string_lossy().replace('\\', "/");
    let file = path.file_name().unwrap_or_default().to_string_lossy();
    equal(&relative, &selector) || equal(&file, &selector)
}

pub(super) fn matches_stem(path: &Path, selector: &str) -> bool {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    equal(&stem, selector) || (!cfg!(windows) && stem.strip_prefix("lib").is_some_and(|value| equal(value, selector)))
}

pub(super) fn is_link(metadata: &fs::Metadata) -> bool {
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
