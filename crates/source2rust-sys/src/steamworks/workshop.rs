//! Workshop item downloads, progress, installation data and completion notifications.

use super::{Error, callbacks::subscribe, check_session};
use crate::{CallError, ConstObject, Sdk, Subscription, api, types};
use std::ffi::CStr;
use std::num::NonZeroU64;
use std::path::PathBuf;

/// The directory and size of an installed Workshop item.
#[derive(Debug)]
pub struct Installation {
    pub folder: PathBuf,
    pub bytes: u64,
}

/// A game-server download notification. Steam also reports downloads requested by other callers.
#[derive(Clone, Copy, Debug)]
pub struct DownloadResult {
    pub app_id: u32,
    pub file_id: u64,
    pub result: i64,
    pub io_failure: bool,
}

impl DownloadResult {
    /// # Safety
    /// The event must remain initialized and readable on the game thread throughout the call.
    unsafe fn read(event: ConstObject<'_, types::DownloadItemResult_t>, io_failure: bool) -> Result<Self, CallError> {
        // SAFETY: the caller guarantees the three fields belong to the same live event.
        unsafe {
            Ok(Self {
                app_id: event.app_id()?,
                file_id: event.published_file_id()?,
                result: i64::from(event.result()?),
                io_failure,
            })
        }
    }

    /// Whether Steam completed the download successfully.
    pub fn succeeded(self) -> bool {
        !self.io_failure && self.result == i64::from(api::e_result::K_E_RESULT_OK)
    }
}

/// Access to Steam's game-server UGC interface on the game thread.
pub struct Workshop<'a> {
    pub(super) sdk: &'a Sdk,
}

impl Workshop<'_> {
    fn ugc(&self) -> Result<api::SteamUGC<'_>, Error> {
        check_session(self.sdk)?;

        // SAFETY: the calling thread owns the SDK handle. Callers use the interface synchronously.
        unsafe { api::steam_game_server_ugc(self.sdk)? }.ok_or(Error::ServiceUnavailable)
    }

    /// Requests installation or update. A true return means Steam accepted the asynchronous request.
    pub fn download(&self, id: NonZeroU64) -> Result<bool, Error> {
        // SAFETY: this operation takes a published file ID by value.
        Ok(unsafe { self.ugc()?.download_item(id.get(), false)? })
    }

    /// Downloaded and total bytes, while Steam has progress information.
    pub fn progress(&self, id: NonZeroU64) -> Result<Option<(u64, u64)>, Error> {
        let (mut downloaded, mut total) = (0, 0);

        // SAFETY: both out parameters are live for the synchronous query.
        let active = unsafe { self.ugc()?.item_download_info(id.get(), &mut downloaded, &mut total)? };
        Ok(active.then_some((downloaded, total)))
    }

    /// Whether a local installation exists, including an item awaiting an update.
    pub fn is_installed(&self, id: NonZeroU64) -> Result<bool, Error> {
        const INSTALLED: u32 = 4; // Steamworks k_EItemStateInstalled.

        // SAFETY: this operation takes a published file ID by value.
        Ok(unsafe { self.ugc()?.item_state(id.get())? } & INSTALLED != 0)
    }

    /// Local installation metadata, when available.
    pub fn installation(&self, id: NonZeroU64) -> Result<Option<Installation>, Error> {
        let mut folder = [0u8; 4096];
        let (mut bytes, mut updated) = (0, 0);

        // SAFETY: Steam receives the full buffer capacity and valid output pointers.
        let installed = unsafe {
            self.ugc()?
                .item_install_info(id.get(), &mut bytes, folder.as_mut_ptr().cast(), folder.len() as u32, &mut updated)?
        };
        if !installed {
            return Ok(None);
        }

        let path = CStr::from_bytes_until_nul(&folder).map_err(|_| Error::InvalidInstallPath)?;
        if path.is_empty() {
            return Err(Error::InvalidInstallPath);
        }

        #[cfg(unix)]
        let folder = {
            use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
            OsStr::from_bytes(path.to_bytes()).into()
        };
        #[cfg(windows)]
        let folder = path.to_str().map_err(|_| Error::InvalidInstallPath)?.into();

        Ok(Some(Installation { folder, bytes }))
    }

    /// Observes all game-server Workshop download results on the game thread. Keep the returned handle alive.
    pub fn on_download(&self, handler: impl Fn(DownloadResult) + 'static) -> Result<Subscription, Error> {
        self.ugc()?;
        let sdk = self.sdk.clone();

        for field in [
            "download_item_result_t::m_un_app_id",
            "download_item_result_t::m_n_published_file_id",
            "download_item_result_t::m_e_result",
        ] {
            // SAFETY: these are generated operation names for the target game. Check before accepting the subscription.
            unsafe { sdk.check(field)? };
        }

        subscribe(
            move |event: *const types::DownloadItemResult_t, io_failure| {
                // SAFETY: a non-null event is borrowed from Steam until this callback returns.
                let Some(event) = (unsafe { ConstObject::from_raw(&sdk, event) }) else {
                    let _ = source2rust_host::log(source2rust_abi::LOG_ERROR, "Steam returned an empty download notification");
                    return;
                };

                // SAFETY: copy the fields while the native event is still live.
                match unsafe { DownloadResult::read(event, io_failure) } {
                    Ok(result) => handler(result),
                    Err(error) => {
                        let _ = source2rust_host::log(
                            source2rust_abi::LOG_ERROR,
                            &format!("Cannot read Steam download notification: {error}"),
                        );
                    }
                }
            },
            |call, data, release| {
                // SAFETY: subscribe pairs the typed callback with its userdata and release function.
                unsafe { api::DownloadItemResultT::subscribe(self.sdk, Some(call), data, Some(release)) }
            },
        )
    }
}
