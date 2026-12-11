use crate::{PluginResult, sdk};
use source2rust_cs2::{error, info, warn};
use source2rust_sys::{
    Subscription,
    steamworks::{DownloadResult, Error as SteamError, Installation},
};
use std::cell::{Cell, RefCell};
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::time::Duration;

const CS2_APP_ID: u32 = 730;

#[derive(Default)]
struct Downloads {
    subscription: Option<Subscription>,
    login: Option<Subscription>,
    pending: Vec<NonZeroU64>,
    deferred: Vec<NonZeroU64>,
}

impl Downloads {
    fn defer(&mut self, id: NonZeroU64) -> Request {
        if self.pending.contains(&id) || !enqueue(&mut self.deferred, id) {
            Request::AlreadyPending
        } else {
            Request::WaitingForLogin
        }
    }
}

fn enqueue(queue: &mut Vec<NonZeroU64>, id: NonZeroU64) -> bool {
    if queue.contains(&id) {
        return false;
    }
    queue.push(id);
    true
}

fn remove(queue: &mut Vec<NonZeroU64>, id: NonZeroU64) -> bool {
    let Some(index) = queue.iter().position(|entry| *entry == id) else {
        return false;
    };
    queue.remove(index);
    true
}

thread_local! {
    static POLL_SCHEDULED: Cell<bool> = const { Cell::new(false) };
    static LOGIN_QUERY_FAILED: Cell<bool> = const { Cell::new(false) };
    static DOWNLOADS: RefCell<Downloads> = RefCell::default();
}

