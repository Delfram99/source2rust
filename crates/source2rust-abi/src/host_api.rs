use core::ffi::{c_char, c_void};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RHostApi {
    pub version: i32,
    pub get_interface: unsafe extern "C" fn(name: *const c_char, version: i32) -> *const c_void,
    pub log: unsafe extern "C" fn(level: u32, message: *const c_char),
}

/// Native extensions are retained until host shutdown, after all plugins unload.
/// Callbacks must not unwind. A failed on_load must leave no registered resources.
/// The on_load host pointer is borrowed for that call; copy the table to retain it.
/// Lifecycle callbacks have no active plugin. is_busy must be a side-effect-free query.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RExtensionApi {
    pub size: u32,
    pub version: u32,
    pub on_load: Option<unsafe extern "C" fn(host: *const S2RHostApi) -> bool>,
    pub on_unload: Option<unsafe extern "C" fn()>,
    pub get_interface: Option<unsafe extern "C" fn(name: *const c_char) -> *const c_void>,
    pub is_busy: Option<unsafe extern "C" fn() -> bool>,
    pub clear_plugin: Option<unsafe extern "C" fn(owner: usize)>,
}

pub type S2RGetExtensionApi = unsafe extern "C" fn(version: u32) -> *const S2RExtensionApi;

/// Borrowed engine globals, available to any native extension. Check sdk_abi before use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RNativeEngineApi {
    pub sdk_abi: *const c_char,
    pub get_global: unsafe extern "C" fn(name: *const c_char) -> *mut c_void,
}

/// Game-thread context for native extensions. Registration and userdata remain
/// owned by the extension and must be released before the plugin unloads.
/// Use plugin-owned host registrations or the extension clear_plugin callback.
/// invoke requires a live owner obtained from active; callbacks must not unwind.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RNativePluginContextApi {
    pub active: unsafe extern "C" fn() -> usize,
    pub can_register: unsafe extern "C" fn(usize) -> bool,
    pub invoke: unsafe extern "C" fn(usize, unsafe extern "C" fn(*mut c_void), *mut c_void),
}

pub type S2RNativeConVarCallback = unsafe extern "C" fn(*mut c_void, *mut c_void, i32, *const c_char, *const c_char, *mut c_void);

/// Raw ConVar subscriptions owned by the calling plugin, with deferred callback cleanup.
/// A nonzero token transfers data ownership; failure leaves it with the caller.
/// Callback arguments are borrowed for that invocation. release runs once after the last active callback.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RNativeConVarApi {
    pub hook_global: unsafe extern "C" fn(*mut c_void, S2RNativeConVarCallback, *mut c_void, unsafe extern "C" fn(*mut c_void)) -> usize,
    pub unhook: unsafe extern "C" fn(*mut c_void, usize) -> bool,
}

pub const IFACE_PLAYER: &[u8] = b"S2RPlayerApi\0";
pub const IFACE_LISTENER: &[u8] = b"S2RListenerApi\0";
pub const IFACE_SCHEMA: &[u8] = b"S2RSchemaApi\0";
pub const IFACE_EVENT: &[u8] = b"S2REventApi\0";
pub const IFACE_COMMAND: &[u8] = b"S2RCommandApi\0";
pub const IFACE_ADMIN: &[u8] = b"S2RAdminApi\0";
pub const IFACE_CONSOLE: &[u8] = b"S2RConsoleApi\0";
pub const IFACE_TIMER: &[u8] = b"S2RTimerApi\0";
pub const IFACE_CONVAR: &[u8] = b"S2RConVarApi\0";
pub const IFACE_ENTITY: &[u8] = b"S2REntityApi\0";
pub const IFACE_TRANSMIT: &[u8] = b"S2RTransmitApi\0";
pub const IFACE_USER_MESSAGE: &[u8] = b"S2RUserMessageApi\0";
pub const IFACE_ENGINE: &[u8] = b"S2REngineApi\0";
pub const IFACE_KEYVALUES: &[u8] = b"S2RKeyValuesApi\0";
pub const IFACE_CUSTOM_HUD: &[u8] = b"S2RCustomHudApi\0";
pub const IFACE_TRACE: &[u8] = b"S2RTraceApi\0";
pub const IFACE_NAV_MESH: &[u8] = b"S2RNavMeshApi\0";
pub const IFACE_TRANSLATION: &[u8] = b"S2RTranslationApi\0";
pub const IFACE_MENU: &[u8] = b"S2RMenuApi\0";
pub const IFACE_GAMEDATA: &[u8] = b"S2RGameDataApi\0";
pub const IFACE_INTERFACE: &[u8] = b"S2RInterfaceApi\0";
pub const IFACE_NATIVE_FUNCTION: &[u8] = b"S2RNativeFunctionApi\0";
pub const IFACE_TYPED_HOOK: &[u8] = b"S2RTypedHookApi\0";

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RPlayerApi {
    pub get_controller_handle: Option<unsafe extern "C" fn(slot: i32) -> i32>,
    pub get_pawn_handle: Option<unsafe extern "C" fn(slot: i32) -> i32>,
    pub get_current_pawn_handle: Option<unsafe extern "C" fn(slot: i32) -> i32>,
    pub is_connected: Option<unsafe extern "C" fn(slot: i32) -> bool>,
    pub is_fake_client: Option<unsafe extern "C" fn(slot: i32) -> bool>,
    pub is_authorized: Option<unsafe extern "C" fn(slot: i32) -> bool>,
    pub get_steamid: Option<unsafe extern "C" fn(slot: i32) -> u64>,
    pub get_max_players: Option<unsafe extern "C" fn() -> i32>,
    pub get_count: Option<unsafe extern "C" fn() -> i32>,
    pub kick: Option<unsafe extern "C" fn(slot: i32, reason: *const c_char) -> bool>,
    pub switch_team: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, team: i32) -> bool>,
    pub change_team: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, team: i32) -> bool>,
    pub respawn: Option<unsafe extern "C" fn(object: *const S2RSchemaObject) -> bool>,
    pub commit_suicide: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, explode: bool, force: bool) -> bool>,
    pub teleport: Option<
        unsafe extern "C" fn(object: *const S2RSchemaObject, position: *const f32, angles: *const f32, velocity: *const f32) -> bool,
    >,
    pub set_pawn: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, pawn: *const S2RSchemaObject) -> bool>,
    pub find_picker_entity: Option<unsafe extern "C" fn(object: *const S2RSchemaObject) -> i32>,
    pub snap_view_angles: Option<unsafe extern "C" fn(pawn: *const S2RSchemaObject, angles: *const f32) -> bool>,
    pub equip_weapon: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, weapon: *const S2RSchemaObject) -> bool>,
    pub drop_weapon: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, weapon: *const S2RSchemaObject) -> bool>,
    pub remove_weapon_item: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, weapon: *const S2RSchemaObject) -> bool>,
    pub can_use_weapon: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, weapon: *const S2RSchemaObject) -> bool>,
    pub select_weapon: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, weapon: *const S2RSchemaObject) -> bool>,
    pub switch_weapon: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, weapon: *const S2RSchemaObject) -> bool>,
    pub give_named_item: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, name: *const c_char) -> i32>,
    pub remove_all_items: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, remove_suit: bool) -> bool>,
    pub get_ip: Option<unsafe extern "C" fn(slot: i32) -> *const c_char>,
    pub is_in_game: Option<unsafe extern "C" fn(slot: i32) -> bool>,
    pub ban: Option<unsafe extern "C" fn(slot: i32, duration: f32, kick: bool) -> bool>,
    pub ban_identity: Option<unsafe extern "C" fn(steam_id: u64, duration: f32, kick: bool) -> bool>,
    pub get_userid: Option<unsafe extern "C" fn(slot: i32) -> i32>,
    pub get_client_language: Option<unsafe extern "C" fn(slot: i32) -> *const c_char>,
    pub get_avg_latency: Option<unsafe extern "C" fn(slot: i32) -> f32>,
    pub get_engine_latency: Option<unsafe extern "C" fn(slot: i32) -> f32>,
    pub get_avg_loss: Option<unsafe extern "C" fn(slot: i32, flow: i32) -> f32>,
    pub get_avg_choke: Option<unsafe extern "C" fn(slot: i32, flow: i32) -> f32>,
    pub get_avg_data: Option<unsafe extern "C" fn(slot: i32, flow: i32) -> f32>,
    pub get_avg_packets: Option<unsafe extern "C" fn(slot: i32, flow: i32) -> f32>,
    pub get_time_connected: Option<unsafe extern "C" fn(slot: i32) -> f32>,
    pub get_data_rate: Option<unsafe extern "C" fn(slot: i32) -> i32>,
    pub is_timing_out: Option<unsafe extern "C" fn(slot: i32) -> bool>,
    pub get_total_data: Option<unsafe extern "C" fn(slot: i32, flow: i32) -> u64>,
    pub get_total_packets: Option<unsafe extern "C" fn(slot: i32, flow: i32) -> i32>,
    pub get_sequence_nr: Option<unsafe extern "C" fn(slot: i32, flow: i32) -> i32>,
    pub get_time_since_last_received: Option<unsafe extern "C" fn(slot: i32) -> f32>,
    pub get_remote_frametime: Option<unsafe extern "C" fn(slot: i32) -> f32>,
    pub get_remote_frametime_stddev: Option<unsafe extern "C" fn(slot: i32) -> f32>,
    pub get_remote_unfiltered_frametime: Option<unsafe extern "C" fn(slot: i32) -> f32>,
    pub get_timeout_seconds: Option<unsafe extern "C" fn(slot: i32) -> f32>,
    pub get_time_until_timeout: Option<unsafe extern "C" fn(slot: i32) -> f32>,
    pub is_loopback: Option<unsafe extern "C" fn(slot: i32) -> bool>,
    pub is_localhost: Option<unsafe extern "C" fn(slot: i32) -> bool>,
    pub is_playback: Option<unsafe extern "C" fn(slot: i32) -> bool>,
    pub get_voice_flags: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, flags: *mut u8) -> bool>,
    pub set_voice_flags: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, flags: u8) -> bool>,
    pub get_listen_override:
        Option<unsafe extern "C" fn(receiver: *const S2RSchemaObject, sender: *const S2RSchemaObject, value: *mut u8) -> bool>,
    pub set_listen_override:
        Option<unsafe extern "C" fn(receiver: *const S2RSchemaObject, sender: *const S2RSchemaObject, value: u8) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RListenerApi {
    pub register_listener_with_priority: Option<unsafe extern "C" fn(listener_id: i32, callback: *const c_void, priority: i32) -> bool>,
    pub unregister_listener: Option<unsafe extern "C" fn(listener_id: i32, callback: *const c_void) -> bool>,
}

