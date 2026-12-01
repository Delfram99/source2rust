use core::ffi::{c_char, c_void};

pub const IFACE_EVENT: &[u8] = b"RSEventApi\0";

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSEventContext {
    pub dont_broadcast: bool,
}

pub type RSEventCallback = unsafe extern "C" fn(event: *mut c_void, context: *mut RSEventContext) -> i32;

/// Event pointers are borrowed except those returned by `create_event`.
/// `fire_event` and `cancel_event` consume created events. Returned strings are borrowed until the next mutation.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSEventApi {
    pub hook_event: Option<unsafe extern "C" fn(name: *const c_char, mode: i32, callback: RSEventCallback) -> bool>,
    pub unhook_event: Option<unsafe extern "C" fn(name: *const c_char, mode: i32, callback: RSEventCallback) -> bool>,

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
