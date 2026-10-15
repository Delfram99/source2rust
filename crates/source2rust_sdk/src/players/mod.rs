//! Player state, game operations and network statistics.
//!
//! ```no_run
//! use source2rust_sdk::{CCSPlayerController, players::NetworkFlow};
//!
//! fn inspect(player: &CCSPlayerController) {
//!     let latency_ms = player.avg_latency() * 1000.0;
//!     let loss = player.avg_loss(NetworkFlow::Incoming);
//!     player.switch_team(3);
//!     player.respawn();
//!     let weapon = player.give_named_item("weapon_ak47");
//!     if let Some(weapon) = weapon.and_then(|entity| entity.cast()) {
//!         player.select_weapon(&weapon);
//!     }
//! }
//! ```

use crate::schema::{
    QAngle, Vector,
    wrappers::{CBaseEntity, CBasePlayerPawn, CBasePlayerWeapon},
};
use crate::{ApiError, expect_api};
use source2rust_host::players as host;

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkFlow {
    Outgoing = 0,
    Incoming = 1,
}

#[track_caller]
pub fn max_players() -> i32 {
    expect_api(host::get_max_players(), "players::max_players")
}

/// Number of clients put in the server, including bots.
#[track_caller]
pub fn count() -> i32 {
    expect_api(host::get_count(), "players::count")
}

/// Iterates connected players with a controller, including bots, without allocating a list.
/// Slots are checked as the iterator advances.
pub fn iter() -> impl Iterator<Item = CCSPlayerController> {
    (0..max_players())
        .filter(|&slot| expect_api(host::is_connected(slot), "players::iter"))
        .filter_map(CCSPlayerController::from_slot)
}