/// Value layouts accepted by schema field accessors.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum S2RSchemaValueType {
    Int8,
    UInt8,
    Int16,
    UInt16,
    Int32,
    UInt32,
    Int64,
    UInt64,
    Float32,
    Float64,
    Bool,
    Char,
    Enum8,
    Enum16,
    Enum32,
    Enum64,
    Vector2D,
    Vector,
    Vector4D,
    QAngle,
    Quaternion,
    Color,
    Transform,
    Matrix3x4,
    StringToken,
    EntityIndex,
    WorldGroupId,
    EntityHandle,
    ResourceHandle,
}

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum S2RSchemaCollectionAction {
    Resize,
    Insert,
    Remove,
    Swap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RSchemaField {
    pub class_name: *const c_char,
    pub field_name: *const c_char,
    pub index: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RSchemaObject {
    pub entity_handle: i32,
    pub path: *const S2RSchemaField,
    pub path_length: u32,
}

/// Callbacks return true on success. Failed getters leave the output unchanged, except as documented below.
/// Boolean field values use bytes: getters write 0/1, setters treat nonzero as true.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RSchemaApi {
    pub schema_get_int: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            out_value: *mut i32,
        ) -> bool,
    >,
    pub schema_get_float: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            out_value: *mut f32,
        ) -> bool,
    >,
    pub schema_get_bool: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            out_value: *mut u8,
        ) -> bool,
    >,
    pub schema_set_int: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            value: i32,
            change_state: bool,
        ) -> bool,
    >,
    pub schema_set_float: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            value: f32,
            change_state: bool,
        ) -> bool,
    >,
    pub schema_set_bool: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            value: u8,
            change_state: bool,
        ) -> bool,
    >,
    pub schema_get_handle: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            out_value: *mut i32,
        ) -> bool,
    >,
    pub schema_set_handle: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            value: i32,
            change_state: bool,
        ) -> bool,
    >,
    pub schema_is_valid: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, class_name: *const c_char) -> bool>,
    pub schema_read:
        Option<unsafe extern "C" fn(value: *const S2RSchemaObject, kind: S2RSchemaValueType, output: *mut u8, size: u32) -> bool>,
    pub schema_write: Option<
        unsafe extern "C" fn(
            value: *const S2RSchemaObject,
            kind: S2RSchemaValueType,
            input: *const u8,
            size: u32,
            change_state: bool,
        ) -> bool,
    >,
    /// Copies bytes without a terminator; null output queries the length.
    /// A short buffer returns false and sets the required length without writing bytes.
    /// Other failures leave both outputs unchanged.
    pub schema_read_string:
        Option<unsafe extern "C" fn(value: *const S2RSchemaObject, output: *mut u8, capacity: u32, length: *mut u32) -> bool>,
    pub schema_write_string: Option<unsafe extern "C" fn(value: *const S2RSchemaObject, input: *const c_char, change_state: bool) -> bool>,
    pub schema_collection_count: Option<unsafe extern "C" fn(value: *const S2RSchemaObject, count: *mut u32) -> bool>,
    pub schema_collection_edit: Option<
        unsafe extern "C" fn(
            value: *const S2RSchemaObject,
            action: S2RSchemaCollectionAction,
            index: u32,
            count: u32,
            change_state: bool,
        ) -> bool,
    >,
    pub schema_state_changed: Option<unsafe extern "C" fn(value: *const S2RSchemaObject) -> bool>,
    /// The following five layout queries read an immutable snapshot and may run on any thread.
    pub schema_get_offset: Option<unsafe extern "C" fn(class_name: *const c_char, field_name: *const c_char, output: *mut i32) -> bool>,
    pub schema_get_class_size: Option<unsafe extern "C" fn(class_name: *const c_char, output: *mut i32) -> bool>,
    pub schema_get_field_size: Option<unsafe extern "C" fn(class_name: *const c_char, field_name: *const c_char, output: *mut i32) -> bool>,
    pub schema_class_exists: Option<unsafe extern "C" fn(class_name: *const c_char, output: *mut u8) -> bool>,
    pub schema_has_field: Option<unsafe extern "C" fn(class_name: *const c_char, field_name: *const c_char, output: *mut u8) -> bool>,
    /// Uses the live network serializer database; game thread only.
    pub schema_is_networked: Option<unsafe extern "C" fn(class_name: *const c_char, field_name: *const c_char, output: *mut u8) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2REventContext {
    pub dont_broadcast: bool,
}

