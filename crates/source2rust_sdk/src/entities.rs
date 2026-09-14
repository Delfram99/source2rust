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
        QAngle, SchemaObject, SchemaRead, Vector,
        enums::{CSWeaponCategory, CSWeaponType, MoveType_t, gear_slot_t},
        wrappers::{
            CBaseEntity, CBaseModelEntity, CBasePlayerWeapon, CBasePlayerWeaponVData, CCSWeaponBase, CCSWeaponBaseVData, CEntityInstance,
            CGameSceneNode, CSkeletonInstance,
        },
    },
};
use source2rust_host::entities as host;
use std::{ffi::c_void, ptr::NonNull};

#[track_caller]
pub fn ent_index_to_handle(entity_index: i32) -> Option<i32> {
    expect_api(host::ent_index_to_handle(entity_index), "entities::ent_index_to_handle")
}

#[track_caller]
pub fn ent_handle_to_index(entity_handle: i32) -> i32 {
    expect_api(host::ent_handle_to_index(entity_handle), "entities::ent_handle_to_index")
}

#[track_caller]
pub fn is_valid_entity(entity_handle: i32) -> bool {
    expect_api(host::is_valid_entity(entity_handle), "entities::is_valid_entity")
}

#[track_caller]
pub fn find_entity_by_classname(start_handle: Option<i32>, classname: &str) -> Option<CEntityInstance> {
    expect_api(
        host::find_entity_by_classname(start_handle, classname),
        "entities::find_entity_by_classname",
    )
    .map(|handle| CEntityInstance::new(SchemaObject::from_entity(handle)))
}

#[track_caller]
pub fn find_entity_by_name(start_handle: Option<i32>, name: &str) -> Option<CEntityInstance> {
    expect_api(host::find_entity_by_name(start_handle, name), "entities::find_entity_by_name")
        .map(|handle| CEntityInstance::new(SchemaObject::from_entity(handle)))
}

#[track_caller]
pub fn get_first_active_entity() -> Option<CEntityInstance> {
    expect_api(host::get_first_active_entity(), "entities::get_first_active_entity")
        .map(|handle| CEntityInstance::new(SchemaObject::from_entity(handle)))
}

#[track_caller]
pub fn get_next_active_entity(entity_handle: i32) -> Option<CEntityInstance> {
    expect_api(host::get_next_active_entity(entity_handle), "entities::get_next_active_entity")
        .map(|handle| CEntityInstance::new(SchemaObject::from_entity(handle)))
}

/// Walks the active entity list without allocating a snapshot.
/// Saves the next handle before yielding, so the current entity can be removed.
/// Removing other entities during iteration can interrupt the traversal.
pub fn iter() -> impl Iterator<Item = CEntityInstance> {
    std::iter::successors(expect_api(host::get_first_active_entity(), "entities::iter"), |&handle| {
        expect_api(host::get_next_active_entity(handle), "entities::iter")
    })
    .map(|handle| CEntityInstance::new(SchemaObject::from_entity(handle)))
}

#[track_caller]
pub fn create_entity_by_name(classname: &str) -> Option<CEntityInstance> {
    expect_api(host::create_entity_by_name(classname), "entities::create_entity_by_name")
        .map(|handle| CEntityInstance::new(SchemaObject::from_entity(handle)))
}

/// Engine-owned VData. The pointer does not keep the data alive; prefer `weapon.v_data()` for schema access.
#[track_caller]
pub fn get_weapon_vdata_from_key(name: &str) -> Option<NonNull<c_void>> {
    expect_api(host::get_weapon_vdata_from_key(name), "entities::get_weapon_vdata_from_key")
}

impl CEntityInstance {
    /// Resolves this object, including entity handles reached through schema fields.
    #[track_caller]
    pub fn handle(&self) -> i32 {
        expect_api(host::get_entity_handle(self.schema()), "entity::handle")
    }

    #[track_caller]
    pub fn index(&self) -> i32 {
        ent_handle_to_index(self.handle())
    }

