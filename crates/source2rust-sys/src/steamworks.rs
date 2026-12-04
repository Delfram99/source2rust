//! Steam session and Workshop services for dedicated servers.
//!
//! Use [`Sdk::steam_game_server`] and [`Sdk::workshop`] on the game thread.
//! CS2 owns the Steam session and dispatches notifications. After Steam API activation,
//! register [`GameServer::on_logged_on`] and check [`GameServer::logged_on`] to cover
//! late loads. Drop subscriptions on deactivation and register again on activation.
//!
//! ```no_run
//! use source2rust_sys::{Sdk, Subscription};
//! use std::num::NonZeroU64;
//!
//! fn download(sdk: &Sdk, item: NonZeroU64) -> Result<Subscription, Box<dyn std::error::Error>> {
//!     let workshop = sdk.workshop();
//!     let subscription = workshop.on_download(move |event| {
//!         if event.app_id == 730 && event.file_id == item.get() && event.succeeded() {
//!             // The installed files are ready.
//!         }
//!     })?;
//!     if !workshop.download(item)? {
//!         return Err("Steam declined the request".into());
//!     }
//!     Ok(subscription)
//! }
//! ```
//!
//! Keep the returned [`crate::Subscription`] until completion. Steam also reports
//! downloads requested by other callers, so match both the app and item IDs.

mod callbacks;
mod error;
mod game_server;
mod workshop;

use crate::Sdk;

pub use error::Error;
pub use game_server::GameServer;
pub use workshop::{DownloadResult, Installation, Workshop};

impl Sdk {
    /// Accesses the dedicated server's Steam session and sign-in notifications.
    pub fn steam_game_server(&self) -> GameServer<'_> {
        GameServer { sdk: self }
    }

    /// Accesses Steam Workshop downloads and local installations.
    pub fn workshop(&self) -> Workshop<'_> {
        Workshop { sdk: self }
    }
}

// Safe service calls must not resolve or call a native function after the host unloads.
fn check_session(sdk: &Sdk) -> Result<(), Error> {
    sdk.check_session().map_err(|_| Error::ServiceUnavailable)
}
