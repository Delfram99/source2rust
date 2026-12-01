use core::ffi::{c_char, c_void};

pub const IFACE_KEYVALUES: &[u8] = b"RSKeyValuesApi\0";

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RSColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// Scalars use their native widths, bool uses u8, and math values use packed component arrays.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RSEntityKeyValueType {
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
pub struct RSKeyValuesApi {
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
    pub kv_get_color: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, default_value: RSColor) -> RSColor>,
    pub kv_get_ptr: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, default_value: *mut c_void) -> *mut c_void>,

    pub kv_set_int: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: i32)>,
    pub kv_set_float: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: f32)>,
    pub kv_set_string: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: *const c_char)>,
    pub kv_set_bool: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: bool)>,
    pub kv_set_color: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: RSColor)>,
    pub kv_set_ptr: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: *mut c_void)>,

    pub entity_kv_create: Option<unsafe extern "C" fn() -> u64>,
    pub entity_kv_release: Option<unsafe extern "C" fn(handle: u64)>,
    pub entity_kv_has_value: Option<unsafe extern "C" fn(handle: u64, key: *const c_char) -> bool>,
    /// `value` points to the type selected by `kind`: the default on input, the result on output.
    pub entity_kv_get_value:
        Option<unsafe extern "C" fn(handle: u64, key: *const c_char, kind: RSEntityKeyValueType, value: *mut c_void) -> bool>,
    pub entity_kv_set_value:
        Option<unsafe extern "C" fn(handle: u64, key: *const c_char, kind: RSEntityKeyValueType, value: *const c_void) -> bool>,
    pub entity_kv_get_string: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, default_value: *const c_char) -> *const c_char>,
    pub entity_kv_set_string: Option<unsafe extern "C" fn(handle: u64, key: *const c_char, value: *const c_char)>,
}
