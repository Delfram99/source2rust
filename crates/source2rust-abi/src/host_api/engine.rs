use core::ffi::{c_char, c_void};

use crate::RSSchemaObject;

pub const IFACE_ENGINE: &[u8] = b"RSEngineApi\0";
pub const IFACE_TIMER: &[u8] = b"RSTimerApi\0";
pub const IFACE_GAMEDATA: &[u8] = b"RSGameDataApi\0";

pub type RSEngineTaskFn = unsafe extern "C" fn(user_data: *mut c_void);

pub type RSCreateInterfaceFn = unsafe extern "C" fn(name: *const c_char, status: *mut i32) -> *mut c_void;

/// Engine state, native interface lookup and game-thread scheduling.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSEngineApi {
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

    pub emit_sound:
        Option<unsafe extern "C" fn(object: *const RSSchemaObject, sound_name: *const c_char, pitch: i32, volume: f32, delay: f32) -> bool>,
    pub stop_sound: Option<unsafe extern "C" fn(object: *const RSSchemaObject, sound_name: *const c_char) -> bool>,
    pub dispatch_particle: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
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
    pub match_interface: Option<unsafe extern "C" fn(factory: RSCreateInterfaceFn, name: *const c_char, minimum: i32) -> *mut c_void>,

    pub get_tick_interval: Option<unsafe extern "C" fn() -> f64>,
    pub get_ticked_time: Option<unsafe extern "C" fn() -> f64>,
    pub is_dedicated_server: Option<unsafe extern "C" fn() -> bool>,
    pub get_server_language: Option<unsafe extern "C" fn() -> *const c_char>,
    pub get_follow_cs2_guidelines: Option<unsafe extern "C" fn() -> bool>,

    pub next_frame: Option<unsafe extern "C" fn(callback: RSEngineTaskFn, user_data: *mut c_void, drop_callback: RSEngineTaskFn) -> bool>,
    pub next_world_update:
        Option<unsafe extern "C" fn(callback: RSEngineTaskFn, user_data: *mut c_void, drop_callback: RSEngineTaskFn) -> bool>,
    pub clear_plugin_resources: Option<unsafe extern "C" fn(plugin_id: usize)>,
    /// Game-thread registration. Executes on the first scheduler pass at or after tick;
    /// map end or plugin unload releases pending callbacks without invoking them.
    pub run_on_tick:
        Option<unsafe extern "C" fn(tick: i32, callback: RSEngineTaskFn, user_data: *mut c_void, drop_callback: RSEngineTaskFn) -> bool>,
    pub current_map_workshop_id: Option<unsafe extern "C" fn() -> u64>,
    pub reload_current_map: Option<unsafe extern "C" fn() -> bool>,
}

pub type RSTimerCallback = unsafe extern "C" fn(timer_id: usize, user_data: *mut c_void) -> bool;

pub type RSTimerDrop = unsafe extern "C" fn(user_data: *mut c_void);

/// Game timers owned by the registering plugin.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSTimerApi {
    pub create_timer: Option<
        unsafe extern "C" fn(
            delay: f64,
            callback: RSTimerCallback,
            user_data: *mut c_void,
            flags: u32,
            drop_callback: RSTimerDrop,
        ) -> usize,
    >,
    pub kill_timer: Option<unsafe extern "C" fn(timer_id: usize) -> bool>,
    pub reschedule_timer: Option<unsafe extern "C" fn(timer_id: usize, delay: f64) -> bool>,
    pub clear_plugin: Option<unsafe extern "C" fn(plugin_id: usize)>,
}

/// Parsed gamedata owned by the calling plugin. Strings remain borrowed until close/unload.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSGameDataApi {
    pub load: Option<unsafe extern "C" fn(file: *const c_char, error: *mut c_char, maxlen: usize) -> u64>,
    pub close: Option<unsafe extern "C" fn(handle: u64)>,
    pub get_offset: Option<unsafe extern "C" fn(handle: u64, name: *const c_char, value: *mut i32) -> bool>,
    pub get_signature: Option<unsafe extern "C" fn(handle: u64, name: *const c_char) -> *const c_char>,
    pub get_library: Option<unsafe extern "C" fn(handle: u64, name: *const c_char) -> *const c_char>,
    pub get_key_value: Option<unsafe extern "C" fn(handle: u64, name: *const c_char) -> *const c_char>,
    pub resolve_signature: Option<unsafe extern "C" fn(handle: u64, name: *const c_char, error: *mut c_char, maxlen: usize) -> *mut c_void>,
    pub clear_plugin: Option<unsafe extern "C" fn(plugin: usize)>,
}