pub(crate) fn is_installed(id: NonZeroU64) -> PluginResult<bool> {
    Ok(sdk()?.workshop().is_installed(id)?)
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Request {
    Started,
    AlreadyPending,
    WaitingForLogin,
}

fn logged_on() -> PluginResult<bool> {
    Ok(sdk()?.steam_game_server().logged_on()?)
}

pub(super) fn download(id: NonZeroU64) -> PluginResult<Request> {
    if !logged_on()? {
        let request = DOWNLOADS.with_borrow_mut(|state| state.defer(id));
        wait_for_login();
        return Ok(request);
    }

    start_download(id)
}

pub(super) fn ready_for_queued_downloads() -> bool {
    let ready = queued_login_ready(logged_on());
    if !ready {
        wait_for_login();
    }
    ready
}

fn queued_login_ready(status: PluginResult<bool>) -> bool {
    match status {
        Ok(online) => {
            LOGIN_QUERY_FAILED.set(false);
            online
        }
        Err(error) => {
            if !LOGIN_QUERY_FAILED.replace(true) {
                warn!("Workshop requests are waiting for Steam login status: {error}");
            }
            false
        }
    }
}

pub(super) fn start_download(id: NonZeroU64) -> PluginResult<Request> {
    let sdk = sdk()?;
    let workshop = sdk.workshop();
    DOWNLOADS.with_borrow_mut(|downloads| -> PluginResult<()> {
        if downloads.subscription.is_none() {
            downloads.subscription = Some(workshop.on_download(on_download)?);
        }
        remove(&mut downloads.deferred, id);
        Ok(())
    })?;
    let request = track_request(id, || {
        if workshop.download(id)? {
            Ok(())
        } else {
            Err("Steam rejected the download request".into())
        }
    });
    schedule_poll();
    request
}

fn track_request(id: NonZeroU64, start: impl FnOnce() -> PluginResult<()>) -> PluginResult<Request> {
    if !DOWNLOADS.with_borrow_mut(|downloads| enqueue(&mut downloads.pending, id)) {
        return Ok(Request::AlreadyPending);
    }

    if let Err(error) = start() {
        DOWNLOADS.with_borrow_mut(|downloads| remove(&mut downloads.pending, id));
        return Err(error);
    }

    Ok(Request::Started)
}

fn on_download(event: DownloadResult) {
    let Some(id) = take_pending(event.app_id, event.file_id) else {
        return;
    };
    let succeeded = event.succeeded();
    crate::server_addons::completed(id, succeeded);
    if !succeeded {
        error!(
            "Steam failed to download item {id} (EResult {}, I/O failure: {})",
            event.result, event.io_failure
        );
        return;
    }
    match installation(id) {
        Ok(item) => info!("Workshop item {id} installed ({} bytes) at {}", item.bytes, item.folder.display()),
        Err(error) => warn!("Cannot read installation for item {id}: {error}"),
    }
}

pub(super) fn installed_folder(id: NonZeroU64) -> PluginResult<PathBuf> {
    Ok(installation(id)?.folder)
}

fn installation(id: NonZeroU64) -> PluginResult<Installation> {
    sdk()?
        .workshop()
        .installation(id)?
        .ok_or_else(|| format!("Steam has no installation details for item {id}").into())
}

fn take_pending(app_id: u32, file_id: u64) -> Option<NonZeroU64> {
    if app_id != CS2_APP_ID {
        return None;
    }

    let id = NonZeroU64::new(file_id)?;
    DOWNLOADS.with_borrow_mut(|downloads| remove(&mut downloads.pending, id).then_some(id))
}

fn wait_for_login() {
    if DOWNLOADS.with_borrow(|state| state.login.is_some()) {
        return;
    }
    let Ok(sdk) = sdk() else {
        schedule_poll();
        return;
    };
    let server = sdk.steam_game_server();
    match server.on_logged_on(|| source2rust_cs2::engine::next_world_update(resume_queued)) {
        Ok(subscription) => {
            DOWNLOADS.with_borrow_mut(|state| state.login = Some(subscription));
            // The session may have signed in between the initial query and registration.
            if server.logged_on().unwrap_or(false) {
                source2rust_cs2::engine::next_world_update(resume_queued);
            }
        }

        Err(SteamError::ServiceUnavailable) => (),
        Err(_) => schedule_poll(),
    }
}

fn schedule_poll() {
    if !POLL_SCHEDULED.replace(true) {
        crate::after(Duration::from_secs(1), poll);
    }
}

pub(crate) fn resume_queued() {
    crate::server_addons::apply_refresh();
    let ids = take_deferred(ready_for_queued_downloads);
    for id in ids {
        if let Err(error) = start_download(id) {
            crate::server_addons::completed(id, false);
            warn!("Cannot start deferred Workshop download {id}: {error}");
        }
    }
}

fn poll() {
    POLL_SCHEDULED.set(false);
    resume_queued();
    let first = DOWNLOADS.with_borrow(|state| state.pending.first().copied());

    if let Some(id) = first
        && let Ok(sdk) = sdk()
        && let Ok(Some((done, total))) = sdk.workshop().progress(id)
        && total > 0
    {
        let percent = 100.0 * done as f64 / total as f64;
        info!("Workshop download {id}: {done} / {total} bytes ({percent:.2}%)");
    }
    if DOWNLOADS.with_borrow(|state| !state.pending.is_empty()) {
        schedule_poll();
    } else {
        // Release the subscription outside the Steam callback.
        DOWNLOADS.with_borrow_mut(|state| state.subscription.take());
    }
}

fn take_deferred(ready: impl FnOnce() -> bool) -> Vec<NonZeroU64> {
    if DOWNLOADS.with_borrow(|state| state.deferred.is_empty()) || !ready() {
        return Vec::new();
    }
    DOWNLOADS.with_borrow_mut(|state| std::mem::take(&mut state.deferred))
}

pub(super) fn stop_tracking() {
    let downloads = DOWNLOADS.take();
    if !downloads.pending.is_empty() {
        warn!("Stopped tracking {} pending Workshop download(s).", downloads.pending.len());
    }
}

#[cfg(test)]
#[path = "../tests/unit/workshop.rs"]
mod tests;
