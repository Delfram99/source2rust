#![deny(unsafe_code)]
//! Internal Rust core linked into the native MetaMod plugin.

use source2rust_abi::RSHostApi;
use std::path::Path;

mod admin;
mod console;
mod dispatch;
#[allow(unsafe_code)]
mod exports;
#[allow(unsafe_code)]
mod extensions;
#[allow(unsafe_code)]
mod interfaces;
#[allow(unsafe_code)]
mod library;
#[allow(unsafe_code)]
mod logging;
#[allow(unsafe_code)]
mod menus;
#[allow(unsafe_code)]
mod plugins;
#[allow(unsafe_code)]
mod tasks;
#[allow(unsafe_code)]
mod timers;

pub(crate) fn start(host: &RSHostApi, base_dir: &Path, late: bool) -> bool {
    if !logging::initialize(*host) {
        return false;
    }

    log::info!("Rust core loaded successfully.");

    admin::initialize();
    extensions::initialize(host, base_dir);

    if let Err(error) = plugins::prepare(host, base_dir, late) {
        log::error!("Cannot discover Rust plugins: {error}");
        extensions::shutdown();
        return false;
    }

    true
}

pub(crate) fn stop() -> bool {
    if plugins::active_plugin() != 0 || extensions::busy() {
        return false;
    }

    if !plugins::try_unload() {
        return false;
    }

    extensions::shutdown();
    admin::shutdown();
    interfaces::finish_shutdown();
    tasks::clear_all();
    timers::clear_all();
    dispatch::listener_dispatch::clear_all();
    source2rust_host::clear_host();
    logging::shutdown();
    true
}

#[cfg(test)]
#[allow(unsafe_code)]
#[path = "../tests/admin/mod.rs"]
mod admin_tests;

#[cfg(test)]
#[allow(unsafe_code)]
#[path = "../tests/native_functions/mod.rs"]
mod native_function_tests;

#[cfg(test)]
#[path = "../tests/fixtures/native.rs"]
mod test_library;
