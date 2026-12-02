#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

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
