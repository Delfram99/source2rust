use core::ffi::c_char;

use crate::RSHostApi;

/// NUL-terminated strings borrowed from the plugin. Only `name` is required.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSPluginInfo {
    pub name: *const c_char,
    pub version: *const c_char,
    pub author: *const c_char,
    pub description: *const c_char,
}

/// Lifecycle table returned by the plugin entry point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSPluginApi {
    /// The SDK revision used to build the plugin. These first two fields are stable.
    pub version: u32,
    pub struct_size: u32,
    pub info: RSPluginInfo,
    /// The host pointer is borrowed for this call. Copy the table to retain its callbacks.
    /// Returns false on failure; the host then calls `on_unload` for cleanup.
    /// `hot_reload` is true for individual plugin operations and late host loading.
    pub on_load: Option<unsafe extern "C" fn(host: *const RSHostApi, hot_reload: bool) -> bool>,
    pub on_unload: Option<unsafe extern "C" fn(hot_reload: bool)>,
    /// Called after all owned resources and callback captures have been released,
    /// including failed loads, while the library is still open. Invalidates host tables.
    pub on_finalize: Option<unsafe extern "C" fn()>,
}

/// Required export, `rs_plugin_entry`. The table belongs to the loaded library.
pub type RSPluginEntry = unsafe extern "C" fn() -> *const RSPluginApi;

/// Optional export, `rs_get_plugin_dependency`. Returns a required plugin name
/// for each index, then null. Names remain valid while the library is loaded.
pub type RSGetPluginDependency = unsafe extern "C" fn(index: usize) -> *const c_char;
