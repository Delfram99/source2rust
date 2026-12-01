//! Host entry points, native extension lifecycle and service tables.

use core::ffi::{c_char, c_void};

mod admin;
mod commands;
mod convars;
mod engine;
mod entities;
mod events;
mod interfaces;
mod keyvalues;
mod listeners;
mod native_hooks;
mod network;
mod players;
mod schema;
mod spatial;
mod ui;

pub use admin::*;
pub use commands::*;
pub use convars::*;
pub use engine::*;
pub use entities::*;
pub use events::*;
pub use interfaces::*;
pub use keyvalues::*;
pub use listeners::*;
pub use native_hooks::*;
pub use network::*;
pub use players::*;
pub use schema::*;
pub use spatial::*;
pub use ui::*;

/// Host entry points passed to plugins and native extensions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSHostApi {
    pub version: i32,
    pub get_interface: unsafe extern "C" fn(name: *const c_char, version: i32) -> *const c_void,
    pub log: unsafe extern "C" fn(level: u32, message: *const c_char),
}

/// Lifecycle of a native extension. The host retains the extension until all plugins unload.
/// Lifecycle callbacks run without an active plugin. Unwinding across the ABI is forbidden.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSExtensionApi {
    pub size: u32,
    pub version: u32,
    /// The host pointer is borrowed for this call. Copy the table to retain it.
    /// Returning false requires rolling back all registrations made during the call.
    pub on_load: Option<unsafe extern "C" fn(host: *const RSHostApi) -> bool>,
    /// Stop callbacks and join extension-owned threads before returning.
    pub on_unload: Option<unsafe extern "C" fn()>,
    /// Returns a table valid until unload, or null for an unknown interface.
    pub get_interface: Option<unsafe extern "C" fn(name: *const c_char) -> *const c_void>,
    /// Reports whether a native call or callback prevents unloading. Must be side-effect free.
    pub is_busy: Option<unsafe extern "C" fn() -> bool>,
    /// Releases the extension's resources for this owner while the plugin is still loaded.
    pub clear_plugin: Option<unsafe extern "C" fn(owner: usize)>,
}

pub type RSGetExtensionApi = unsafe extern "C" fn(version: u32) -> *const RSExtensionApi;

/// Borrowed engine globals, available to any native extension. Check sdk_abi before use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSNativeEngineApi {
    pub sdk_abi: *const c_char,
    pub get_global: unsafe extern "C" fn(name: *const c_char) -> *mut c_void,
}

/// Game-thread context for native extensions. Registration and userdata remain
/// owned by the extension and must be released before the plugin unloads.
/// Use plugin-owned host registrations or the extension clear_plugin callback.
/// invoke requires a live owner obtained from active; callbacks must not unwind.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSNativePluginContextApi {
    pub active: unsafe extern "C" fn() -> usize,
    pub can_register: unsafe extern "C" fn(owner: usize) -> bool,
    pub invoke: unsafe extern "C" fn(owner: usize, callback: unsafe extern "C" fn(data: *mut c_void), data: *mut c_void),
}

pub type RSNativeConVarCallback = unsafe extern "C" fn(
    data: *mut c_void,
    convar: *mut c_void,
    split_screen_slot: i32,
    new_value: *const c_char,
    old_value: *const c_char,
    user_info: *mut c_void,
);

/// Raw ConVar subscriptions owned by the calling plugin, with deferred callback cleanup.
/// A nonzero token transfers data ownership; failure leaves it with the caller.
/// Callback arguments are borrowed for that invocation. release runs once after the last active callback.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSNativeConVarApi {
    pub hook_global: unsafe extern "C" fn(
        cvar: *mut c_void,
        callback: RSNativeConVarCallback,
        data: *mut c_void,
        release: unsafe extern "C" fn(data: *mut c_void),
    ) -> usize,
    pub unhook: unsafe extern "C" fn(cvar: *mut c_void, token: usize) -> bool,
}
