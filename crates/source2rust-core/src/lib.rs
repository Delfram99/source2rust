#![deny(unsafe_code)]
//! Internal Rust core linked into the native MetaMod plugin.

use source2rust_abi::S2RHostApi;
use std::path::Path;

pub(crate) fn start(host: &S2RHostApi, base_dir: &Path) -> bool {
    if !logging::initialize(*host) {
        return false;
    }

    log::info!("Rust core loaded successfully.");

    admin::initialize();

    if let Err(error) = plugins::load(host, base_dir) {
        log::error!("Cannot load Rust plugins: {error}");
        return false;
    }

    exports::admin::rebuild_all();
    true
}

pub(crate) fn stop() -> bool {
    if plugins::active_plugin() != 0 {
        return false;
    }

    plugins::unload();
    admin::shutdown();
    interfaces::finish_shutdown();
    tasks::clear_all();
    timers::clear_all();
    dispatch::listener_dispatch::clear_all();
    source2rust_host::clear_host();
    logging::shutdown();
    true
}

mod admin;
#[cfg(test)]
#[allow(unsafe_code)]
#[path = "../tests/admin/mod.rs"]
mod admin_tests;
mod dispatch;
#[allow(unsafe_code)]
mod exports;
#[allow(unsafe_code)]
mod interfaces;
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
