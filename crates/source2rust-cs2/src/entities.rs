//! Native entity operations.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//! use schema::{QAngle, wrappers::{CBasePlayerWeapon, CBaseTrigger}};
//!
//! fn interact(player: &CCSPlayerController, trigger: &CBaseTrigger, weapon: &CBasePlayerWeapon) {
//!     let pawn = player.pawn();
//!     if let Some(target) = player.find_picker_entity() {
//!         target.set_owner(Some(player));
//!         target.set_ground(None);
//!         target.queue_input("Enable", Some(&pawn), Some(player), "", 0.5);
//!         target.use_entity(Some(&pawn), Some(player), "", 0);
//!         if trigger.passes_trigger_filters(&pawn) {
//!             trigger.start_touch(&pawn);
//!             trigger.touch(&pawn);
//!             trigger.end_touch(&pawn);
//!         }
//!     }
//!     player.equip_weapon(weapon);
//!     pawn.snap_view_angles(&QAngle { x: 0.0, y: 90.0, z: 0.0 });
//! }
//! ```
//!
//! ```no_run
//! use source2rust_cs2::CCSPlayerController;
//!
//! fn change_model(player: &CCSPlayerController, model: &str) {
//!     player.pawn().set_model(model);
//! }
//! ```
//!
//!
//! ```no_run
//! use source2rust_cs2::CCSPlayerController;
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
            CBaseEntity, CBaseModelEntity, CBasePlayerWeapon, CBasePlayerWeaponVData, CBaseTrigger, CCSWeaponBase, CCSWeaponBaseVData,
            CEntityInstance, CGameSceneNode, CSkeletonInstance,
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
            host::dispatch_spawn(self.schema(), key_values.map(crate::entity_keyvalues::EntityKeyValues::as_host)),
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

    /// Queues an input in the engine's entity IO queue. Delay is in seconds; zero runs when the queue is processed.
    #[track_caller]
    pub fn queue_input(
        &self,
        input_name: &str,
        activator: Option<&CEntityInstance>,
        caller: Option<&CEntityInstance>,
        value: &str,
        delay: f32,
    ) {
        expect_api(
            host::queue_entity_input(
                self.schema(),
                input_name,
                activator.map(CEntityInstance::schema),
                caller.map(CEntityInstance::schema),
                value,
                delay,
            ),
            "entity::queue_input",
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

impl CBaseTrigger {
    #[track_caller]
    pub fn passes_trigger_filters(&self, other: &CBaseEntity) -> bool {
        expect_api(
            host::passes_trigger_filters(self.schema(), other.schema()),
            "CBaseTrigger::passes_trigger_filters",
        )
    }
}

impl CBaseEntity {
    /// Applies damage through the engine, including existing Pre/Post damage listeners.
    /// Game rules and listeners may modify or suppress the damage.
    /// Amount, force and position must be finite; the amount must fit a signed 32-bit integer.
    /// Invalid or removed entities are rejected before entering the damage routine.
    /// For bullet or blast damage, supply the impact force and world-space position;
    /// the engine can warn when required impact data is zero.
    ///
    /// ```no_run
    /// use source2rust_cs2::prelude::*;
    /// use schema::{enums::DamageTypes_t, wrappers::CBaseEntity};
    ///
    /// fn hit(victim: &CBaseEntity, attacker: &CBaseEntity, projectile: &CBaseEntity, position: Vector, force: Vector) {
    ///     victim.take_damage(&Damage::new(25.0)
    ///         .attacker(attacker)
    ///         .inflictor(projectile)
    ///         .damage_type(DamageTypes_t::DMG_BLAST)
    ///         .position(position)
    ///         .force(force));
    /// }
    /// ```
    #[track_caller]
    pub fn take_damage(&self, damage: &crate::builders::Damage<'_>) {
        expect_api(
            host::take_damage(
                self.schema(),
                damage.inflictor.map(CBaseEntity::schema),
                damage.attacker.map(CBaseEntity::schema),
                damage.ability.map(CBaseEntity::schema),
                &damage.params,
            ),
            "entity::take_damage",
        );
    }

    /// Calls SetOwner. None removes the owner; `set_owner_entity` only writes the schema field.
    #[track_caller]
    pub fn set_owner(&self, owner: Option<&CBaseEntity>) {
        expect_api(
            host::set_entity_owner(self.schema(), owner.map(CBaseEntity::schema)),
            "entity::set_owner",
        );
    }

    /// Calls SetGroundEntity. None detaches the ground; `set_ground_entity` only writes the schema field.
    #[track_caller]
    pub fn set_ground(&self, ground: Option<&CBaseEntity>) {
        expect_api(
            host::set_ground_entity(self.schema(), ground.map(CBaseEntity::schema)),
            "entity::set_ground",
        );
    }

    /// Invokes the entity's virtual Use method with input data.
    #[track_caller]
    pub fn use_entity(&self, activator: Option<&CBaseEntity>, caller: Option<&CBaseEntity>, value: &str, output_id: i32) {
        expect_api(
            host::use_entity(
                self.schema(),
                activator.map(CBaseEntity::schema),
                caller.map(CBaseEntity::schema),
                value,
                output_id,
            ),
            "entity::use_entity",
        );
    }

    /// Invokes this entity's virtual StartTouch. Existing touch listeners also observe the call.
    /// This does not create a physical overlap or call StartTouch on the other entity.
    #[track_caller]
    pub fn start_touch(&self, other: &CBaseEntity) {
        expect_api(host::start_touch_entity(self.schema(), other.schema()), "entity::start_touch");
    }

    /// Invokes Touch on this entity. Does not synthesize StartTouch or EndTouch.
    #[track_caller]
    pub fn touch(&self, other: &CBaseEntity) {
        expect_api(host::touch_entity(self.schema(), other.schema()), "entity::touch");
    }

    /// Invokes this entity's virtual EndTouch. Existing touch listeners also observe the call.
    #[track_caller]
    pub fn end_touch(&self, other: &CBaseEntity) {
        expect_api(host::end_touch_entity(self.schema(), other.schema()), "entity::end_touch");
    }

    #[track_caller]
    pub fn dispatch_particle(&self, particle: &crate::builders::Particle<'_>) {
        crate::engine::dispatch_particle(self, particle);
    }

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
