#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![doc = include_str!("../README.md")]
//!
//! ## Register handlers in `on_load`
//!
//! [`plugin!`] registers handlers with attributes before calling `on_load`.
//! To choose handlers based on your plugin's settings, omit their attributes
//! and call the registration macros in `on_load`.
//!
//! | Handler | Automatic | In `on_load` |
//! | --- | --- | --- |
//! | [Game event](events) | `#[game_event_handler]` | `register_event!(PlayerConnectFullEvent, welcome)` |
//! | [Engine listener](listeners) | `#[listener(OnMapStart)]` | `register_listener!(OnMapStart, map_started)` |
//! | [Command](commands) | `#[console_command("rs_map", "Show the map")]` | `register_command!("rs_map", "Show the map", show_map)` |
//! | [Command listener](commands) | `#[command_listener("jointeam")]` | `hook_command_listener!("jointeam", on_join)` |
//! | [Entity output](entity_outputs) | `#[entity_output_hook("*", "OnPressed")]` | `register_entity_output!("*", "OnPressed", on_pressed)` |
//! | [User message](user_messages) | `#[user_message_handler("TextMsg")]` | `register_user_message!("TextMsg", on_text)` |
//!
//! [`register_event!`] always passes the event and [`GameEventInfo`](events::GameEventInfo).
//! [`register_command!`] passes an optional player and the full command text as `&str`.
//! Use `#[console_command]` for [`CommandInfo`](commands::CommandInfo) and its `reply` method.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! plugin! {
//!     name: "Map Info",
//!     version: env!("CARGO_PKG_VERSION"),
//!     author: "Example",
//!     description: "Show the current map with !map.",
//!
//!     fn on_load(_hot_reload: bool) -> bool {
//!         register_listener!(OnMapStart, map_started);
//!         register_event!(PlayerConnectFullEvent, welcome);
//!         register_command!("rs_map", "Show the map", show_map);
//!         true
//!     }
//! }
//!
//! fn map_started(map: &str) {
//!     info!("Map started: {map}");
//! }
//!
//! fn welcome(event: PlayerConnectFullEvent, _info: GameEventInfo<'_>) {
//!     if let Some(player) = event.userid {
//!         console::print_to_chat(&player, "Type {green}!map{default} to see the current map.");
//!     }
//! }
//!
//! fn show_map(player: Option<CCSPlayerController>, _text: &str) {
//!     let map = engine::get_current_map();
//!     if let Some(player) = player {
//!         console::print_to_chat(&player, format!("Current map: {{green}}{map}{{default}}"));
//!     } else {
//!         console::print_to_server(format!("Current map: {map}"));
//!     }
//! }
//! ```
//!
//! These handlers stay active until plugin unload. For early removal, call
//! [`commands::remove_command`] with the command name or keep the handle returned
//! by the other five macros and call `unregister()` on it.
//!
//! You can also call [`convars::ConVar::on_change`] and [`timers::add_timer()`] in `on_load`.
//! For [typed game hooks](hooks), keep the [`TypedHook`](hooks::TypedHook) in plugin state.
//! Dropping it disables the hook.

extern crate self as source2rust_cs2;

use source2rust_host::expect_api;

pub mod admin;
pub mod builders;
pub mod commands;
pub mod console;
pub mod custom_hud;
pub mod engine;
pub mod entities;
pub mod entity_outputs;
pub mod events;
pub mod hooks;
pub mod listeners;
pub mod menu;
pub mod nav_mesh;
pub mod players;
pub mod prelude;
pub mod schema;
pub mod trace;
pub mod user_messages;

pub use source2rust_sdk::{
    self, configs, convars, entity_keyvalues, gamedata, interfaces, keyvalues, logging, math, native_functions, serde, tasks, timers,
    translations,
};

pub use builders::{Damage, Particle, Sound};
pub use players::CCSPlayerController;
pub use source2rust_host::ApiError;
pub use source2rust_macros::{
    command_helper, command_listener, console_command, hook_command_listener, on_command, on_command_listener, register_command,
};
pub use source2rust_macros::{entity_output_hook, register_entity_output};
pub use source2rust_macros::{error, game_event_handler, info, listener, plugin, register_event, register_listener, warn};
pub use source2rust_macros::{plugin_config, plugin_interface, requires_permissions};
pub use source2rust_macros::{register_user_message, user_message_handler};

#[doc(hidden)]
pub use source2rust_abi as __abi;
#[doc(hidden)]
pub use source2rust_host as __host;
#[doc(hidden)]
pub use source2rust_runtime as __runtime;

/// Game facade cleanup called by the plugin lifecycle macro.
#[doc(hidden)]
pub fn __shutdown() {
    menu::shutdown();
}
