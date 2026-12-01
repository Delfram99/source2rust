use core::ffi::{c_char, c_void};

pub const IFACE_CONVAR: &[u8] = b"RSConVarApi\0";

pub type RSConVarChangeCallback =
    unsafe extern "C" fn(handle: u64, old_value: *const c_char, new_value: *const c_char, user_data: *mut c_void);

pub type RSConVarQueryCallback =
    unsafe extern "C" fn(slot: i32, status: i32, name: *const c_char, value: *const c_char, user_data: *mut c_void);

pub type RSConVarDrop = unsafe extern "C" fn(user_data: *mut c_void);

/// Console variable creation, queries, replication and change notifications.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSConVarApi {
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
            callback: RSConVarQueryCallback,
            user_data: *mut c_void,
            drop_callback: RSConVarDrop,
        ) -> bool,
    >,

    pub hook_convar_change: Option<
        unsafe extern "C" fn(handle: u64, callback: RSConVarChangeCallback, user_data: *mut c_void, drop_callback: RSConVarDrop) -> usize,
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
