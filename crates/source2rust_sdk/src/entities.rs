//! Native entity operations.
//!
//! ```no_run
//! use source2rust_sdk::CCSPlayerController;
//!
//! fn change_model(player: &CCSPlayerController, model: &str) {
//!     player.pawn().set_model(model);
//! }
//! ```
//!
//!
//! ```no_run
//! use source2rust_sdk::CCSPlayerController;
//!
//! fn update_entity(player: &CCSPlayerController) {
//!     let pawn = player.pawn();
//!     pawn.set_gravity(0.5);
//!     pawn.set_entity_name("example_player");
//!     pawn.emit_sound("Player.Jump", 100, 1.0, 0.0);
//!     assert!(pawn.is_player_pawn());
//!     assert!(player.is_player_controller());
//!     player.change_team(3);
//! }
//! ```

use crate::{
    expect_api,
    schema::{
        SchemaRead,
        wrappers::{
            CBaseEntity, CBaseModelEntity, CBasePlayerWeapon, CBasePlayerWeaponVData, CCSWeaponBase, CCSWeaponBaseVData, CGameSceneNode,
            CSkeletonInstance,
        },
    },
};

use source2rust_host::entities as host;

impl CBaseEntity {
    /// Updates both entity and physics collision groups, then refreshes the engine's collision rules.
    #[track_caller]
    pub fn set_collision_group(&self, group: u8) {
        expect_api(host::set_collision_group(self.schema(), group), "CBaseEntity::SetCollisionGroup");
    }

    #[track_caller]
    pub fn collision_rules_changed(&self) {
        expect_api(host::collision_rules_changed(self.schema()), "CBaseEntity::CollisionRulesChanged");
    }

    /// VData is shared by entities of the same subclass; changes affect all of them.
    pub fn get_v_data<T: SchemaRead>(&self) -> Option<T> {
        T::read_schema(self.schema().v_data()).ok()
    }

    /// Calls the engine's `SetGravity` method with a gravity multiplier.
    #[track_caller]
    pub fn set_gravity(&self, scale: f32) {
        expect_api(host::set_gravity(self.schema(), scale), "CBaseEntity::SetGravity");
    }

    /// Sets the entity's target name. An empty name clears it.
    #[track_caller]
    pub fn set_entity_name(&self, name: &str) {
        expect_api(host::set_entity_name(self.schema(), name), "CBaseEntity::SetEntityName");
    }

    /// Emits a sound event. Normal pitch is 100, full volume is 1.0, and delay is in seconds.
    #[track_caller]
    pub fn emit_sound(&self, sound: &str, pitch: i32, volume: f32, delay: f32) {
        expect_api(
            source2rust_host::engine::emit_sound(self.schema(), sound, pitch, volume, delay),
            "CBaseEntity::EmitSound",
        );
    }

    #[track_caller]
    pub fn stop_sound(&self, sound: &str) {
        crate::engine::stop_sound(self, sound);
    }

    #[track_caller]
    pub fn is_player_pawn(&self) -> bool {
        expect_api(host::is_player_pawn(self.schema()), "CBaseEntity::IsPlayerPawn")
    }

    #[track_caller]
    pub fn is_player_controller(&self) -> bool {
        expect_api(host::is_player_controller(self.schema()), "CBaseEntity::IsPlayerController")
    }
}

impl CGameSceneNode {
    pub fn get_skeleton_instance(&self) -> Option<CSkeletonInstance> {
        let skeleton = CSkeletonInstance::new(self.schema().skeleton_instance());
        skeleton.is_valid().then_some(skeleton)
    }
}

impl CBaseModelEntity {
    #[track_caller]
    pub fn set_model(&self, model: &str) {
        expect_api(host::set_model(self.schema(), model), "CBaseModelEntity::SetModel");
    }
}

impl CBasePlayerWeapon {
    pub fn v_data(&self) -> Option<CBasePlayerWeaponVData> {
        self.get_v_data()
    }
}

impl CCSWeaponBase {
    pub fn v_data(&self) -> Option<CCSWeaponBaseVData> {
        self.get_v_data()
    }
}
