//! Player state, game operations and network statistics.
//!
//! # Controllers, pawns and identity
//!
//! [`CCSPlayerController`] stores a client slot and its full controller handle.
//! It implements the shared [`Player`] trait and dereferences to the generated
//! [controller wrapper](crate::schema::wrappers::CCSPlayerController). Network/client
//! methods are on `Player`; schema fields and engine gameplay methods are on the wrapper.
//!
//! A controller is not its pawn. [`CCSPlayerController::pawn_handle`] refers to the
//! game pawn; [`CCSPlayerController::current_pawn`] may instead return an observer
//! pawn. Either can be absent during a connection or transition. Cloning a wrapper
//! does not keep the player connected, and saved slots can be reused by another client.
//!
//! # Inspect a player
//!
//! ```no_run
//! use source2rust_cs2::{CCSPlayerController, players::{NetworkFlow, Player}};
//!
//! fn inspect(player: &CCSPlayerController) {
//!     let latency_ms = player.avg_latency() * 1000.0;
//!     let loss = player.avg_loss(NetworkFlow::Incoming);
//!     source2rust_cs2::info!("Latency: {latency_ms} ms, incoming packet loss: {loss}");
//!     if let Some(pawn) = player.pawn_handle().and_then(|handle| handle.get()) {
//!         source2rust_cs2::info!("Health: {}", pawn.health());
//!     }
//! }
//! ```
//!
//! # Change gameplay state
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! fn give_weapon(player: &CCSPlayerController) {
//!     if player.pawn_handle().and_then(|handle| handle.get()).is_none() {
//!         return;
//!     }
//!     let weapon = player.give_named_item("weapon_ak47");
//!     if let Some(weapon) = weapon.and_then(|entity| entity.cast()) {
//!         player.select_weapon(&weapon);
//!     }
//! }
//! ```
//!
//! Team changes, respawn and inventory methods invoke engine operations; they are
//! not equivalent to writing a schema field. See the method's documentation before
//! choosing `change_team` versus `switch_team`.
//!
//! # Voice and targeting
//!
//! [`VoiceFlags`] and [`ListenOverride`] document directional voice routing and its
//! precedence rules. Command player selection, ambiguity and immunity are documented
//! in [`crate::commands::targeting`]. All engine access belongs on the game thread.

mod gameplay;
pub mod voice;

use source2rust_host::players as host;

use crate::expect_api;
use crate::schema::wrappers::CBasePlayerPawn;

pub use source2rust_sdk::players::{NetworkFlow, Player, ban_identity, count, max_players};
pub use voice::{ListenOverride, VoiceFlags};

/// Requests a disconnect by Steam network connection handle, including during signon before a controller exists.
/// Runs at the next world update. A closed or replaced connection is skipped. Use a game-server
/// connection from a direct message recipient. The engine receives the reason and diagnostic detail.
pub fn disconnect_connection(
    connection: std::num::NonZeroU32,
    reason: crate::schema::enums::ENetworkDisconnectionReason,
    detail: &str,
) -> Result<(), crate::ApiError> {
    host::disconnect_connection(connection, reason.0, detail)
}

/// Iterates connected players with a controller, including bots, without allocating a list.
/// Slots are checked as the iterator advances.
pub fn iter() -> impl Iterator<Item = CCSPlayerController> {
    (0..max_players())
        .filter(|&slot| expect_api(host::is_connected(slot), "players::iter"))
        .filter_map(CCSPlayerController::from_slot)
}

/// CS2 player facade preserving slot and full controller identity, with typed schema access.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct CCSPlayerController {
    slot: i32,
    handle: i32,
    inner: crate::schema::wrappers::CCSPlayerController,
}

impl CCSPlayerController {
    /// Resolves the current controller for a zero-based client slot.
    pub fn from_slot(slot: i32) -> Option<Self> {
        let handle = host::get_controller_handle(slot).ok()??;

        Some(Self {
            slot,
            handle,
            inner: crate::schema::wrappers::CCSPlayerController::new(source2rust_host::schema::SchemaObject::from_entity(handle)),
        })
    }

    /// Returns the saved client slot; slots can be reused after disconnect.
    pub fn slot(&self) -> i32 {
        self.slot
    }

    /// Returns the full controller handle, including its serial number.
    pub fn handle(&self) -> i32 {
        self.handle
    }

    /// Whether the current slot still resolves to this controller identity.
    pub fn is_valid(&self) -> bool {
        self.checked_slot().is_ok()
    }

    /// Returns the player-pawn handle when available; this may differ from the current observer pawn.
    #[track_caller]
    pub fn pawn_handle(&self) -> Option<crate::schema::EntityHandle<crate::schema::wrappers::CCSPlayerPawn>> {
        expect_api(self.checked_slot().and_then(host::get_pawn_handle), "player::pawn_handle").map(crate::schema::EntityHandle::new)
    }

    /// Returns the current pawn handle, including an observer pawn where applicable.
    #[track_caller]
    pub fn current_pawn_handle(&self) -> Option<crate::schema::EntityHandle<CBasePlayerPawn>> {
        expect_api(
            self.checked_slot().and_then(host::get_current_pawn_handle),
            "player::current_pawn_handle",
        )
        .map(crate::schema::EntityHandle::new)
    }

    /// Resolves the currently controlled pawn, including observer pawns, if available.
    pub fn current_pawn(&self) -> Option<CBasePlayerPawn> {
        self.current_pawn_handle().and_then(|handle| handle.get())
    }
}

impl core::ops::Deref for CCSPlayerController {
    type Target = crate::schema::wrappers::CCSPlayerController;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl core::fmt::Debug for CCSPlayerController {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("CCSPlayerController")
            .field("slot", &self.slot)
            .field("handle", &self.handle)
            .finish()
    }
}

impl Player for CCSPlayerController {
    fn from_slot(slot: i32) -> Option<Self> {
        Self::from_slot(slot)
    }

    fn slot(&self) -> i32 {
        self.slot
    }

    fn handle(&self) -> i32 {
        self.handle
    }
}
