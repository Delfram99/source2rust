use source2rust_abi::{ABI_MAGIC, API_VERSION, S2RHostApi};
use source2rust_runtime::panic_guard;
use std::ffi::{CStr, c_char};
use std::path::Path;

pub(crate) mod admin;
pub(crate) mod engine;
pub(crate) mod interfaces;
pub(crate) mod listeners;
pub(crate) mod menus;
pub(crate) mod native_functions;
pub(crate) mod timers;

#[unsafe(no_mangle)]
pub extern "C" fn s2r_abi_fingerprint() -> u64 {
    panic_guard::catch_or_default("abi_fingerprint", || ((ABI_MAGIC as u64) << u32::BITS) | u64::from(API_VERSION))
}

#[unsafe(no_mangle)]
/// Starts the Rust core with callbacks supplied by the native host.
///
/// # Safety
///
/// `host` and its callbacks must remain valid until `s2r_core_stop`.
/// `base_dir` must be a null-terminated UTF-8 game directory.
pub unsafe extern "C" fn s2r_core_start(host: *const S2RHostApi, base_dir: *const c_char, late: bool) -> bool {
    panic_guard::catch_or_default("core_start", || {
        let Some(host) = (unsafe { host.as_ref() }) else {
            return false;
        };
        if host.version != API_VERSION as i32 || base_dir.is_null() {
            return false;
        }
        let Ok(base_dir) = (unsafe { CStr::from_ptr(base_dir) }).to_str() else {
            return false;
        };
        if !Path::new(base_dir).is_absolute() {
            return false;
        }

        if !unsafe { source2rust_host::init_host(host) } {
            return false;
        }

        if !crate::start(host, Path::new(base_dir), late) {
            source2rust_host::clear_host();
            return false;
        }

        true
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_core_stop() -> bool {
    panic_guard::catch_or_default("core_stop", crate::stop)
}

#[unsafe(no_mangle)]
/// # Safety
/// `name` must be a valid null-terminated UTF-8 interface name. Call on the game thread.
pub unsafe extern "C" fn s2r_extension_find(name: *const c_char) -> *const core::ffi::c_void {
    panic_guard::catch_or_default("extension.find", || {
        if name.is_null() {
            return core::ptr::null();
        }
        let Ok(name) = (unsafe { CStr::from_ptr(name) }).to_str() else {
            return core::ptr::null();
        };
        crate::extensions::find(name)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_extensions_busy() -> bool {
    panic_guard::catch_or_default("extensions.busy", || Some(crate::extensions::busy())).unwrap_or(true)
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_plugin_set_active(plugin_id: usize) -> usize {
    crate::plugins::set_active(plugin_id)
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_plugin_get_active() -> usize {
    crate::plugins::active_plugin()
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_plugin_can_register(plugin_id: usize) -> bool {
    crate::plugins::can_register(plugin_id)
}

#[unsafe(no_mangle)]
/// Queues a server console plugin command.
///
/// # Safety
/// Both arguments must be valid null-terminated UTF-8 strings. Call on the game thread.
pub unsafe extern "C" fn s2r_plugin_command(action: *const c_char, selector: *const c_char) {
    panic_guard::catch_or_default("plugin_command", || {
        if action.is_null() || selector.is_null() {
            return;
        }
        let (Ok(action), Ok(selector)) = (
            unsafe { CStr::from_ptr(action) }.to_str(),
            unsafe { CStr::from_ptr(selector) }.to_str(),
        ) else {
            return;
        };
        crate::plugins::command(action, selector);
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_plugin_process_commands(safe: bool, hot_reload: bool) {
    panic_guard::catch_or_default("plugin_process_commands", || crate::plugins::process_commands(safe, hot_reload));
}
