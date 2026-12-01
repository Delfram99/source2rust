//! Native entity operations.
//!
//! # Find the operation
//!
//! This module supplies free functions for lookup and creation, plus methods on
//! schema wrappers. Open the corresponding type to see those methods:
//!
//! | Type / module | Operations |
//! | --- | --- |
//! | [`CEntityInstance`] | Identity, classname, spawn, removal and entity inputs |
//! | [`CBaseEntity`] | Damage, teleport, ownership, movement, touch, sounds and particles |
//! | [`CBaseModelEntity`] | Model changes |
//! | [`CBaseTrigger`] | Trigger filter checks |
//! | [`CBasePlayerWeapon`], [`CCSWeaponBase`] | Typed shared weapon VData |
//! | [`crate::players`] | Teams, respawn, inventory and player-specific operations |
//!
//! # Find and create entities
//!
//! [`iter`] walks live entities without allocating a snapshot. Handles include
//! serial numbers; an entity index alone does not identify the same entity later.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! for entity in entities::iter() {
//!     if entity.classname_matches("prop_*") {
//!         info!("{}: handle {}", entity.classname(), entity.handle());
//!     }
//! }
//!
//! let mut keys = EntityKeyValues::new();
//! keys.set_string("targetname", "my_plugin_marker");
//! keys.set_vector("origin", Vector::new(0.0, 0.0, 64.0));
//! if let Some(entity) = entities::spawn_entity_by_classname("info_target", Some(keys)) {
//!     // Store its full handle if needed; dropping the wrapper does not remove it.
//!     entity.remove(); // Remove this illustrative entity when finished with it.
//! }
//! ```
//!
//! Use [`create_entity_by_name`] followed by [`CEntityInstance::dispatch_spawn`] when
//! you need to edit the entity itself before spawning and its resources are already precached.
//!
//! # Inputs and touch callbacks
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
//! Calling touch methods invokes engine callbacks; it does not create a physical
//! overlap. Input names and value types depend on the target entity class.
//! [`CEntityInstance::queue_input`] uses the engine I/O queue, including for a zero delay.
//!
//! # Model and gameplay changes
//!
//! Precache a model from the plugin's load/resource-manifest callback before using it:
//!
//! ```no_run
//! use source2rust_cs2::CCSPlayerController;
//!
//! fn change_model(player: &CCSPlayerController, model: &str) {
//!     player.pawn().set_model(model);
//! }
//! ```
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
//!
//! For damage with an attacker and impact data, see [`crate::builders::Damage`]
//! and [`CBaseEntity::take_damage`]. A schema setter changes a field; engine methods
//! such as [`CBaseEntity::set_entity_move_type`] also perform the associated engine work.
//!
//! # Lifetime and errors
//!
//! Wrappers are checked paths, not owners. Dropping one or unloading a plugin does
//! not remove its created entities. Remove plugin-owned entities when appropriate
//! and discard map-scoped state on map end. Engine operations require the game thread;
//! invalid objects and host failures panic in SDK wrappers. Do not retain raw pointers
//! across callbacks or mutate unrelated entities while traversing their live list.

use std::{ffi::c_void, ptr::NonNull};

use source2rust_host::entities as host;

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

/// Resolves a current entity index to a full handle, or `None` if no entity exists.
#[track_caller]
pub fn ent_index_to_handle(entity_index: i32) -> Option<i32> {
    expect_api(host::ent_index_to_handle(entity_index), "entities::ent_index_to_handle")
}

/// Extracts the entity index from a full handle; this does not keep the entity alive.
#[track_caller]
pub fn ent_handle_to_index(entity_handle: i32) -> i32 {
    expect_api(host::ent_handle_to_index(entity_handle), "entities::ent_handle_to_index")
}

/// Checks whether the full handle currently resolves to an entity.
#[track_caller]
pub fn is_valid_entity(entity_handle: i32) -> bool {
    expect_api(host::is_valid_entity(entity_handle), "entities::is_valid_entity")
}

/// Finds the next entity of a class after `start_handle`; `None` starts the search.
#[track_caller]
pub fn find_entity_by_classname(start_handle: Option<i32>, classname: &str) -> Option<CEntityInstance> {
    expect_api(
        host::find_entity_by_classname(start_handle, classname),
        "entities::find_entity_by_classname",
    )
    .map(|handle| CEntityInstance::new(SchemaObject::from_entity(handle)))
}

/// Finds the next entity by engine target name after `start_handle`; `None` starts the search.
#[track_caller]
pub fn find_entity_by_name(start_handle: Option<i32>, name: &str) -> Option<CEntityInstance> {
    expect_api(host::find_entity_by_name(start_handle, name), "entities::find_entity_by_name")
        .map(|handle| CEntityInstance::new(SchemaObject::from_entity(handle)))
}

