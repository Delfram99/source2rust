use crate::{PluginResult, workshop};
use source2rust_cs2::warn;
use source2rust_sys::{
    api,
    filesystem::{Position, Priority},
};
use std::cell::RefCell;
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};

struct Mount {
    id: NonZeroU64,
    path: PathBuf,
}

thread_local! {
    static MOUNTS: RefCell<Vec<Mount>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn mounted_ids() -> Vec<NonZeroU64> {
    MOUNTS.with_borrow(|mounts| mounts.iter().map(|mount| mount.id).collect())
}

pub(super) fn owns(id: NonZeroU64) -> bool {
    MOUNTS.with_borrow(|mounts| mounts.iter().any(|mount| mount.id == id))
}

pub(super) fn mount(id: NonZeroU64) -> PluginResult<()> {
    if owns(id) {
        return Err(format!("Workshop item {id} is already mounted by this plugin").into());
    }

    let folder = workshop::installed_folder(id)?;
    mount_at(id, archive_path(&folder, id)?)
}

fn mount_at(id: NonZeroU64, path: PathBuf) -> PluginResult<()> {
    let sdk = crate::sdk()?;
    let paths = sdk.search_paths(c"GAME");
    if paths.contains(&path)? {
        return Err(format!("The engine already has a GAME search path for item {id}").into());
    }

    // SAFETY: this game-thread callback checks that an owned path can be removed on unload.
    unsafe {
        sdk.check("file_system::remove_search_path")?;
    }
    paths.add(&path, Position::Head, Priority::Vpk)?;

    // AddSearchPath returns void. Keep the path for cleanup even if the
    // subsequent lookup fails to read the engine's search list.
    let mounted = paths.contains(&path);
    MOUNTS.with_borrow_mut(|mounts| mounts.push(Mount { id, path }));

    let error = match mounted {
        Ok(true) => return Ok(()),
        Ok(false) => format!("The engine did not add the VPK for item {id} to GAME").into(),
        Err(error) => error.into(),
    };

    unmount(id)?;
    Err(error)
}

fn archive_path(folder: &Path, id: NonZeroU64) -> PluginResult<PathBuf> {
    let base = folder.join(format!("{id}.vpk"));
    let index = folder.join(format!("{id}_dir.vpk"));

    // Source 2 appends "_dir" itself for split archives.
    if base.is_file() || index.is_file() {
        return Ok(base);
    }

    Err(format!("No {id}.vpk or {id}_dir.vpk in {}", folder.display()).into())
}

fn owned_path(id: NonZeroU64) -> Option<PathBuf> {
    MOUNTS.with_borrow(|mounts| mounts.iter().find(|mount| mount.id == id).map(|mount| mount.path.clone()))
}

pub(super) fn unmount(id: NonZeroU64) -> PluginResult<()> {
    let Some(path) = owned_path(id) else {
        return Err(format!("Workshop item {id} is not mounted by this plugin").into());
    };

    let sdk = crate::sdk()?;
    let paths = sdk.search_paths(c"GAME");
    if !paths.remove(&path)? && paths.contains(&path)? {
        return Err(format!("The engine could not remove the GAME search path for {id}").into());
    }

    MOUNTS.with_borrow_mut(|mounts| mounts.retain(|mount| mount.id != id));

    Ok(())
}

pub(super) fn unmount_all() {
    for id in mounted_ids().into_iter().rev() {
        if let Err(error) = unmount(id) {
            warn!("Cannot unmount Workshop item {id}: {error}");
        }
    }
}

pub(crate) fn print_search_paths() -> PluginResult<()> {
    let sdk = crate::sdk()?;

    // SAFETY: the filesystem is borrowed for this server-console call only.
    unsafe { api::FileSystem::get(&sdk)?.print_search_paths()? };

    Ok(())
}

#[cfg(test)]
#[path = "../tests/unit/mounts.rs"]
mod tests;