pub type S2REventCallback = unsafe extern "C" fn(event: *mut c_void, context: *mut S2REventContext) -> i32;

#[repr(C)]
/// Event pointers are borrowed except those returned by `create_event`.
/// `fire_event` and `cancel_event` consume created events. Returned strings are borrowed until the next mutation.
#[derive(Clone, Copy, Default)]
pub struct S2REventApi {
    pub hook_event: Option<unsafe extern "C" fn(name: *const c_char, mode: i32, callback: S2REventCallback) -> bool>,
    pub unhook_event: Option<unsafe extern "C" fn(name: *const c_char, mode: i32, callback: S2REventCallback) -> bool>,
    pub create_event: Option<unsafe extern "C" fn(name: *const c_char, force: bool) -> *mut c_void>,
    pub fire_event: Option<unsafe extern "C" fn(event: *mut c_void, dont_broadcast: bool) -> bool>,
    pub cancel_event: Option<unsafe extern "C" fn(event: *mut c_void) -> bool>,
    pub load_events_from_file: Option<unsafe extern "C" fn(path: *const c_char, search_all: bool) -> i32>,
    pub fire_event_to_client: Option<unsafe extern "C" fn(event: *mut c_void, slot: i32) -> bool>,
    pub event_intern_key: Option<unsafe extern "C" fn(key: *const c_char) -> u32>,
    pub event_get_bool_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32) -> bool>,
    pub event_get_int_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32) -> i32>,
    pub event_get_float_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32) -> f32>,
    pub event_get_string_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32) -> *const c_char>,
    pub event_get_uint64_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32) -> u64>,
    pub event_get_ptr_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32) -> *mut c_void>,
    pub event_get_player_slot_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32) -> i32>,
    pub event_get_player_pawn_handle_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32) -> i32>,
    pub event_get_entity_handle_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32) -> i32>,
    pub event_get_player_controller_handle_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32) -> i32>,
    pub event_set_bool_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32, value: bool) -> bool>,
    pub event_set_int_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32, value: i32) -> bool>,
    pub event_set_float_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32, value: f32) -> bool>,
    pub event_set_string_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32, value: *const c_char) -> bool>,
    pub event_set_uint64_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32, value: u64) -> bool>,
    pub event_set_player_slot_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32, value: i32) -> bool>,
    pub event_set_entity_handle_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32, value: i32) -> bool>,
    pub event_set_player_controller_handle_by_key: Option<unsafe extern "C" fn(event: *mut c_void, key: u32, value: i32) -> bool>,
    pub clear_plugin_events: Option<unsafe extern "C" fn(plugin_id: usize)>,
    pub event_get_name: Option<unsafe extern "C" fn(event: *mut c_void) -> *const c_char>,
}

/// Strings and argument pointers are borrowed for the duration of the callback.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RCommandArgs {
    pub count: i32,
    pub values: *const *const c_char,
    pub command_line: *const c_char,
    pub args_string: *const c_char,
}

pub type S2RCommandCallback = Option<unsafe extern "C" fn(slot: i32, context: i32, args: *const S2RCommandArgs)>;
pub type S2RCommandListenerCallback = Option<unsafe extern "C" fn(slot: i32, context: i32, args: *const S2RCommandArgs) -> i32>;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RCommandApi {
    pub register_command: Option<
        unsafe extern "C" fn(
            name: *const c_char,
            description: *const c_char,
            callback: S2RCommandCallback,
            flags: u32,
            group: *const c_char,
        ) -> bool,
    >,
    pub add_command_listener:
        Option<unsafe extern "C" fn(name: *const c_char, hook_mode: i32, callback: S2RCommandListenerCallback) -> bool>,
    pub remove_command_listener:
        Option<unsafe extern "C" fn(name: *const c_char, hook_mode: i32, callback: S2RCommandListenerCallback) -> bool>,
    pub client_command: Option<unsafe extern "C" fn(slot: i32, command: *const c_char)>,
    pub fake_client_command: Option<unsafe extern "C" fn(slot: i32, command: *const c_char)>,
    pub clear_plugin_commands: Option<unsafe extern "C" fn(plugin_id: usize)>,
    /// Removes only a command owned by the active plugin. False means absent or not owned.
    pub remove_command: Option<unsafe extern "C" fn(name: *const c_char) -> bool>,
}

