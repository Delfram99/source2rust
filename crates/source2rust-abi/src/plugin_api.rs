use core::ffi::c_char;

use crate::S2RHostApi;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RPluginInfo {
    pub name: *const c_char,
    pub version: *const c_char,
    pub author: *const c_char,
    pub description: *const c_char,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RPluginApi {
    pub version: u32,
    pub struct_size: u32,
    pub info: S2RPluginInfo,
    /// Returns false on failure; the host then calls `on_unload` for cleanup.
    /// `hot_reload` is true for individual plugin operations and late host loading.
    pub on_load: Option<unsafe extern "C" fn(host: *const S2RHostApi, hot_reload: bool) -> bool>,
    pub on_unload: Option<unsafe extern "C" fn(hot_reload: bool)>,
    /// Called after all owned resources and callback captures have been released,
    /// including failed loads, while the library is still open. Invalidates host tables.
    pub on_finalize: Option<unsafe extern "C" fn()>,
}

pub type S2RGetPluginApi = unsafe extern "C" fn(version: u32) -> *const S2RPluginApi;

/// Optional export, `s2r_get_plugin_dependency`. Returns a required plugin name
/// for each index, then null. Names remain valid while the library is loaded.
pub type S2RGetPluginDependency = unsafe extern "C" fn(index: usize) -> *const c_char;
