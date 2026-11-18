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

use crate::expect_api;
use crate::schema::{
    QAngle, Vector,
    wrappers::{CBaseEntity, CBasePlayerPawn, CBasePlayerWeapon},
};
use source2rust_host::players as host;

pub mod voice;
pub use voice::{ListenOverride, VoiceFlags};

pub use source2rust_sdk::players::{NetworkFlow, Player, ban_identity, count, max_players};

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
        let handle = source2rust_host::players::get_controller_handle(slot).ok()??;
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
}

impl core::ops::Deref for CCSPlayerController {
    type Target = crate::schema::wrappers::CCSPlayerController;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl crate::schema::wrappers::CCSPlayerController {
    /// Switches between T and CT while retaining the pawn and weapons. Spectator uses ChangeTeam.
    #[track_caller]
    pub fn switch_team(&self, team: i32) {
        expect_api(host::switch_team(self.schema(), team), "CCSPlayerController::switch_team");
    }

    /// Changes team following the game rules; may kill the player and remove weapons.
    #[track_caller]
    pub fn change_team(&self, team: i32) {
        expect_api(host::change_team(self.schema(), team), "CCSPlayerController::change_team");
    }

    /// Respawns the player's game pawn. An already living pawn is left unchanged.
    #[track_caller]
    pub fn respawn(&self) {
        expect_api(host::respawn(self.schema()), "CCSPlayerController::respawn");
    }

    /// Invokes the engine suicide operation with its explode and force options.
    #[track_caller]
    pub fn commit_suicide(&self, explode: bool, force: bool) {
        expect_api(
            host::commit_suicide(self.schema(), explode, force),
            "CCSPlayerController::commit_suicide",
        );
    }

    /// Teleports the current pawn. None leaves that position, angle or velocity unchanged.
    #[track_caller]
    pub fn teleport(&self, position: Option<&Vector>, angles: Option<&QAngle>, velocity: Option<&Vector>) {
        let position = position.map(|value| [value.x, value.y, value.z]);
        let angles = angles.map(|value| [value.x, value.y, value.z]);
        let velocity = velocity.map(|value| [value.x, value.y, value.z]);
        expect_api(
            host::teleport(self.schema(), position.as_ref(), angles.as_ref(), velocity.as_ref()),
            "CCSPlayerController::teleport",
        );
    }

    /// Assigns a pawn through the engine. None detaches the current pawn.
    #[track_caller]
    pub fn set_pawn(&self, pawn: Option<&CBasePlayerPawn>) {
        expect_api(
            host::set_pawn(self.schema(), pawn.map(CBasePlayerPawn::schema)),
            "CCSPlayerController::set_pawn",
        );
    }

    /// Returns the entity selected by the game rules under this player's crosshair.
    #[track_caller]
    pub fn find_picker_entity(&self) -> Option<CBaseEntity> {
        expect_api(host::find_picker_entity(self.schema()), "player::find_picker_entity")
            .map(|handle| CBaseEntity::new(source2rust_host::schema::SchemaObject::from_entity(handle)))
    }

    /// Sets pawn view angles in degrees (pitch, yaw, roll).
    #[track_caller]
    pub fn snap_view_angles(&self, angles: &QAngle) {
        self.pawn().snap_view_angles(angles);
    }

    /// Equips an existing weapon entity through the player's weapon services.
    #[track_caller]
    pub fn equip_weapon(&self, weapon: &CBasePlayerWeapon) {
        expect_api(host::equip_weapon(self.schema(), weapon.schema()), "player::equip_weapon");
    }

    /// Requests the engine to drop this weapon from the player.
    #[track_caller]
    pub fn drop_weapon(&self, weapon: &CBasePlayerWeapon) {
        expect_api(
            host::drop_weapon(self.schema(), weapon.schema()),
            "CCSPlayerController::drop_weapon",
        );
    }

    /// Removes an item through the engine. The weapon handle can become invalid after this call.
    #[track_caller]
    pub fn remove_weapon_item(&self, weapon: &CBasePlayerWeapon) {
        expect_api(
            host::remove_weapon_item(self.schema(), weapon.schema()),
            "CCSPlayerController::remove_weapon_item",
        );
    }

    /// Asks the engine whether the player may use this weapon.
    #[track_caller]
    pub fn can_use_weapon(&self, weapon: &CBasePlayerWeapon) -> bool {
        expect_api(
            host::can_use_weapon(self.schema(), weapon.schema()),
            "CCSPlayerController::can_use_weapon",
        )
    }

    /// Requests selection of this weapon through the player's weapon services.
    #[track_caller]
    pub fn select_weapon(&self, weapon: &CBasePlayerWeapon) {
        expect_api(
            host::select_weapon(self.schema(), weapon.schema()),
            "CCSPlayerController::select_weapon",
        );
    }

    /// Requests a switch and returns whether this weapon is active when the call completes.
    #[track_caller]
    pub fn switch_weapon(&self, weapon: &CBasePlayerWeapon) -> bool {
        expect_api(
            host::switch_weapon(self.schema(), weapon.schema()),
            "CCSPlayerController::switch_weapon",
        )
    }

    /// Gives an item by engine name and returns its entity if creation succeeds.
    #[track_caller]
    pub fn give_named_item(&self, name: &str) -> Option<CBaseEntity> {
        expect_api(host::give_named_item(self.schema(), name), "CCSPlayerController::give_named_item").and_then(CBaseEntity::from_handle)
    }

    /// Removes carried items through item services; `remove_suit` also requests suit removal.
    #[track_caller]
    pub fn remove_all_items(&self, remove_suit: bool) {
        expect_api(
            host::remove_all_items(self.schema(), remove_suit),
            "CCSPlayerController::remove_all_items",
        );
    }
}

impl CBasePlayerPawn {
    /// Sets pawn view angles in degrees (pitch, yaw, roll).
    #[track_caller]
    pub fn snap_view_angles(&self, angles: &QAngle) {
        expect_api(
            host::snap_view_angles(self.schema(), &[angles.x, angles.y, angles.z]),
            "pawn::snap_view_angles",
        );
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

impl CCSPlayerController {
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