/// Portion of the admin cache rebuilt by provider plugins.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2RAdminCachePart {
    /// Global command and command-group flag overrides.
    Overrides = 0,
    /// Group records; clearing this part also invalidates admin records.
    Groups = 1,
    /// Individual admin records and player assignments.
    Admins = 2,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RAdminApi {
    pub create_admin: Option<unsafe extern "C" fn(name: *const c_char) -> u64>,
    pub remove_admin: Option<unsafe extern "C" fn(id: u64) -> bool>,
    pub create_auth_method: Option<unsafe extern "C" fn(name: *const c_char) -> bool>,
    pub bind_identity: Option<unsafe extern "C" fn(id: u64, method: *const c_char, identity: *const c_char) -> bool>,
    pub find_admin: Option<unsafe extern "C" fn(method: *const c_char, identity: *const c_char) -> u64>,
    pub admin_name: Option<unsafe extern "C" fn(id: u64) -> *const c_char>,
    pub admin_password: Option<unsafe extern "C" fn(id: u64) -> *const c_char>,
    pub set_admin_password: Option<unsafe extern "C" fn(id: u64, password: *const c_char) -> bool>,
    pub admin_flags: Option<unsafe extern "C" fn(id: u64, effective: bool) -> u32>,
    pub set_admin_flags: Option<unsafe extern "C" fn(id: u64, flags: u32, effective: bool) -> bool>,
    pub change_admin_flags: Option<unsafe extern "C" fn(id: u64, flags: u32, enabled: bool) -> bool>,
    pub admin_immunity: Option<unsafe extern "C" fn(id: u64) -> u32>,
    pub set_admin_immunity: Option<unsafe extern "C" fn(id: u64, value: u32) -> u32>,
    pub inherit_group: Option<unsafe extern "C" fn(id: u64, group: u64) -> bool>,
    pub admin_group_count: Option<unsafe extern "C" fn(id: u64) -> usize>,
    pub admin_group: Option<unsafe extern "C" fn(id: u64, index: usize) -> u64>,
    pub create_group: Option<unsafe extern "C" fn(name: *const c_char) -> u64>,
    pub find_group: Option<unsafe extern "C" fn(name: *const c_char) -> u64>,
    pub group_name: Option<unsafe extern "C" fn(id: u64) -> *const c_char>,
    pub group_flags: Option<unsafe extern "C" fn(id: u64) -> u32>,
    pub change_group_flags: Option<unsafe extern "C" fn(id: u64, flags: u32, enabled: bool) -> bool>,
    pub group_immunity: Option<unsafe extern "C" fn(id: u64) -> u32>,
    pub set_group_immunity: Option<unsafe extern "C" fn(id: u64, value: u32) -> u32>,
    pub add_group_immunity: Option<unsafe extern "C" fn(id: u64, other: u64) -> bool>,
    pub group_immunity_count: Option<unsafe extern "C" fn(id: u64) -> usize>,
    pub group_immunity_at: Option<unsafe extern "C" fn(id: u64, index: usize) -> u64>,
    pub set_group_override: Option<unsafe extern "C" fn(id: u64, name: *const c_char, kind: u32, allow: bool) -> bool>,
    pub group_override: Option<unsafe extern "C" fn(id: u64, name: *const c_char, kind: u32, out: *mut bool) -> bool>,
    pub set_override: Option<unsafe extern "C" fn(name: *const c_char, kind: u32, flags: u32) -> bool>,
    pub get_override: Option<unsafe extern "C" fn(name: *const c_char, kind: u32, out: *mut u32) -> bool>,
    pub unset_override: Option<unsafe extern "C" fn(name: *const c_char, kind: u32) -> bool>,
    pub get_player_admin: Option<unsafe extern "C" fn(slot: i32) -> u64>,
    pub set_player_admin: Option<unsafe extern "C" fn(slot: i32, id: u64, temporary: bool) -> bool>,
    pub player_flags: Option<unsafe extern "C" fn(slot: i32, effective: bool) -> u32>,
    pub set_player_flags: Option<unsafe extern "C" fn(slot: i32, flags: u32) -> bool>,
    pub change_player_flags: Option<unsafe extern "C" fn(slot: i32, flags: u32, enabled: bool) -> bool>,
    pub recheck_player: Option<unsafe extern "C" fn(slot: i32) -> bool>,
    pub recheck_players: Option<unsafe extern "C" fn()>,
    pub dump_cache: Option<unsafe extern "C" fn(part: u32, rebuild: bool) -> bool>,
    pub immunity_mode: Option<unsafe extern "C" fn() -> u32>,
    pub set_immunity_mode: Option<unsafe extern "C" fn(mode: u32) -> bool>,
    pub set_flag_char: Option<unsafe extern "C" fn(flag: u32, letter: u8) -> bool>,
    pub find_flag: Option<unsafe extern "C" fn(letter: u8) -> i32>,
    pub flag_char: Option<unsafe extern "C" fn(flag: u32) -> u8>,
    pub read_flags: Option<unsafe extern "C" fn(value: *const c_char, consumed: *mut usize) -> u32>,
    pub check_access: Option<unsafe extern "C" fn(slot: i32, command: *const c_char, flags: u32, override_only: bool) -> bool>,
    pub can_admin_target: Option<unsafe extern "C" fn(source: u64, target: u64) -> bool>,
    pub can_target: Option<unsafe extern "C" fn(source: i32, target: i32) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RConsoleApi {
    pub print_to_server: Option<unsafe extern "C" fn(message: *const c_char)>,
    pub print_to_client: Option<unsafe extern "C" fn(slot: i32, destination: i32, message: *const c_char)>,
    pub print_to_all_clients: Option<unsafe extern "C" fn(destination: i32, message: *const c_char)>,
    pub print_center_html: Option<unsafe extern "C" fn(slot: i32, message: *const c_char, duration: i32)>,
    pub print_center_html_all: Option<unsafe extern "C" fn(message: *const c_char, duration: i32)>,
    pub enable_html_hud_fix: Option<unsafe extern "C" fn()>,
}

pub type S2RTimerCallback = unsafe extern "C" fn(timer_id: usize, user_data: *mut c_void) -> bool;
pub type S2RTimerDrop = unsafe extern "C" fn(user_data: *mut c_void);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RTimerApi {
    pub create_timer: Option<
        unsafe extern "C" fn(
            delay: f64,
            callback: S2RTimerCallback,
            user_data: *mut c_void,
            flags: u32,
            drop_callback: S2RTimerDrop,
        ) -> usize,
    >,
    pub kill_timer: Option<unsafe extern "C" fn(timer_id: usize) -> bool>,
    pub reschedule_timer: Option<unsafe extern "C" fn(timer_id: usize, delay: f64) -> bool>,
    pub clear_plugin: Option<unsafe extern "C" fn(plugin_id: usize)>,
}

pub type S2RConVarChangeCallback =
    unsafe extern "C" fn(handle: u64, old_value: *const c_char, new_value: *const c_char, user_data: *mut c_void);
pub type S2RConVarQueryCallback =
    unsafe extern "C" fn(slot: i32, status: i32, name: *const c_char, value: *const c_char, user_data: *mut c_void);
pub type S2RConVarDrop = unsafe extern "C" fn(user_data: *mut c_void);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RConVarApi {
    pub create_convar_bool: Option<unsafe extern "C" fn(name: *const c_char, description: *const c_char, value: bool, flags: u64) -> u64>,
    pub create_convar_i32: Option<
        unsafe extern "C" fn(
            name: *const c_char,
            description: *const c_char,
            value: i32,
            flags: u64,
            min: *const i32,
            max: *const i32,
        ) -> u64,
    >,
    pub create_convar_f32: Option<
        unsafe extern "C" fn(
            name: *const c_char,
            description: *const c_char,
            value: f32,
            flags: u64,
            min: *const f32,
            max: *const f32,
        ) -> u64,
    >,
    pub create_convar_string:
        Option<unsafe extern "C" fn(name: *const c_char, description: *const c_char, value: *const c_char, flags: u64) -> u64>,
    pub find_convar: Option<unsafe extern "C" fn(name: *const c_char) -> u64>,
    pub get_convar_bool: Option<unsafe extern "C" fn(handle: u64, value: *mut bool) -> bool>,
    pub get_convar_i32: Option<unsafe extern "C" fn(handle: u64, value: *mut i32) -> bool>,
    pub get_convar_f32: Option<unsafe extern "C" fn(handle: u64, value: *mut f32) -> bool>,
    pub get_convar_string: Option<unsafe extern "C" fn(handle: u64) -> *const c_char>,
    pub set_convar_bool: Option<unsafe extern "C" fn(handle: u64, value: bool) -> bool>,
    pub set_convar_i32: Option<unsafe extern "C" fn(handle: u64, value: i32) -> bool>,
    pub set_convar_f32: Option<unsafe extern "C" fn(handle: u64, value: f32) -> bool>,
    pub set_convar_string: Option<unsafe extern "C" fn(handle: u64, value: *const c_char) -> bool>,
    pub get_convar_flags: Option<unsafe extern "C" fn(handle: u64, flags: *mut u64) -> bool>,
    pub set_convar_flags: Option<unsafe extern "C" fn(handle: u64, flags: u64) -> bool>,
    pub get_client_convar_value: Option<unsafe extern "C" fn(slot: i32, name: *const c_char) -> *const c_char>,
    pub query_client_convar_value: Option<
        unsafe extern "C" fn(
            slot: i32,
            name: *const c_char,
            callback: S2RConVarQueryCallback,
            user_data: *mut c_void,
            drop_callback: S2RConVarDrop,
        ) -> bool,
    >,
    pub hook_convar_change: Option<
        unsafe extern "C" fn(handle: u64, callback: S2RConVarChangeCallback, user_data: *mut c_void, drop_callback: S2RConVarDrop) -> usize,
    >,
    pub unhook_convar_change: Option<unsafe extern "C" fn(hook_id: usize) -> bool>,
    pub replicate_convar_to_client: Option<unsafe extern "C" fn(slot: i32, name: *const c_char, value: *const c_char) -> bool>,
    pub convar_get_value_ptr: Option<unsafe extern "C" fn(handle: u64) -> *mut c_void>,
    pub send_multiple_convar_values:
        Option<unsafe extern "C" fn(slot: i32, names: *const *const c_char, values: *const *const c_char, count: u32) -> bool>,
    pub clear_plugin: Option<unsafe extern "C" fn(plugin_id: usize)>,
    /// Borrowed engine name; copy before returning control to the host.
    pub get_convar_name: Option<unsafe extern "C" fn(handle: u64) -> *const c_char>,
    /// Writes the s2sdk EConVarType discriminant as an i32.
    pub get_convar_type: Option<unsafe extern "C" fn(handle: u64, value: *mut i32) -> bool>,
    /// Vector pointers address three contiguous f32 components (x, y, z).
    pub create_convar_vector:
        Option<unsafe extern "C" fn(name: *const c_char, description: *const c_char, value: *const f32, flags: u64) -> u64>,
    pub get_convar_vector: Option<unsafe extern "C" fn(handle: u64, value: *mut f32) -> bool>,
    pub set_convar_vector: Option<unsafe extern "C" fn(handle: u64, value: *const f32) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct S2RDamageParams {
    pub damage: f32,
    pub damage_type: u32,
    pub damage_flags: u64,
    pub force: [f32; 3],
    pub position: [f32; 3],
}

#[repr(C)]
pub struct S2REntityOutput {
    pub output: *mut c_void,
    pub class_name: *const c_char,
    pub name: *const c_char,
    pub activator: i32,
    pub caller: i32,
    pub value: *mut c_void,
    pub delay: f32,
}

pub type S2REntityOutputCallback = unsafe extern "C" fn(output: *const S2REntityOutput) -> i32;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2REntityApi {
    pub set_model: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, model: *const c_char) -> bool>,
    pub set_gravity: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, scale: f32) -> bool>,
    pub set_entity_name: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, name: *const c_char) -> bool>,
    pub is_entity_player_pawn: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, out_value: *mut u8) -> bool>,
    pub is_entity_player_controller: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, out_value: *mut u8) -> bool>,
    pub set_collision_group: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, group: u8) -> bool>,
    pub collision_rules_changed: Option<unsafe extern "C" fn(object: *const S2RSchemaObject) -> bool>,
    pub ent_index_to_handle: Option<unsafe extern "C" fn(entity_index: i32) -> i32>,
    pub ent_handle_to_index: Option<unsafe extern "C" fn(entity_handle: i32) -> i32>,
    pub is_valid_entity: Option<unsafe extern "C" fn(entity_handle: i32) -> bool>,
    pub get_entity_handle: Option<unsafe extern "C" fn(object: *const S2RSchemaObject) -> i32>,
    pub get_entity_classname: Option<unsafe extern "C" fn(object: *const S2RSchemaObject) -> *const c_char>,
    pub get_entity_name: Option<unsafe extern "C" fn(object: *const S2RSchemaObject) -> *const c_char>,
    pub find_entity_by_classname: Option<unsafe extern "C" fn(start_handle: i32, classname: *const c_char) -> i32>,
    pub find_entity_by_name: Option<unsafe extern "C" fn(start_handle: i32, name: *const c_char) -> i32>,
    pub get_first_active_entity: Option<unsafe extern "C" fn() -> i32>,
    pub get_next_active_entity: Option<unsafe extern "C" fn(entity_handle: i32) -> i32>,
    pub create_entity_by_name: Option<unsafe extern "C" fn(classname: *const c_char) -> i32>,
    pub dispatch_spawn: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, key_values: u64) -> bool>,
    pub remove_entity: Option<unsafe extern "C" fn(object: *const S2RSchemaObject) -> bool>,
    /// Applies damage through the engine, including damage listeners.
    /// A missing inflictor uses the attacker or world; a missing attacker uses the inflictor.
    pub take_damage: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            inflictor: *const S2RSchemaObject,
            attacker: *const S2RSchemaObject,
            ability: *const S2RSchemaObject,
            params: *const S2RDamageParams,
        ) -> bool,
    >,
    pub queue_entity_input: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            input_name: *const c_char,
            activator: *const S2RSchemaObject,
            caller: *const S2RSchemaObject,
            value: *const c_char,
            delay: f32,
        ) -> bool,
    >,
    pub set_entity_owner: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, owner: *const S2RSchemaObject) -> bool>,
    pub set_ground_entity: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, ground: *const S2RSchemaObject) -> bool>,
    pub passes_trigger_filters:
        Option<unsafe extern "C" fn(object: *const S2RSchemaObject, other: *const S2RSchemaObject, out_value: *mut u8) -> bool>,
    pub use_entity: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            activator: *const S2RSchemaObject,
            caller: *const S2RSchemaObject,
            value: *const c_char,
            output_id: i32,
        ) -> bool,
    >,
    pub start_touch_entity: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, other: *const S2RSchemaObject) -> bool>,
    pub touch_entity: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, other: *const S2RSchemaObject) -> bool>,
    pub end_touch_entity: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, other: *const S2RSchemaObject) -> bool>,
    pub accept_entity_input: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            input_name: *const c_char,
            activator: *const S2RSchemaObject,
            caller: *const S2RSchemaObject,
            value: *const c_char,
        ) -> bool,
    >,
    pub set_entity_move_type: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, move_type: i32) -> bool>,
    pub teleport_entity: Option<
        unsafe extern "C" fn(object: *const S2RSchemaObject, position: *const f32, angles: *const f32, velocity: *const f32) -> bool,
    >,
    pub is_entity_weapon: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, out_value: *mut u8) -> bool>,
    pub entity_classname_matches:
        Option<unsafe extern "C" fn(object: *const S2RSchemaObject, name: *const c_char, out_value: *mut u8) -> bool>,
    pub entity_get_raw_ptr: Option<unsafe extern "C" fn(object: *const S2RSchemaObject) -> *mut c_void>,
    pub get_weapon_vdata_from_key: Option<unsafe extern "C" fn(name: *const c_char) -> *mut c_void>,
    pub get_weapon_vdata: Option<unsafe extern "C" fn(object: *const S2RSchemaObject) -> *mut c_void>,
    pub get_weapon_type: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, out_value: *mut i32) -> bool>,
    pub get_weapon_category: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, out_value: *mut i32) -> bool>,
    pub get_weapon_gear_slot: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, out_value: *mut i32) -> bool>,
    pub hook_entity_output:
        Option<unsafe extern "C" fn(classname: *const c_char, output: *const c_char, mode: i32, callback: S2REntityOutputCallback) -> bool>,
    pub unhook_entity_output:
        Option<unsafe extern "C" fn(classname: *const c_char, output: *const c_char, mode: i32, callback: S2REntityOutputCallback) -> bool>,
    pub clear_plugin_entity_outputs: Option<unsafe extern "C" fn(plugin_id: usize)>,
    pub variant_get_type: Option<unsafe extern "C" fn(value: *const c_void) -> i32>,
    pub variant_read: Option<unsafe extern "C" fn(value: *const c_void, kind: S2RSchemaValueType, output: *mut u8, size: u32) -> bool>,
    pub variant_write: Option<unsafe extern "C" fn(value: *mut c_void, kind: S2RSchemaValueType, input: *const u8, size: u32) -> bool>,
    /// Copies bytes without a terminator. A short buffer returns false and sets the required length.
    pub variant_get_string:
        Option<unsafe extern "C" fn(value: *const c_void, output: *mut u8, capacity: usize, length: *mut usize) -> bool>,
    pub variant_set_string: Option<unsafe extern "C" fn(value: *mut c_void, text: *const c_char) -> bool>,
    /// Borrows the caller's key-values reference for this call. Zero selects SDK defaults.
    pub spawn_entity_by_classname: Option<unsafe extern "C" fn(classname: *const c_char, key_values: u64) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RTransmitApi {
    pub transmit_set_entity: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_clear_entity: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_is_entity_set: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32) -> bool>,
    pub transmit_set_non_players: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_clear_non_players: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_is_non_players_set: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32) -> bool>,
    pub transmit_set_out_of_pvs: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_clear_out_of_pvs: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_is_out_of_pvs_set: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32) -> bool>,
    pub transmit_set_hltv: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_clear_hltv: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_is_hltv_set: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32) -> bool>,
    pub transmit_get_player_slot: Option<unsafe extern "C" fn(info_handle: u64) -> i32>,
    pub transmit_is_full_update: Option<unsafe extern "C" fn(info_handle: u64) -> bool>,
}

