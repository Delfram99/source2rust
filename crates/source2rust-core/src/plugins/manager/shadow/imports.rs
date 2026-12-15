use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use object::read::ReadCache;

use super::{Import, LocalDependency, copy_stable};

#[cfg(unix)]
fn local_imports(data: &ReadCache<File>, origin: &Path, inherited: &mut Vec<PathBuf>) -> Vec<(OsString, Vec<PathBuf>)> {
    use object::{LittleEndian, elf, read::elf::FileHeader};
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

    // Read the dynamic table without loading the plugin's symbol tables.
    let Ok(table) = elf::FileHeader64::<LittleEndian>::parse(data)
        .and_then(|header| header.sections(header.endian()?, data))
        .and_then(|sections| sections.dynamic_table(LittleEndian, data))
    else {
        return Vec::new();
    };

    // Only follow plugin-relative paths. System libraries stay with the loader.
    let runpath = table.iter().find(|d| d.tag == elf::DT_RUNPATH);
    let search = runpath.or_else(|| table.iter().find(|d| d.tag == elf::DT_RPATH));
    let dirs: Vec<_> = search
        .and_then(|d| table.string(d).ok())
        .unwrap_or_default()
        .split(|&b| b == b':')
        .filter_map(|bytes| {
            let path = Path::new(OsStr::from_bytes(bytes));
            let suffix = path.strip_prefix("$ORIGIN").or_else(|_| path.strip_prefix("${ORIGIN}")).ok()?;
            Some(origin.join(suffix))
        })
        .collect();

    // RUNPATH is private to this object. RPATH also applies to its children,
    // with $ORIGIN already resolved against the object that declared it.
    let search_dirs = if runpath.is_some() {
        &dirs
    } else {
        inherited.splice(..0, dirs);
        &*inherited
    };

    table
        .iter()
        .filter(|d| d.tag == elf::DT_NEEDED)
        .filter_map(|d| table.string(d).ok())
        .filter(|name| !name.contains(&b'/'))
        .map(|name| {
            let name = OsStr::from_bytes(name);
            (name.to_owned(), search_dirs.iter().map(|dir| dir.join(name)).collect())
        })
        .collect()
}

// $ORIGIN/.. follows directory links before stepping up. Keep those links
// inside the snapshot so rollback never needs the installed directories.
#[cfg(unix)]
fn mirror_import(package: &Path, image: &Path, relative: &Path) -> io::Result<Option<PathBuf>> {
    let (Some(parent), Some(file)) = (relative.parent(), relative.file_name()) else {
        return Ok(None);
    };
    let mut dir = PathBuf::new();
    for part in parent {
        if part == ".." {
            if !dir.pop() {
                return Ok(None);
            }
            continue;
        }

        dir.push(part);
        let source = package.join(&dir);
        if source.is_symlink() {
            let resolved = source.canonicalize()?;
            let Ok(target) = resolved.strip_prefix(package) else {
                return Ok(None);
            };
            let link = image.join(&dir);
            if !link.is_symlink() {
                std::os::unix::fs::symlink(image.join(target), link)?;
            }
            dir = target.to_owned();
        }
        std::fs::create_dir_all(image.join(&dir))?;
    }

    Ok(Some(dir.join(file)))
}

#[cfg(windows)]
fn local_imports(data: &ReadCache<File>, origin: &Path, _inherited: &mut Vec<PathBuf>) -> Vec<(OsString, Vec<PathBuf>)> {
    use object::read::pe::PeFile64;

    // Leave malformed images to LoadLibrary so it reports the native error.
    let Ok(Some(imports)) = PeFile64::parse(data).and_then(|pe| pe.import_table()) else {
        return Vec::new();
    };
    let Ok(entries) = imports.descriptors() else { return Vec::new() };
    entries
        .flatten()
        .filter_map(|entry| str::from_utf8(imports.name(entry.name.get(object::LittleEndian)).ok()?).ok())
        .filter(|name| !name.contains(['/', '\\', ':']) && Path::new(name).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("dll")))
        .map(|name| (OsString::from(name.to_ascii_lowercase()), vec![origin.join(name)]))
        .collect()
}

pub(super) fn copy(
    package: &Path,
    image: &Path,
    plugin: &Path,
    directory: &Rc<tempfile::TempDir>,
) -> io::Result<BTreeMap<OsString, Import>> {
    let mut imports = BTreeMap::<OsString, Import>::new();
    let mut pending = vec![(plugin.to_owned(), Vec::new())];
    while let Some((relative, mut inherited)) = pending.pop() {
        let data = ReadCache::new(File::open(image.join(&relative))?);
        let mut origin = package.join(&relative);
        origin.pop();

        for (name, candidates) in local_imports(&data, &origin, &mut inherited) {
            let entry = imports.entry(name).or_default();
            if entry.local.is_some() {
                continue;
            }

            // A missing file earlier in the search order can later become the selected import.
            let source = candidates.into_iter().find_map(|path| {
                if path.is_file() {
                    return Some(path);
                }
                entry.files.push((path, None));
                None
            });
            let Some(source) = source else { continue };
            let Ok(relative) = source.strip_prefix(package) else { continue };
            #[cfg(windows)]
            let relative = relative.to_owned();
            #[cfg(unix)]
            if !source.canonicalize()?.starts_with(package) {
                continue;
            }
            #[cfg(unix)]
            let Some(relative) = mirror_import(package, image, relative)? else {
                continue;
            };

            // The snapshot also tracks visited libraries, including cycles.
            let target = image.join(&relative);
            if target.exists() {
                continue;
            }

            let stamp =
                copy_stable(&source, &target).map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", source.display())))?;
            entry.files.push((source, Some(stamp)));
            entry.local = Some(LocalDependency {
                copy: target,
                owner: Rc::clone(directory),
            });
            pending.push((relative, inherited.clone()));
        }
    }
    Ok(imports)
}
