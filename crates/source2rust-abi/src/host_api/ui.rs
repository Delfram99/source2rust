use core::ffi::c_char;

use crate::RSSchemaObject;

pub const IFACE_CUSTOM_HUD: &[u8] = b"RSCustomHudApi\0";
pub const IFACE_TRANSLATION: &[u8] = b"RSTranslationApi\0";
pub const IFACE_MENU: &[u8] = b"RSMenuApi\0";

/// Custom HUD display and input capture.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSCustomHudApi {
    pub create: Option<unsafe extern "C" fn(layout: *const c_char, target_name: *const c_char) -> i32>,
    /// A null `player` selects the global layout state.
    pub set_has_class: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            player: *const RSSchemaObject,
            panel: *const c_char,
            class_name: *const c_char,
            enabled: bool,
        ) -> bool,
    >,
    pub set_dialog_variable_string: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            player: *const RSSchemaObject,
            panel: *const c_char,
            variable: *const c_char,
            value: *const c_char,
        ) -> bool,
    >,
    pub set_input_capture_enabled:
        Option<unsafe extern "C" fn(object: *const RSSchemaObject, player: *const RSSchemaObject, enabled: bool) -> bool>,
    pub is_input_capture_enabled:
        Option<unsafe extern "C" fn(object: *const RSSchemaObject, player: *const RSSchemaObject, out_value: *mut u8) -> bool>,
}

/// Lookups return UTF-8 text borrowed until core shutdown, or null for a missing key.
/// A null/empty language selects the server language. No ownership crosses the ABI.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSTranslationApi {
    pub find: Option<unsafe extern "C" fn(catalog: *const c_char, language: *const c_char, key: *const c_char) -> *const c_char>,
    pub find_for_player: Option<unsafe extern "C" fn(catalog: *const c_char, slot: i32, key: *const c_char) -> *const c_char>,
}

/// Coordinates menu ownership across plugin libraries. Text and callbacks stay in each SDK.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSMenuApi {
    pub acquire: Option<unsafe extern "C" fn(slot: i32, controller: i32, close: unsafe extern "C" fn(i32, i32)) -> bool>,
    pub release: Option<unsafe extern "C" fn(slot: i32, controller: i32)>,
}
