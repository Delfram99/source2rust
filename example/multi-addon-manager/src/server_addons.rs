use crate::{config, mounts, workshop};
use source2rust_cs2::{engine, info, warn};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::num::NonZeroU64;

#[derive(Default)]
struct Refresh {
    desired: Option<Vec<NonZeroU64>>,
    waiting: BTreeSet<NonZeroU64>,
    installed: BTreeSet<NonZeroU64>,
}

impl Refresh {
    fn request(&mut self, ids: Vec<NonZeroU64>) {
        self.waiting.retain(|id| ids.contains(id));
        self.installed.retain(|id| ids.contains(id));
        self.desired = Some(ids);
    }

    fn complete(&mut self, id: NonZeroU64, success: bool) -> bool {
        if !self.waiting.remove(&id) {
            return false;
        }
        if success {
            self.installed.insert(id);
        }
        self.waiting.is_empty() && !self.installed.is_empty()
    }

    fn take_installed(&mut self) -> BTreeSet<NonZeroU64> {
        if self.desired.is_none() && self.waiting.is_empty() {
            std::mem::take(&mut self.installed)
        } else {
            BTreeSet::new()
        }
    }
}

thread_local! {
    static SCHEDULED: Cell<bool> = const { Cell::new(false) };
    static REFRESH: RefCell<Refresh> = RefCell::default();
}

pub(crate) fn refresh() {
    request_configured();
    schedule_refresh();
}

pub(super) fn refresh_on_map_start() {
    request_configured();
    apply_refresh();
}

fn request_configured() {
    REFRESH.with_borrow_mut(|plan| plan.request(config::get().server.ids()));
}

fn schedule_refresh() {
    if !SCHEDULED.replace(true) {
        source2rust_cs2::engine::next_world_update(|| {
            SCHEDULED.set(false);
            apply_refresh();
        });
    }
}

pub(crate) fn completed(id: NonZeroU64, success: bool) {
    if REFRESH.with_borrow_mut(|plan| plan.complete(id, success)) {
        schedule_refresh();
    }
}

pub(crate) fn apply_refresh() {
    let needs_steam = REFRESH.with_borrow(|plan| plan.desired.as_ref().is_some_and(|ids| !ids.is_empty()));
    if needs_steam && !workshop::ready_for_queued_downloads() {
        return;
    }

    if let Some(desired) = REFRESH.with_borrow_mut(|plan| plan.desired.take()) {
        mount_configured(desired);
    }

    let installed = REFRESH.with_borrow_mut(Refresh::take_installed);
    if installed.is_empty() {
        return;
    }

    // Keep configured precedence when a new VPK must be mounted before level precache.
    if installed.iter().any(|&id| !mounts::owns(id)) {
        remount(config::get().server.ids(), |_, _| {});
        if !installed.iter().any(|&id| mounts::owns(id)) {
            return;
        }
    }
    if let Err(error) = engine::reload_current_map() {
        warn!("Cannot reload the map after installing its addons: {error}");
    }
}

fn mount_configured(desired: Vec<NonZeroU64>) {
    let force = config::get().force_download.get_bool();
    let previous = REFRESH.with_borrow_mut(|plan| std::mem::take(&mut plan.waiting));

    remount(desired, |id, installed| {
        if installed {
            if previous.contains(&id) && mounts::owns(id) {
                REFRESH.with_borrow_mut(|plan| plan.installed.insert(id));
            }
            if !force {
                return;
            }
        } else {
            REFRESH.with_borrow_mut(|plan| plan.waiting.insert(id));
        }

        if let Err(error) = workshop::start_download(id) {
            completed(id, false);
            warn!("Cannot download configured addon {id}: {error}");
        }
    });
}

fn remount(desired: Vec<NonZeroU64>, mut on_item: impl FnMut(NonZeroU64, bool)) {
    mounts::unmount_all();
    let map = engine::current_map_workshop_id();

    for id in desired {
        if Some(id) == map {
            continue;
        }

        let installed = match workshop::is_installed(id) {
            Ok(installed) => installed,
            Err(error) => {
                warn!("Cannot read Workshop state for {id}: {error}");
                continue;
            }
        };
        if installed {
            match mounts::mount(id) {
                Ok(()) => info!("Mounted configured Workshop item {id}"),
                Err(error) => warn!("Cannot mount configured addon {id}: {error}"),
            }
        }

        on_item(id, installed);
    }
}

#[cfg(test)]
#[path = "../tests/unit/server_addons.rs"]
mod tests;
