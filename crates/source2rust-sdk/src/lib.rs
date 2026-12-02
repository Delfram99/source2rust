#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

extern crate self as source2rust_sdk;

use source2rust_host::expect_api;

pub mod admin;
pub mod commands;
pub mod configs;
pub mod console;
pub mod convars;
pub mod engine;
pub mod entity_keyvalues;
pub mod events;
pub mod gamedata;
pub mod interfaces;
pub mod keyvalues;
pub mod listeners;
pub mod logging;
pub mod math;
pub mod native_functions;
mod paths;
pub mod players;
pub mod schema;
pub mod tasks;
pub mod timers;
pub mod translations;
pub mod user_messages;

pub mod prelude;

pub use players::{Client, Player};
pub use serde;
pub use source2rust_host::ApiError;
pub use source2rust_macros::{
    command_helper, command_listener, console_command, error, game_event_handler, hook_command_listener, info, listener, on_command,
    on_command_listener, plugin, plugin_config, plugin_interface, register_command, register_event, register_listener,
    register_user_message, requires_permissions, user_message_handler, warn,
};

#[doc(hidden)]
pub use source2rust_abi as __abi;
#[doc(hidden)]
pub use source2rust_host as __host;
#[doc(hidden)]
pub use source2rust_runtime as __runtime;

/// Game facade cleanup called by the plugin lifecycle macro.
#[doc(hidden)]
pub fn __shutdown() {}
