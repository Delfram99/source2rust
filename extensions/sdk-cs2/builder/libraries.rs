use std::error::Error;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SdkLibraries {
    windows: Vec<String>,
    linux: Vec<String>,
}

impl SdkLibraries {
    pub fn resolve(&self, sdk: &Path, platform: &str) -> Result<Vec<PathBuf>, Box<dyn Error>> {
        let (directory, names) = match platform {
            "windows" => (sdk.join("lib/public/win64"), &self.windows),
            "linux" => (sdk.join("lib/linux64"), &self.linux),
            _ => return Err(format!("unsupported SDK library platform: {platform}").into()),
        };

        if names.is_empty() {
            return Ok(Vec::new());
        }

        let root = directory.canonicalize()?;
        let mut paths = Vec::with_capacity(names.len());
        for name in names {
            paths.push(resolve_library(&directory, &root, platform, name)?);
        }

        if platform == "linux" {
            check_shared_basenames(&directory, &paths)?;
        }

        Ok(paths)
    }
}

fn resolve_library(directory: &Path, root: &Path, platform: &str, name: &str) -> Result<PathBuf, Box<dyn Error>> {
    if name.split('/').any(|part| part.is_empty() || part == "." || part == "..")
        || !name.chars().all(|ch| ch.is_alphanumeric() || " _-+./".contains(ch))
    {
        return Err(format!("invalid SDK library path for {platform}: {name:?}").into());
    }

    let path = directory.join(name);
    let supported = match platform {
        "windows" => path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("lib")),
        _ => path.extension().is_some_and(|ext| ext == "a") || is_linux_shared(&path),
    };
    if !supported {
        return Err(format!("unsupported SDK library file for {platform}: {name}").into());
    }
    if !path.is_file() {
        return Err(format!("SDK library does not exist: {}", path.display()).into());
    }
    if !path.canonicalize()?.starts_with(root) {
        return Err(format!("SDK library is outside {}: {name}", directory.display()).into());
    }

    Ok(path)
}

// ELF links these libraries by basename. Each search directory must resolve it to the same file.
fn check_shared_basenames(directory: &Path, paths: &[PathBuf]) -> Result<(), Box<dyn Error>> {
    let shared = paths.iter().filter(|path| is_linux_shared(path));
    let directories = std::iter::once(directory).chain(shared.clone().filter_map(|p| p.parent()));

    for path in shared {
        let file = path.file_name().expect("shared library has a basename");
        let selected = path.canonicalize()?;

        for search in directories.clone() {
            let candidate = search.join(file);
            if candidate.is_file() && candidate.canonicalize()? != selected {
                return Err(format!("ambiguous SDK library: {} and {}", path.display(), candidate.display()).into());
            }
        }
    }

    Ok(())
}

pub fn is_linux_shared(path: &Path) -> bool {
    let Some((stem, suffix)) = path
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.rsplit_once(".so"))
    else {
        return false;
    };

    !stem.is_empty()
        && (suffix.is_empty()
            || suffix.strip_prefix('.').is_some_and(|version| {
                version
                    .split('.')
                    .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
            }))
}