/// Returns the first active entity for engine-order traversal.
#[track_caller]
pub fn get_first_active_entity() -> Option<CEntityInstance> {
    expect_api(host::get_first_active_entity(), "entities::get_first_active_entity")
        .map(|handle| CEntityInstance::new(SchemaObject::from_entity(handle)))
}

/// Returns the next active entity after a full handle. Do not remove the current entity before advancing.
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

/// Creates an unspawned entity of this class, or `None` if creation fails. Spawn it after setting parameters.
#[track_caller]
pub fn create_entity_by_name(classname: &str) -> Option<CEntityInstance> {
    expect_api(host::create_entity_by_name(classname), "entities::create_entity_by_name")
        .map(|handle| CEntityInstance::new(SchemaObject::from_entity(handle)))
}

/// Precaches and spawns an entity in the active spawn group. Pass `None` for default parameters.
/// The classname argument overrides any classname in the supplied values. Values still queued for an earlier spawn are rejected.
/// Returns `None` when the SDK cannot return an entity, including asynchronous prefabs and name fixups.
#[track_caller]
pub fn spawn_entity_by_classname(classname: &str, key_values: Option<crate::entity_keyvalues::EntityKeyValues>) -> Option<CEntityInstance> {
    expect_api(
        host::spawn_entity_by_classname(classname, key_values.map(crate::entity_keyvalues::EntityKeyValues::into_host)),
        "entities::spawn_entity_by_classname",
    )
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

    /// Returns the entity index for this checked object.
    #[track_caller]
    pub fn index(&self) -> i32 {
        ent_handle_to_index(self.handle())
    }

    /// Copies the entity's engine class name.
    #[track_caller]
    pub fn classname(&self) -> String {
        expect_api(host::get_entity_classname(self.schema()), "entity::classname")
    }

    /// Copies the entity's target name.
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

    /// Requests removal through the entity's `CBaseEntitySUB_Remove` callback.
    /// The engine chooses when to destroy the object. Once marked for deletion,
    /// the SDK rejects further access; do not read or modify it after this call.
    /// This wrapper does not own the entity.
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

    /// Whether the engine identifies this entity as a weapon.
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
    /// Asks this trigger's engine filters whether `other` is eligible.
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

    /// Dispatches a configured particle from this entity.
    #[track_caller]
    pub fn dispatch_particle(&self, particle: &crate::builders::Particle<'_>) {
        crate::engine::dispatch_particle(self, particle);
    }

    /// Updates both entity and physics collision groups, then refreshes the engine's collision rules.
    #[track_caller]
    pub fn set_collision_group(&self, group: u8) {
        expect_api(host::set_collision_group(self.schema(), group), "CBaseEntity::SetCollisionGroup");
    }

    /// Notifies the engine after collision-rule changes that require recalculation.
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

    /// Stops a named sound event emitted by this entity.
    #[track_caller]
    pub fn stop_sound(&self, sound: &str) {
        crate::engine::stop_sound(self, sound);
    }

    /// Whether the engine identifies this entity as a player pawn.
    #[track_caller]
    pub fn is_player_pawn(&self) -> bool {
        expect_api(host::is_player_pawn(self.schema()), "CBaseEntity::IsPlayerPawn")
    }

    /// Whether the engine identifies this entity as a player controller.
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
    /// Resolves the entity's skeleton instance, if available.
    pub fn get_skeleton_instance(&self) -> Option<CSkeletonInstance> {
        let skeleton = CSkeletonInstance::new(self.schema().skeleton_instance());
        skeleton.is_valid().then_some(skeleton)
    }
}

impl CBaseModelEntity {
    /// Sets the model through the engine. Precache the model resource before use.
    #[track_caller]
    pub fn set_model(&self, model: &str) {
        expect_api(host::set_model(self.schema(), model), "CBaseModelEntity::SetModel");
    }
}

impl CBasePlayerWeapon {
    /// Resolves the weapon's typed static VData, if available.
    pub fn v_data(&self) -> Option<CBasePlayerWeaponVData> {
        self.get_v_data()
    }
}

impl CCSWeaponBase {
    /// Resolves the weapon's typed static VData, if available.
    pub fn v_data(&self) -> Option<CCSWeaponBaseVData> {
        self.get_v_data()
    }

    /// Reads the CS2 weapon type from its VData.
    #[track_caller]
    pub fn weapon_type(&self) -> CSWeaponType {
        CSWeaponType(expect_api(host::get_weapon_type(self.schema()), "weapon::weapon_type") as u32)
    }

    /// Reads the CS2 weapon category from its VData.
    #[track_caller]
    pub fn weapon_category(&self) -> CSWeaponCategory {
        CSWeaponCategory(expect_api(host::get_weapon_category(self.schema()), "weapon::weapon_category") as u32)
    }

    /// Reads the inventory gear slot from weapon VData.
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
