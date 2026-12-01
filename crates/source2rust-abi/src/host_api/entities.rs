use core::ffi::{c_char, c_void};

use crate::{RSSchemaObject, RSSchemaValueType};

pub const IFACE_ENTITY: &[u8] = b"RSEntityApi\0";

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RSDamageParams {
    pub damage: f32,
    pub damage_type: u32,
    pub damage_flags: u64,
    pub force: [f32; 3],
    pub position: [f32; 3],
}

#[repr(C)]
pub struct RSEntityOutput {
    pub output: *mut c_void,
    pub class_name: *const c_char,
    pub name: *const c_char,
    pub activator: i32,
    pub caller: i32,
    pub value: *mut c_void,
    pub delay: f32,
}

pub type RSEntityOutputCallback = unsafe extern "C" fn(output: *const RSEntityOutput) -> i32;

/// Entity lookup, spawning, interaction and output hooks.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSEntityApi {
    pub set_model: Option<unsafe extern "C" fn(object: *const RSSchemaObject, model: *const c_char) -> bool>,
    pub set_gravity: Option<unsafe extern "C" fn(object: *const RSSchemaObject, scale: f32) -> bool>,
    pub set_entity_name: Option<unsafe extern "C" fn(object: *const RSSchemaObject, name: *const c_char) -> bool>,
    pub is_entity_player_pawn: Option<unsafe extern "C" fn(object: *const RSSchemaObject, out_value: *mut u8) -> bool>,
    pub is_entity_player_controller: Option<unsafe extern "C" fn(object: *const RSSchemaObject, out_value: *mut u8) -> bool>,
    pub set_collision_group: Option<unsafe extern "C" fn(object: *const RSSchemaObject, group: u8) -> bool>,
    pub collision_rules_changed: Option<unsafe extern "C" fn(object: *const RSSchemaObject) -> bool>,

    pub ent_index_to_handle: Option<unsafe extern "C" fn(entity_index: i32) -> i32>,
    pub ent_handle_to_index: Option<unsafe extern "C" fn(entity_handle: i32) -> i32>,
    pub is_valid_entity: Option<unsafe extern "C" fn(entity_handle: i32) -> bool>,
    pub get_entity_handle: Option<unsafe extern "C" fn(object: *const RSSchemaObject) -> i32>,
    pub get_entity_classname: Option<unsafe extern "C" fn(object: *const RSSchemaObject) -> *const c_char>,
    pub get_entity_name: Option<unsafe extern "C" fn(object: *const RSSchemaObject) -> *const c_char>,

    pub find_entity_by_classname: Option<unsafe extern "C" fn(start_handle: i32, classname: *const c_char) -> i32>,
    pub find_entity_by_name: Option<unsafe extern "C" fn(start_handle: i32, name: *const c_char) -> i32>,
    pub get_first_active_entity: Option<unsafe extern "C" fn() -> i32>,
    pub get_next_active_entity: Option<unsafe extern "C" fn(entity_handle: i32) -> i32>,

    pub create_entity_by_name: Option<unsafe extern "C" fn(classname: *const c_char) -> i32>,
    pub dispatch_spawn: Option<unsafe extern "C" fn(object: *const RSSchemaObject, key_values: u64) -> bool>,
    pub remove_entity: Option<unsafe extern "C" fn(object: *const RSSchemaObject) -> bool>,

    /// Applies damage through the engine, including damage listeners.
    /// A missing inflictor uses the attacker or world; a missing attacker uses the inflictor.
    pub take_damage: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            inflictor: *const RSSchemaObject,
            attacker: *const RSSchemaObject,
            ability: *const RSSchemaObject,
            params: *const RSDamageParams,
        ) -> bool,
    >,
    pub queue_entity_input: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            input_name: *const c_char,
            activator: *const RSSchemaObject,
            caller: *const RSSchemaObject,
            value: *const c_char,
            delay: f32,
        ) -> bool,
    >,
    pub set_entity_owner: Option<unsafe extern "C" fn(object: *const RSSchemaObject, owner: *const RSSchemaObject) -> bool>,
    pub set_ground_entity: Option<unsafe extern "C" fn(object: *const RSSchemaObject, ground: *const RSSchemaObject) -> bool>,
    pub passes_trigger_filters:
        Option<unsafe extern "C" fn(object: *const RSSchemaObject, other: *const RSSchemaObject, out_value: *mut u8) -> bool>,
    pub use_entity: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            activator: *const RSSchemaObject,
            caller: *const RSSchemaObject,
            value: *const c_char,
            output_id: i32,
        ) -> bool,
    >,

    pub start_touch_entity: Option<unsafe extern "C" fn(object: *const RSSchemaObject, other: *const RSSchemaObject) -> bool>,
    pub touch_entity: Option<unsafe extern "C" fn(object: *const RSSchemaObject, other: *const RSSchemaObject) -> bool>,
    pub end_touch_entity: Option<unsafe extern "C" fn(object: *const RSSchemaObject, other: *const RSSchemaObject) -> bool>,
    pub accept_entity_input: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            input_name: *const c_char,
            activator: *const RSSchemaObject,
            caller: *const RSSchemaObject,
            value: *const c_char,
        ) -> bool,
    >,
    pub set_entity_move_type: Option<unsafe extern "C" fn(object: *const RSSchemaObject, move_type: i32) -> bool>,
    pub teleport_entity:
        Option<unsafe extern "C" fn(object: *const RSSchemaObject, position: *const f32, angles: *const f32, velocity: *const f32) -> bool>,
    pub is_entity_weapon: Option<unsafe extern "C" fn(object: *const RSSchemaObject, out_value: *mut u8) -> bool>,
    pub entity_classname_matches:
        Option<unsafe extern "C" fn(object: *const RSSchemaObject, name: *const c_char, out_value: *mut u8) -> bool>,
    pub entity_get_raw_ptr: Option<unsafe extern "C" fn(object: *const RSSchemaObject) -> *mut c_void>,

    pub get_weapon_vdata_from_key: Option<unsafe extern "C" fn(name: *const c_char) -> *mut c_void>,
    pub get_weapon_vdata: Option<unsafe extern "C" fn(object: *const RSSchemaObject) -> *mut c_void>,
    pub get_weapon_type: Option<unsafe extern "C" fn(object: *const RSSchemaObject, out_value: *mut i32) -> bool>,
    pub get_weapon_category: Option<unsafe extern "C" fn(object: *const RSSchemaObject, out_value: *mut i32) -> bool>,
    pub get_weapon_gear_slot: Option<unsafe extern "C" fn(object: *const RSSchemaObject, out_value: *mut i32) -> bool>,

    pub hook_entity_output:
        Option<unsafe extern "C" fn(classname: *const c_char, output: *const c_char, mode: i32, callback: RSEntityOutputCallback) -> bool>,
    pub unhook_entity_output:
        Option<unsafe extern "C" fn(classname: *const c_char, output: *const c_char, mode: i32, callback: RSEntityOutputCallback) -> bool>,
    pub clear_plugin_entity_outputs: Option<unsafe extern "C" fn(plugin_id: usize)>,

    pub variant_get_type: Option<unsafe extern "C" fn(value: *const c_void) -> i32>,
    pub variant_read: Option<unsafe extern "C" fn(value: *const c_void, kind: RSSchemaValueType, output: *mut u8, size: u32) -> bool>,
    pub variant_write: Option<unsafe extern "C" fn(value: *mut c_void, kind: RSSchemaValueType, input: *const u8, size: u32) -> bool>,
    /// Copies bytes without a terminator. A short buffer returns false and sets the required length.
    pub variant_get_string:
        Option<unsafe extern "C" fn(value: *const c_void, output: *mut u8, capacity: usize, length: *mut usize) -> bool>,
    pub variant_set_string: Option<unsafe extern "C" fn(value: *mut c_void, text: *const c_char) -> bool>,

    /// Borrows the caller's key-values reference for this call. Zero selects SDK defaults.
    pub spawn_entity_by_classname: Option<unsafe extern "C" fn(classname: *const c_char, key_values: u64) -> i32>,
}
