use source2rust_host::players as host;

use crate::expect_api;
use crate::schema::{
    QAngle, Vector,
    wrappers::{CBaseEntity, CBasePlayerPawn, CBasePlayerWeapon, CCSPlayerController},
};

impl CCSPlayerController {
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