pub type S2RUserMessageCallback = unsafe extern "C" fn(message: u64) -> i32;

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum S2RUserMessageValueType {
    Int32,
    Int64,
    UInt32,
    UInt64,
    Float32,
    Float64,
    Bool,
    Vector2D,
    Vector,
    QAngle,
    Color,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RUserMessageApi {
    pub umsg_create: Option<unsafe extern "C" fn(name: *const c_char) -> u64>,
    pub umsg_destroy: Option<unsafe extern "C" fn(message: u64) -> bool>,
    pub umsg_send: Option<unsafe extern "C" fn(message: u64) -> bool>,
    pub umsg_get_name: Option<unsafe extern "C" fn(message: u64) -> *const c_char>,
    pub umsg_get_id: Option<unsafe extern "C" fn(message: u64) -> i32>,
    pub umsg_get_recipients: Option<unsafe extern "C" fn(message: u64, output: *mut u64) -> bool>,
    pub umsg_set_recipients: Option<unsafe extern "C" fn(message: u64, recipients: u64) -> bool>,
    pub umsg_get_reliable: Option<unsafe extern "C" fn(message: u64, output: *mut u8) -> bool>,
    pub umsg_set_reliable: Option<unsafe extern "C" fn(message: u64, reliable: bool) -> bool>,
    pub umsg_has_field: Option<unsafe extern "C" fn(message: u64, field: *const c_char, output: *mut u8) -> bool>,
    pub umsg_read: Option<
        unsafe extern "C" fn(
            message: u64,
            field: *const c_char,
            index: i32,
            kind: S2RUserMessageValueType,
            output: *mut u8,
            size: u32,
        ) -> bool,
    >,
    pub umsg_write: Option<
        unsafe extern "C" fn(
            message: u64,
            field: *const c_char,
            index: i32,
            kind: S2RUserMessageValueType,
            input: *const u8,
            size: u32,
        ) -> bool,
    >,
    /// Copies bytes without a terminator. A short buffer returns false and sets the required length.
    /// Other failures leave the length unchanged. Both string and bytes fields use this contract.
    pub umsg_read_string: Option<
        unsafe extern "C" fn(message: u64, field: *const c_char, index: i32, output: *mut u8, capacity: u32, length: *mut u32) -> bool,
    >,
    pub umsg_write_string:
        Option<unsafe extern "C" fn(message: u64, field: *const c_char, index: i32, input: *const u8, length: u32) -> bool>,
    pub umsg_repeated_count: Option<unsafe extern "C" fn(message: u64, field: *const c_char, output: *mut i32) -> bool>,
    pub umsg_remove_repeated: Option<unsafe extern "C" fn(message: u64, field: *const c_char, index: i32) -> bool>,
    pub umsg_add_message: Option<unsafe extern "C" fn(message: u64, field: *const c_char, index: *mut i32) -> bool>,
    pub umsg_clear_field: Option<unsafe extern "C" fn(message: u64, field: *const c_char) -> bool>,
    pub umsg_debug_string: Option<unsafe extern "C" fn(message: u64, output: *mut u8, capacity: u32, length: *mut u32) -> bool>,
    pub umsg_hook: Option<unsafe extern "C" fn(message_id: i32, mode: i32, incoming: bool, callback: S2RUserMessageCallback) -> bool>,
    pub umsg_unhook: Option<unsafe extern "C" fn(message_id: i32, mode: i32, incoming: bool, callback: S2RUserMessageCallback) -> bool>,
    pub clear_plugin: Option<unsafe extern "C" fn(plugin_id: usize)>,
    pub umsg_create_by_id: Option<unsafe extern "C" fn(message_id: i32) -> u64>,
    /// Borrows the full protobuf type name for the valid message; null on an invalid handle.
    pub umsg_get_type_name: Option<unsafe extern "C" fn(message: u64) -> *const c_char>,
    /// Returns the incoming sender slot; -1 for outgoing messages or an invalid handle.
    pub umsg_get_sender: Option<unsafe extern "C" fn(message: u64) -> i32>,
}

pub type S2REngineTaskFn = unsafe extern "C" fn(user_data: *mut c_void);
pub type S2RCreateInterfaceFn = unsafe extern "C" fn(name: *const c_char, status: *mut i32) -> *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2REngineApi {
    pub get_current_map: Option<unsafe extern "C" fn() -> *const c_char>,
    pub is_map_valid: Option<unsafe extern "C" fn(map: *const c_char) -> bool>,
    pub get_game_time: Option<unsafe extern "C" fn() -> f32>,
    pub get_game_tick_count: Option<unsafe extern "C" fn() -> i32>,
    pub get_game_frame_time: Option<unsafe extern "C" fn() -> f32>,
    pub get_max_clients: Option<unsafe extern "C" fn() -> i32>,
    pub get_engine_time: Option<unsafe extern "C" fn() -> f64>,
    pub get_game_directory: Option<unsafe extern "C" fn() -> *const c_char>,
    pub is_server_paused: Option<unsafe extern "C" fn() -> bool>,
    pub precache_resource: Option<unsafe extern "C" fn(resource: *const c_char) -> bool>,
    pub is_resource_precached: Option<unsafe extern "C" fn(resource: *const c_char) -> bool>,
    pub server_command: Option<unsafe extern "C" fn(command: *const c_char)>,
    pub get_game_rules_proxy: Option<unsafe extern "C" fn() -> i32>,
    pub get_game_rules: Option<unsafe extern "C" fn() -> i32>,
    pub get_game_team_manager: Option<unsafe extern "C" fn(team: i32) -> i32>,
    pub get_game_team_score: Option<unsafe extern "C" fn(team: i32, score: *mut i32) -> bool>,
    pub get_game_player_count: Option<unsafe extern "C" fn(team: i32, count: *mut i32) -> bool>,
    pub get_game_total_rounds_played: Option<unsafe extern "C" fn(rounds: *mut i32) -> bool>,
    pub terminate_round: Option<unsafe extern "C" fn(delay: f32, reason: i32) -> bool>,
    pub emit_sound: Option<
        unsafe extern "C" fn(object: *const S2RSchemaObject, sound_name: *const c_char, pitch: i32, volume: f32, delay: f32) -> bool,
    >,
    pub stop_sound: Option<unsafe extern "C" fn(object: *const S2RSchemaObject, sound_name: *const c_char) -> bool>,
    pub dispatch_particle: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            name: *const c_char,
            attachment: i32,
            attachment_point: i8,
            attachment_name: *const c_char,
            recipients: u64,
        ) -> bool,
    >,
    pub emit_sound_to_client: Option<
        unsafe extern "C" fn(
            slot: i32,
            sound_name: *const c_char,
            volume: f32,
            flags: i32,
            pitch: i32,
            origin_x: f32,
            origin_y: f32,
            origin_z: f32,
            sound_time: f32,
        ) -> bool,
    >,
    pub get_public_address: Option<unsafe extern "C" fn(only_base: bool) -> *const c_char>,
    pub get_local_address: Option<unsafe extern "C" fn(only_base: bool) -> *const c_char>,
    pub query_interface: Option<unsafe extern "C" fn(module_name: *const c_char, interface_name: *const c_char) -> *mut c_void>,
    pub get_factory: Option<
        unsafe extern "C" fn(
            module: *const c_char,
            synthetic: bool,
        ) -> Option<unsafe extern "C" fn(name: *const c_char, status: *mut i32) -> *mut c_void>,
    >,
    pub match_interface: Option<unsafe extern "C" fn(factory: S2RCreateInterfaceFn, name: *const c_char, minimum: i32) -> *mut c_void>,
    pub get_tick_interval: Option<unsafe extern "C" fn() -> f64>,
    pub get_ticked_time: Option<unsafe extern "C" fn() -> f64>,
    pub is_dedicated_server: Option<unsafe extern "C" fn() -> bool>,
    pub get_server_language: Option<unsafe extern "C" fn() -> *const c_char>,
    pub get_follow_cs2_guidelines: Option<unsafe extern "C" fn() -> bool>,
    pub next_frame: Option<unsafe extern "C" fn(callback: S2REngineTaskFn, user_data: *mut c_void, drop_callback: S2REngineTaskFn) -> bool>,
    pub next_world_update:
        Option<unsafe extern "C" fn(callback: S2REngineTaskFn, user_data: *mut c_void, drop_callback: S2REngineTaskFn) -> bool>,
    pub clear_plugin_resources: Option<unsafe extern "C" fn(plugin_id: usize)>,
    /// Game-thread registration. Executes on the first scheduler pass at or after tick;
    /// map end or plugin unload releases pending callbacks without invoking them.
    pub run_on_tick:
        Option<unsafe extern "C" fn(tick: i32, callback: S2REngineTaskFn, user_data: *mut c_void, drop_callback: S2REngineTaskFn) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct S2RColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// Scalars use their native widths, bool uses u8, and math values use packed component arrays.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum S2REntityKeyValueType {
    Bool,
    Int32,
    UInt32,
    Int64,
    UInt64,
    Float32,
    Float64,
    Pointer,
    StringToken,
    EntityHandle,
    Color,
    Vector,
    Vector2D,
    Vector4D,
    Quaternion,
    QAngle,
    Matrix3x4,
}

