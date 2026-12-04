//! Dedicated-server Steam session and connection notifications.

use crate::{Error, Subscription, callbacks::subscribe};
use source2rust_sys::{CallError, Sdk, api, types};

/// Steam sign-in status and notifications for the dedicated server.
pub struct GameServer<'a> {
    pub(super) sdk: &'a Sdk,
}

impl GameServer<'_> {
    fn interface(&self) -> Result<Option<api::SteamGameServer<'_>>, CallError> {
        // SAFETY: this view borrows the game-thread SDK. Each operation uses the current session.
        unsafe { api::steam_game_server(self.sdk) }
    }

    /// Whether the dedicated server is signed in to Steam. Returns false before activation.
    pub fn logged_on(&self) -> Result<bool, Error> {
        let Some(server) = self.interface()? else { return Ok(false) };
        // SAFETY: the session was obtained for this synchronous game-thread query.
        Ok(unsafe { server.b_logged_on()? })
    }

    /// Observes successful Steam sign-ins. Query [`Self::logged_on`] as well when registering late.
    pub fn on_logged_on(&self, handler: impl Fn() + 'static) -> Result<Subscription, Error> {
        self.interface()?.ok_or(Error::ServiceUnavailable)?;
        subscribe(
            move |_: *const types::SteamServersConnected_t, failed| {
                if !failed {
                    handler();
                }
            },
            |call, data, release| {
                // SAFETY: subscribe pairs the typed callback with its userdata and release function.
                unsafe { api::SteamServersConnectedT::subscribe(self.sdk, Some(call), data, Some(release)) }
            },
        )
    }
}
