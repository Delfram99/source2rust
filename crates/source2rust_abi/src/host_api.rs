use core::ffi::{c_char, c_void};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RHostApi {
    pub version: i32,
    pub get_interface: unsafe extern "C" fn(name: *const c_char, version: i32) -> *const c_void,
    pub log: unsafe extern "C" fn(level: u32, message: *const c_char),
}

pub const IFACE_SCHEMA: &[u8] = b"S2RSchemaApi\0";

/// Callbacks return true on success. Failed getters leave the output unchanged.
/// Boolean field values use bytes: getters write 0/1, setters treat nonzero as true.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RSchemaApi {
    pub schema_get_int:
        Option<unsafe extern "C" fn(entity_handle: i32, class_name: *const c_char, field_name: *const c_char, out_value: *mut i32) -> bool>,
    pub schema_get_float:
        Option<unsafe extern "C" fn(entity_handle: i32, class_name: *const c_char, field_name: *const c_char, out_value: *mut f32) -> bool>,
    pub schema_get_bool:
        Option<unsafe extern "C" fn(entity_handle: i32, class_name: *const c_char, field_name: *const c_char, out_value: *mut u8) -> bool>,
    pub schema_set_int: Option<
        unsafe extern "C" fn(
            entity_handle: i32,
            class_name: *const c_char,
            field_name: *const c_char,
            value: i32,
            change_state: bool,
        ) -> bool,
    >,
    pub schema_set_float: Option<
        unsafe extern "C" fn(
            entity_handle: i32,
            class_name: *const c_char,
            field_name: *const c_char,
            value: f32,
            change_state: bool,
        ) -> bool,
    >,
    pub schema_set_bool: Option<
        unsafe extern "C" fn(
            entity_handle: i32,
            class_name: *const c_char,
            field_name: *const c_char,
            value: u8,
            change_state: bool,
        ) -> bool,
    >,
}
