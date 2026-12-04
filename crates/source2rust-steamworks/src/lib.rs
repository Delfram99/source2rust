#![doc = include_str!("../README.md")]

mod callbacks;
mod error;
mod game_server;
mod workshop;

use source2rust_sys::Sdk;
use std::rc::Rc;

pub use error::Error;
pub use game_server::GameServer;
pub use source2rust_sys::{CallError, ConnectError, Subscription};
pub use workshop::{DownloadResult, Installation, Workshop};

/// Game-thread access to the Steamworks interfaces owned by the dedicated server.
/// Clones share the same Sys operation cache. Each service borrows this context
/// and obtains the current native interface when an operation needs it.
#[derive(Clone)]
pub struct Steamworks {
    sdk: Rc<Sdk>,
}

impl Steamworks {
    /// Connects to the bundled SDK extension. The Steam session may activate later.
    pub fn connect() -> Result<Self, ConnectError> {
        Ok(Self {
            sdk: Rc::new(Sdk::connect()?),
        })
    }

    /// Accesses the server's Steam session and sign-in notifications.
    pub fn game_server(&self) -> GameServer<'_> {
        GameServer { sdk: &self.sdk }
    }

    /// Accesses Workshop downloads and local installations.
    pub fn workshop(&self) -> Workshop<'_> {
        Workshop { sdk: &self.sdk }
    }
}
