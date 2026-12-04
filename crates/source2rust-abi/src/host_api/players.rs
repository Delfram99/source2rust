use core::ffi::c_char;

use crate::RSSchemaObject;

pub const IFACE_PLAYER: &[u8] = b"RSPlayerApi\0";

/// Player handles, gameplay operations and client network statistics.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSPlayerApi {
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
    pub switch_team: Option<unsafe extern "C" fn(object: *const RSSchemaObject, team: i32) -> bool>,
    pub change_team: Option<unsafe extern "C" fn(object: *const RSSchemaObject, team: i32) -> bool>,
    pub respawn: Option<unsafe extern "C" fn(object: *const RSSchemaObject) -> bool>,
    pub commit_suicide: Option<unsafe extern "C" fn(object: *const RSSchemaObject, explode: bool, force: bool) -> bool>,
    pub teleport:
        Option<unsafe extern "C" fn(object: *const RSSchemaObject, position: *const f32, angles: *const f32, velocity: *const f32) -> bool>,
    pub set_pawn: Option<unsafe extern "C" fn(object: *const RSSchemaObject, pawn: *const RSSchemaObject) -> bool>,
    pub find_picker_entity: Option<unsafe extern "C" fn(object: *const RSSchemaObject) -> i32>,
    pub snap_view_angles: Option<unsafe extern "C" fn(pawn: *const RSSchemaObject, angles: *const f32) -> bool>,

    pub equip_weapon: Option<unsafe extern "C" fn(object: *const RSSchemaObject, weapon: *const RSSchemaObject) -> bool>,
    pub drop_weapon: Option<unsafe extern "C" fn(object: *const RSSchemaObject, weapon: *const RSSchemaObject) -> bool>,
    pub remove_weapon_item: Option<unsafe extern "C" fn(object: *const RSSchemaObject, weapon: *const RSSchemaObject) -> bool>,
    pub can_use_weapon: Option<unsafe extern "C" fn(object: *const RSSchemaObject, weapon: *const RSSchemaObject) -> bool>,
    pub select_weapon: Option<unsafe extern "C" fn(object: *const RSSchemaObject, weapon: *const RSSchemaObject) -> bool>,
    pub switch_weapon: Option<unsafe extern "C" fn(object: *const RSSchemaObject, weapon: *const RSSchemaObject) -> bool>,
    pub give_named_item: Option<unsafe extern "C" fn(object: *const RSSchemaObject, name: *const c_char) -> i32>,
    pub remove_all_items: Option<unsafe extern "C" fn(object: *const RSSchemaObject, remove_suit: bool) -> bool>,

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

    pub get_voice_flags: Option<unsafe extern "C" fn(object: *const RSSchemaObject, flags: *mut u8) -> bool>,
    pub set_voice_flags: Option<unsafe extern "C" fn(object: *const RSSchemaObject, flags: u8) -> bool>,
    pub get_listen_override:
        Option<unsafe extern "C" fn(receiver: *const RSSchemaObject, sender: *const RSSchemaObject, value: *mut u8) -> bool>,
    pub set_listen_override:
        Option<unsafe extern "C" fn(receiver: *const RSSchemaObject, sender: *const RSSchemaObject, value: u8) -> bool>,
    pub disconnect_connection: Option<unsafe extern "C" fn(connection: u32, reason: u32, detail: *const c_char) -> bool>,
}