/// KV1 child handles borrow their tree; only owned roots may be destroyed or attached.
/// Entity KV handles own references to CEntityKeyValues and use a separate release function.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RKeyValuesApi {
    pub kv_create: Option<unsafe extern "C" fn(name: *const c_char) -> u64>,
    pub kv_destroy: Option<unsafe extern "C" fn(handle: u64)>,
    pub kv_make_copy: Option<unsafe extern "C" fn(handle: u64) -> u64>,
    pub kv_clear: Option<unsafe extern "C" fn(handle: u64)>,
    pub kv_get_name: Option<unsafe extern "C" fn(handle: u64) -> *const c_char>,
    pub kv_set_name: Option<unsafe extern "C" fn(handle: u64, name: *const c_char)>,
    pub kv_find_key: Option<unsafe extern "C" fn(handle: u64, key_name: *const c_char) -> u64>,
    pub kv_find_or_create_key: Option<unsafe extern "C" fn(handle: u64, key_name: *const c_char) -> u64>,
    pub kv_create_key: Option<unsafe extern "C" fn(handle: u64, key_name: *const c_char) -> u64>,
    pub kv_create_new_key: Option<unsafe extern "C" fn(handle: u64) -> u64>,
    pub kv_add_sub_key: Option<unsafe extern "C" fn(handle: u64, sub_handle: u64)>,
    pub kv_get_first_sub_key: Option<unsafe extern "C" fn(handle: u64) -> u64>,
    pub kv_get_next_key: Option<unsafe extern "C" fn(handle: u64) -> u64>,
    pub kv_is_empty: Option<unsafe extern "C" fn(handle: u64, key_name: *const c_char) -> bool>,
    pub kv_get_int: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, default_value: i32) -> i32>,
    pub kv_get_float: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, default_value: f32) -> f32>,
    pub kv_get_string: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, default_value: *const c_char) -> *const c_char>,
    pub kv_get_bool: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, default_value: bool) -> bool>,
    pub kv_get_color: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, default_value: S2RColor) -> S2RColor>,
    pub kv_get_ptr: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, default_value: *mut c_void) -> *mut c_void>,
    pub kv_set_int: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: i32)>,
    pub kv_set_float: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: f32)>,
    pub kv_set_string: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: *const c_char)>,
    pub kv_set_bool: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: bool)>,
    pub kv_set_color: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: S2RColor)>,
    pub kv_set_ptr: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: *mut c_void)>,

    pub entity_kv_create: Option<unsafe extern "C" fn() -> u64>,
    pub entity_kv_release: Option<unsafe extern "C" fn(handle: u64)>,
    pub entity_kv_has_value: Option<unsafe extern "C" fn(handle: u64, key: *const c_char) -> bool>,
    /// `value` points to the type selected by `kind`: the default on input, the result on output.
    pub entity_kv_get_value:
        Option<unsafe extern "C" fn(handle: u64, key: *const c_char, kind: S2REntityKeyValueType, value: *mut c_void) -> bool>,
    pub entity_kv_set_value:
        Option<unsafe extern "C" fn(handle: u64, key: *const c_char, kind: S2REntityKeyValueType, value: *const c_void) -> bool>,
    pub entity_kv_get_string: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, default_value: *const c_char) -> *const c_char>,
    pub entity_kv_set_string: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: *const c_char)>,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RCustomHudApi {
    pub create: Option<unsafe extern "C" fn(layout: *const c_char, target_name: *const c_char) -> i32>,
    /// A null `player` selects the global layout state.
    pub set_has_class: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            player: *const S2RSchemaObject,
            panel: *const c_char,
            class_name: *const c_char,
            enabled: bool,
        ) -> bool,
    >,
    pub set_dialog_variable_string: Option<
        unsafe extern "C" fn(
            object: *const S2RSchemaObject,
            player: *const S2RSchemaObject,
            panel: *const c_char,
            variable: *const c_char,
            value: *const c_char,
        ) -> bool,
    >,
    pub set_input_capture_enabled:
        Option<unsafe extern "C" fn(object: *const S2RSchemaObject, player: *const S2RSchemaObject, enabled: bool) -> bool>,
    pub is_input_capture_enabled:
        Option<unsafe extern "C" fn(object: *const S2RSchemaObject, player: *const S2RSchemaObject, out_value: *mut u8) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RTraceOptions {
    pub ignore: *const S2RSchemaObject,
    pub interacts_as: u64,
    pub interacts_with: u64,
    pub interacts_exclude: u64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct S2RTraceResult {
    pub start: [f32; 3],
    pub end: [f32; 3],
    pub normal: [f32; 3],
    pub hit_point: [f32; 3],
    pub fraction: f32,
    pub contents: u64,
    pub entity_handle: i32,
    pub hitbox: i32,
    pub hitgroup: i32,
    pub bone: i16,
    pub start_solid: bool,
    pub exact_hit_point: bool,
    pub hit_offset: f32,
    pub triangle_index: i32,
    pub ray_type: u8,
    pub surface: *const c_void,
    pub entity: *const c_void,
    pub hitbox_ptr: *const c_void,
    pub body: *const c_void,
    pub shape: *const c_void,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RTraceApi {
    pub trace_shape: Option<
        unsafe extern "C" fn(start: *const f32, angles: *const f32, options: *const S2RTraceOptions, result: *mut S2RTraceResult) -> bool,
    >,
    pub trace_end_shape: Option<
        unsafe extern "C" fn(start: *const f32, end: *const f32, options: *const S2RTraceOptions, result: *mut S2RTraceResult) -> bool,
    >,
    pub trace_hull_shape: Option<
        unsafe extern "C" fn(
            start: *const f32,
            end: *const f32,
            mins: *const f32,
            maxs: *const f32,
            options: *const S2RTraceOptions,
            result: *mut S2RTraceResult,
        ) -> bool,
    >,
    pub point_contents: Option<unsafe extern "C" fn(position: *const f32, mask: u64, result: *mut u64) -> bool>,
    pub check_area_overlapping_entity: Option<
        unsafe extern "C" fn(area: *const S2RNavArea, entity: *const S2RSchemaObject, extrude_hull_height: bool, result: *mut u8) -> bool,
    >,
    pub get_entity_world_space_aabb: Option<unsafe extern "C" fn(entity: *const S2RSchemaObject, mins: *mut f32, maxs: *mut f32) -> bool>,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct S2RNavArea {
    pub generation: u64,
    pub index: u32,
    pub id: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct S2RNavAreaData {
    pub id: u32,
    pub center: [f32; 3],
    pub normal: [f32; 3],
    pub min: [f32; 3],
    pub max: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RNavMeshApi {
    pub get_all_nav_areas: Option<unsafe extern "C" fn(areas: *mut S2RNavArea, capacity: u32, count: *mut u32) -> bool>,
    pub get_closest_nav_area:
        Option<unsafe extern "C" fn(position: *const f32, maximum_distance: f32, area: *mut S2RNavArea, distance: *mut f32) -> bool>,
    pub get_nav_area_data: Option<unsafe extern "C" fn(area: *const S2RNavArea, data: *mut S2RNavAreaData) -> bool>,
}

/// Lookups return UTF-8 text borrowed until core shutdown, or null for a missing key.
/// A null/empty language selects the server language. No ownership crosses the ABI.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RTranslationApi {
    pub find: Option<unsafe extern "C" fn(catalog: *const c_char, language: *const c_char, key: *const c_char) -> *const c_char>,
    pub find_for_player: Option<unsafe extern "C" fn(catalog: *const c_char, slot: i32, key: *const c_char) -> *const c_char>,
}

/// Coordinates menu ownership across plugin libraries. Text and callbacks stay in each SDK.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RMenuApi {
    pub acquire: Option<unsafe extern "C" fn(slot: i32, controller: i32, close: unsafe extern "C" fn(i32, i32)) -> bool>,
    pub release: Option<unsafe extern "C" fn(slot: i32, controller: i32)>,
}

/// Parsed gamedata owned by the calling plugin. Strings remain borrowed until close/unload.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RGameDataApi {
    pub load: Option<unsafe extern "C" fn(file: *const c_char, error: *mut c_char, maxlen: usize) -> u64>,
    pub close: Option<unsafe extern "C" fn(handle: u64)>,
    pub get_offset: Option<unsafe extern "C" fn(handle: u64, name: *const c_char, value: *mut i32) -> bool>,
    pub get_signature: Option<unsafe extern "C" fn(handle: u64, name: *const c_char) -> *const c_char>,
    pub get_library: Option<unsafe extern "C" fn(handle: u64, name: *const c_char) -> *const c_char>,
    pub get_key_value: Option<unsafe extern "C" fn(handle: u64, name: *const c_char) -> *const c_char>,
    pub resolve_signature: Option<unsafe extern "C" fn(handle: u64, name: *const c_char, error: *mut c_char, maxlen: usize) -> *mut c_void>,
    pub clear_plugin: Option<unsafe extern "C" fn(plugin: usize)>,
}

/// Maximum number of scalar arguments in a prepared native signature.
pub const NATIVE_MAX_ARGUMENTS: usize = 16;

/// Scalar x64 C ABI types. References and C strings use Pointer; aggregates and varargs are unsupported.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2RNativeType {
    Void,
    Bool,
    Int8,
    UInt8,
    Int16,
    UInt16,
    Int32,
    UInt32,
    Int64,
    UInt64,
    Float32,
    Float64,
    Pointer,
}

/// Invocation-local scalar storage, with native bytes in the low-address portion.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RNativeValue {
    pub bits: u64,
}