    #[track_caller]
    pub fn classname(&self) -> String {
        expect_api(host::get_entity_classname(self.schema()), "entity::classname")
    }

    #[track_caller]
    pub fn entity_name(&self) -> String {
        expect_api(host::get_entity_name(self.schema()), "entity::entity_name")
    }

    /// Uses the engine's wildcard comparison, for example `weapon_*`.
    #[track_caller]
    pub fn classname_matches(&self, name: &str) -> bool {
        expect_api(host::entity_classname_matches(self.schema(), name), "entity::classname_matches")
    }

    /// Spawns with optional KV3 parameters. The caller retains ownership of `key_values`.
    #[track_caller]
    pub fn dispatch_spawn(&self, key_values: Option<&crate::entity_keyvalues::EntityKeyValues>) {
        expect_api(
            host::dispatch_spawn(self.schema(), key_values.map(|values| &values.0)),
            "entity::dispatch_spawn",
        );
    }

    /// Requests engine removal. This wrapper does not own the entity.
    #[track_caller]
    pub fn remove(&self) {
        expect_api(host::remove_entity(self.schema()), "entity::remove");
    }

    /// Sends a string input value; the engine converts it to the input's declared type.
    #[track_caller]
    pub fn accept_input(&self, input_name: &str, activator: Option<&CEntityInstance>, caller: Option<&CEntityInstance>, value: &str) {
        expect_api(
            host::accept_entity_input(
                self.schema(),
                input_name,
                activator.map(CEntityInstance::schema),
                caller.map(CEntityInstance::schema),
                value,
            ),
            "entity::accept_input",
        );
    }

    #[track_caller]
    pub fn is_weapon(&self) -> bool {
        expect_api(host::is_entity_weapon(self.schema()), "entity::is_weapon")
    }

    /// Borrowed engine address; it can become invalid when the entity is removed.
    #[track_caller]
    pub fn raw_ptr(&self) -> Option<NonNull<c_void>> {
        expect_api(host::entity_get_raw_ptr(self.schema()), "entity::raw_ptr")
    }
}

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

    /// Calls the engine method and updates its movement state. `set_move_type` only writes the schema field.
    #[track_caller]
    pub fn set_entity_move_type(&self, move_type: MoveType_t) {
        expect_api(
            host::set_entity_move_type(self.schema(), i32::from(move_type.0)),
            "entity::set_entity_move_type",
        );
    }

    /// `None` leaves the corresponding position, angles or velocity unchanged.
    #[track_caller]
    pub fn teleport(&self, position: Option<&Vector>, angles: Option<&QAngle>, velocity: Option<&Vector>) {
        let position = position.map(|v| [v.x, v.y, v.z]);
        let angles = angles.map(|v| [v.x, v.y, v.z]);
        let velocity = velocity.map(|v| [v.x, v.y, v.z]);
        expect_api(
            host::teleport_entity(self.schema(), position.as_ref(), angles.as_ref(), velocity.as_ref()),
            "entity::teleport",
        );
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

    #[track_caller]
    pub fn weapon_type(&self) -> CSWeaponType {
        CSWeaponType(expect_api(host::get_weapon_type(self.schema()), "weapon::weapon_type") as u32)
    }

    #[track_caller]
    pub fn weapon_category(&self) -> CSWeaponCategory {
        CSWeaponCategory(expect_api(host::get_weapon_category(self.schema()), "weapon::weapon_category") as u32)
    }

    #[track_caller]
    pub fn gear_slot(&self) -> gear_slot_t {
        gear_slot_t(expect_api(host::get_weapon_gear_slot(self.schema()), "weapon::gear_slot") as u32)
    }

    /// Engine-owned shared data. Prefer `v_data()` for typed schema access.
    #[track_caller]
    pub fn v_data_ptr(&self) -> Option<NonNull<c_void>> {
        expect_api(host::get_weapon_vdata(self.schema()), "weapon::v_data_ptr")
    }
}
