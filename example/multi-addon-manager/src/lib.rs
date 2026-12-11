use source2rust_cs2::prelude::*;
use source2rust_sys::{ConnectError, Sdk};
use std::cell::RefCell;
use std::time::Duration;

mod clients;
mod commands;
mod config;
mod mounts;
mod reply;
mod server_addons;
mod signon;
mod workshop;

type PluginResult<T> = Result<T, Box<dyn std::error::Error>>;

thread_local! {
    static SDK: RefCell<Option<Sdk>> = const { RefCell::new(None) };
}

fn sdk() -> Result<Sdk, ConnectError> {
    SDK.with_borrow_mut(|connection| {
        if let Some(sdk) = connection {
            return Ok(sdk.clone());
        }
        let sdk = Sdk::connect()?;
        *connection = Some(sdk.clone());
        Ok(sdk)
    })
}

fn after(delay: Duration, callback: impl FnOnce() + Send + 'static) -> tasks::JoinHandle<()> {
    tasks::run(async move {
        tasks::sleep(delay).await;
        source2rust_cs2::engine::next_world_update_async(callback).await;
    })
}

plugin! {
    name: "Multi Addon Manager",
    version: env!("CARGO_PKG_VERSION"),
    author: env!("CARGO_PKG_AUTHORS"),
    description: env!("CARGO_PKG_DESCRIPTION"),

    fn on_load(_hot_reload: bool) -> bool {
        config::register();

        if let Err(error) = signon::register() {
            error!("Cannot register Workshop connection hooks: {error}");
            return false;
        }

        server_addons::refresh();
        true
    }

    fn on_unload(_hot_reload: bool) {
        signon::stop();
        workshop::stop_tracking();
        mounts::unmount_all();
        SDK.take();
    }
}

#[listener(OnSteamAPIActivated)]
fn on_steam_activated() {
    workshop::resume_queued();
}

#[listener(OnSteamAPIDeactivated)]
fn on_steam_deactivated() {
    workshop::stop_tracking();
    server_addons::refresh();
}

#[listener(OnMapStart)]
fn on_map_start(_map_name: &str) {
    clients::new_map();
    server_addons::refresh_on_map_start();
}