/// Borrowed only during a native hook callback. Parameter writes are applied in Pre only.
#[repr(C)]
pub struct S2RNativeCall {
    pub arguments: *mut S2RNativeValue,
    pub result: S2RNativeValue,
    pub post: bool,
    pub arguments_changed: bool,
    pub return_changed: bool,
}

pub type S2RNativeHookCallback = unsafe extern "C" fn(data: *mut c_void, call: *mut S2RNativeCall) -> i32;
pub type S2RNativeHookDrop = unsafe extern "C" fn(data: *mut c_void);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RNativeFunctionApi {
    pub create:
        Option<unsafe extern "C" fn(address: *mut c_void, arguments: *const S2RNativeType, count: usize, result: S2RNativeType) -> u64>,
    pub create_virtual: Option<
        unsafe extern "C" fn(
            vtable: *mut *mut c_void,
            index: usize,
            instance: *mut c_void,
            arguments: *const S2RNativeType,
            count: usize,
            result: S2RNativeType,
        ) -> u64,
    >,
    pub close: Option<unsafe extern "C" fn(function: u64)>,
    pub invoke:
        Option<unsafe extern "C" fn(function: u64, arguments: *const S2RNativeValue, result: *mut S2RNativeValue, bypass: bool) -> bool>,
    pub hook: Option<
        unsafe extern "C" fn(
            function: u64,
            post: bool,
            data: *mut c_void,
            callback: S2RNativeHookCallback,
            release: S2RNativeHookDrop,
        ) -> u64,
    >,
    pub unhook: Option<unsafe extern "C" fn(hook: u64) -> bool>,
    pub clear_plugin: Option<unsafe extern "C" fn(owner: usize)>,
    pub find_vtable: Option<unsafe extern "C" fn(module: *const c_char, name: *const c_char) -> *mut c_void>,
}

/// Strings and the variant are borrowed for this callback only. Entity handles include serials.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RTypedHookCall {
    pub entity: i32,
    pub other: i32,
    pub activator: i32,
    pub caller: i32,
    pub input: *const c_char,
    pub value: *const c_void,
    pub post: bool,
    pub result: bool,
    pub result_changed: bool,
}

pub type S2RTypedHookCallback = unsafe extern "C" fn(*mut c_void, *mut S2RTypedHookCall) -> i32;
pub type S2RTypedHookDrop = unsafe extern "C" fn(*mut c_void);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RTypedHookApi {
    pub hook: Option<
        unsafe extern "C" fn(
            point: u32,
            target: u32,
            entity: i32,
            class_name: *const c_char,
            post: bool,
            data: *mut c_void,
            callback: S2RTypedHookCallback,
            release: S2RTypedHookDrop,
        ) -> u64,
    >,
    pub unhook: Option<unsafe extern "C" fn(u64) -> bool>,
    pub clear_plugin: Option<unsafe extern "C" fn(usize)>,
}