/// Uses the engine ban list. Duration is in minutes; zero is permanent.
#[track_caller]
pub fn ban_identity(steam_id: u64, duration: f32, kick: bool) {
    expect_api(host::ban_identity(steam_id, duration, kick), "players::ban_identity");
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct CCSPlayerController {
    slot: i32,
    handle: i32,
    inner: crate::schema::wrappers::CCSPlayerController,
}

impl CCSPlayerController {
    pub fn from_slot(slot: i32) -> Option<Self> {
        let handle = source2rust_host::players::get_controller_handle(slot).ok()??;
        Some(Self {
            slot,
            handle,
            inner: crate::schema::wrappers::CCSPlayerController::new(source2rust_host::schema::SchemaObject::from_entity(handle)),
        })
    }

    pub fn slot(&self) -> i32 {
        self.slot
    }

    pub fn handle(&self) -> i32 {
        self.handle
    }

    pub fn is_valid(&self) -> bool {
        self.checked_slot().is_ok()
    }

    pub(crate) fn checked_slot(&self) -> Result<i32, ApiError> {
        let handle = source2rust_host::players::get_controller_handle(self.slot)?;
        if handle == Some(self.handle) {
            Ok(self.slot)
        } else {
            Err(ApiError::InvalidPlayer)
        }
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

    #[track_caller]
    pub fn snap_view_angles(&self, angles: &QAngle) {
        self.pawn().snap_view_angles(angles);
    }

    /// Equips an existing weapon entity through the player's weapon services.
    #[track_caller]
    pub fn equip_weapon(&self, weapon: &CBasePlayerWeapon) {
        expect_api(host::equip_weapon(self.schema(), weapon.schema()), "player::equip_weapon");
    }

    #[track_caller]
    pub fn drop_weapon(&self, weapon: &CBasePlayerWeapon) {
        expect_api(
            host::drop_weapon(self.schema(), weapon.schema()),
            "CCSPlayerController::drop_weapon",
        );
    }

    /// Detaches an item from the player; this does not delete the weapon entity.
    #[track_caller]
    pub fn remove_weapon_item(&self, weapon: &CBasePlayerWeapon) {
        expect_api(
            host::remove_weapon_item(self.schema(), weapon.schema()),
            "CCSPlayerController::remove_weapon_item",
        );
    }

    #[track_caller]
    pub fn can_use_weapon(&self, weapon: &CBasePlayerWeapon) -> bool {
        expect_api(
            host::can_use_weapon(self.schema(), weapon.schema()),
            "CCSPlayerController::can_use_weapon",
        )
    }

    #[track_caller]
    pub fn select_weapon(&self, weapon: &CBasePlayerWeapon) {
        expect_api(
            host::select_weapon(self.schema(), weapon.schema()),
            "CCSPlayerController::select_weapon",
        );
    }

    /// Returns whether the engine accepted the weapon switch.
    #[track_caller]
    pub fn switch_weapon(&self, weapon: &CBasePlayerWeapon) -> bool {
        expect_api(
            host::switch_weapon(self.schema(), weapon.schema()),
            "CCSPlayerController::switch_weapon",
        )
    }

    #[track_caller]
    pub fn give_named_item(&self, name: &str) -> Option<CBaseEntity> {
        expect_api(host::give_named_item(self.schema(), name), "CCSPlayerController::give_named_item").and_then(CBaseEntity::from_handle)
    }

    #[track_caller]
    pub fn remove_all_items(&self, remove_suit: bool) {
        expect_api(
            host::remove_all_items(self.schema(), remove_suit),
            "CCSPlayerController::remove_all_items",
        );
    }
}

impl CBasePlayerPawn {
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

impl CCSPlayerController {
    #[track_caller]
    pub fn is_connected(&self) -> bool {
        self.checked_slot().is_ok() && expect_api(host::is_connected(self.slot), "player::is_connected")
    }

    #[track_caller]
    pub fn is_fake_client(&self) -> bool {
        self.checked_slot().is_ok() && expect_api(host::is_fake_client(self.slot), "player::is_fake_client")
    }

    #[track_caller]
    pub fn is_authorized(&self) -> bool {
        self.checked_slot().is_ok() && expect_api(host::is_authorized(self.slot), "player::is_authorized")
    }

    #[track_caller]
    pub fn is_in_game(&self) -> bool {
        self.checked_slot().is_ok() && expect_api(host::is_in_game(self.slot), "player::is_in_game")
    }

    /// Authenticated SteamID64, or zero before authorization.
    #[track_caller]
    pub fn steam_id(&self) -> u64 {
        expect_api(self.checked_slot().and_then(host::get_steamid), "player::steam_id")
    }

    /// Remote endpoint as reported by the engine, including the port. Empty without a channel.
    #[track_caller]
    pub fn ip(&self) -> String {
        expect_api(self.checked_slot().and_then(host::get_ip), "player::ip")
    }

    #[track_caller]
    pub fn userid(&self) -> i32 {
        expect_api(self.checked_slot().and_then(host::get_userid), "player::userid")
    }

    /// Cached CS2 language code, or the server language until the client query completes.
    #[track_caller]
    pub fn client_language(&self) -> String {
        expect_api(self.checked_slot().and_then(host::get_client_language), "player::client_language")
    }

    #[track_caller]
    pub fn kick(&self, reason: &str) {
        expect_api(self.checked_slot().and_then(|slot| host::kick(slot, reason)), "player::kick");
    }

    /// Uses the engine ban list. Duration is in minutes; zero is permanent.
    #[track_caller]
    pub fn ban(&self, duration: f32, kick: bool) {
        expect_api(self.checked_slot().and_then(|slot| host::ban(slot, duration, kick)), "player::ban");
    }

    #[track_caller]
    pub fn pawn_handle(&self) -> Option<crate::schema::EntityHandle<crate::schema::wrappers::CCSPlayerPawn>> {
        expect_api(self.checked_slot().and_then(host::get_pawn_handle), "player::pawn_handle").map(crate::schema::EntityHandle::new)
    }

    #[track_caller]
    pub fn current_pawn_handle(&self) -> Option<crate::schema::EntityHandle<CBasePlayerPawn>> {
        expect_api(
            self.checked_slot().and_then(host::get_current_pawn_handle),
            "player::current_pawn_handle",
        )
        .map(crate::schema::EntityHandle::new)
    }

    pub fn current_pawn(&self) -> Option<CBasePlayerPawn> {
        self.current_pawn_handle().and_then(|handle| handle.get())
    }

    #[track_caller]
    pub fn avg_latency(&self) -> f32 {
        expect_api(self.checked_slot().and_then(host::get_avg_latency), "player::avg_latency")
    }

    #[track_caller]
    pub fn engine_latency(&self) -> f32 {
        expect_api(self.checked_slot().and_then(host::get_engine_latency), "player::engine_latency")
    }

    #[track_caller]
    pub fn avg_loss(&self, flow: NetworkFlow) -> f32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_avg_loss(slot, flow as i32)),
            "player::avg_loss",
        )
    }

    #[track_caller]
    pub fn avg_choke(&self, flow: NetworkFlow) -> f32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_avg_choke(slot, flow as i32)),
            "player::avg_choke",
        )
    }

    #[track_caller]
    pub fn avg_data(&self, flow: NetworkFlow) -> f32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_avg_data(slot, flow as i32)),
            "player::avg_data",
        )
    }

    #[track_caller]
    pub fn avg_packets(&self, flow: NetworkFlow) -> f32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_avg_packets(slot, flow as i32)),
            "player::avg_packets",
        )
    }

    #[track_caller]
    pub fn time_connected(&self) -> f32 {
        expect_api(self.checked_slot().and_then(host::get_time_connected), "player::time_connected")
    }

    #[track_caller]
    pub fn data_rate(&self) -> i32 {
        expect_api(self.checked_slot().and_then(host::get_data_rate), "player::data_rate")
    }

    #[track_caller]
    pub fn is_timing_out(&self) -> bool {
        expect_api(self.checked_slot().and_then(host::is_timing_out), "player::is_timing_out")
    }

    /// Average data flow in bytes per second, equivalent to `avg_data`.
    #[track_caller]
    pub fn avg_packet_bytes(&self, flow: NetworkFlow) -> f32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_avg_packet_bytes(slot, flow as i32)),
            "player::avg_packet_bytes",
        )
    }

    #[track_caller]
    pub fn total_data(&self, flow: NetworkFlow) -> u64 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_total_data(slot, flow as i32)),
            "player::total_data",
        )
    }

    #[track_caller]
    pub fn total_packets(&self, flow: NetworkFlow) -> i32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_total_packets(slot, flow as i32)),
            "player::total_packets",
        )
    }

    #[track_caller]
    pub fn sequence_nr(&self, flow: NetworkFlow) -> i32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_sequence_nr(slot, flow as i32)),
            "player::sequence_nr",
        )
    }

    #[track_caller]
    pub fn time_since_last_received(&self) -> f32 {
        expect_api(
            self.checked_slot().and_then(host::get_time_since_last_received),
            "player::time_since_last_received",
        )
    }

    #[track_caller]
    pub fn remote_frametime(&self) -> f32 {
        expect_api(self.checked_slot().and_then(host::get_remote_frametime), "player::remote_frametime")
    }

    #[track_caller]
    pub fn remote_frametime_stddev(&self) -> f32 {
        expect_api(
            self.checked_slot().and_then(host::get_remote_frametime_stddev),
            "player::remote_frametime_stddev",
        )
    }

    /// Unfiltered remote frame time in seconds.
    #[track_caller]
    pub fn remote_unfiltered_frametime(&self) -> f32 {
        expect_api(
            self.checked_slot().and_then(host::get_remote_unfiltered_frametime),
            "player::remote_unfiltered_frametime",
        )
    }

    #[deprecated(note = "The SDK corrected this metric: use remote_unfiltered_frametime instead.")]
    #[track_caller]
    pub fn remote_frame_start_time_stddev(&self) -> f32 {
        self.remote_unfiltered_frametime()
    }

    #[track_caller]
    pub fn timeout_seconds(&self) -> f32 {
        expect_api(self.checked_slot().and_then(host::get_timeout_seconds), "player::timeout_seconds")
    }

    #[track_caller]
    pub fn time_until_timeout(&self) -> f32 {
        expect_api(
            self.checked_slot().and_then(host::get_time_until_timeout),
            "player::time_until_timeout",
        )
    }

    #[track_caller]
    pub fn is_loopback(&self) -> bool {
        expect_api(self.checked_slot().and_then(host::is_loopback), "player::is_loopback")
    }

    #[track_caller]
    pub fn is_localhost(&self) -> bool {
        expect_api(self.checked_slot().and_then(host::is_localhost), "player::is_localhost")
    }

    #[track_caller]
    pub fn is_playback(&self) -> bool {
        expect_api(self.checked_slot().and_then(host::is_playback), "player::is_playback")
    }
}
