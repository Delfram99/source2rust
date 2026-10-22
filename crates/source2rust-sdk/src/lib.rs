#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

//! Shared Source 2 SDK: lifecycle, client identity, schema access and plugin services.
//! Game-specific entities, events and presentation live in the corresponding game crate.
//!
//! SDK operations return values directly. API failures end the current plugin callback;
//! the callback boundary catches and logs the error. Earlier operations are not rolled back.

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
pub mod math;
mod paths;
pub mod players;
pub mod schema;
pub mod tasks;
pub mod timers;
pub mod translations;
pub mod user_messages;
pub use serde;

pub use players::{Client, Player};
pub use source2rust_host::ApiError;
pub use source2rust_macros::plugin_config;
pub use source2rust_macros::plugin_interface;
pub use source2rust_macros::requires_permissions;
pub use source2rust_macros::{error, game_event_handler, info, listener, plugin, register_event, register_listener, warn};
pub use source2rust_macros::{register_user_message, user_message_handler};

#[doc(hidden)]
pub use source2rust_abi as __abi;
#[doc(hidden)]
pub use source2rust_host as __host;
#[doc(hidden)]
pub use source2rust_runtime as __runtime;

pub mod prelude {
    pub use crate::admin::{self, AdminFlags};
    pub use crate::commands::{CommandArgs, CommandCallingContext, CommandInfo, CommandUsage};
    pub use crate::configs::Config;
    pub use crate::console::{self, HudDestination};
    pub use crate::convars::{self, ConVar, ConVarFlags, ConVarHook, QueryCvarStatus};
    pub use crate::engine;
    pub use crate::entity_keyvalues::EntityKeyValues;
    pub use crate::events::*;
    pub use crate::gamedata::GameData;
    pub use crate::keyvalues::{KeyValues, KeyValuesRef};
    pub use crate::math::{QAngle, Vector, Vector2D, Vector4D};
    pub use crate::players::{self, NetworkFlow};
    pub use crate::plugin_config;
    pub use crate::requires_permissions;
    pub use crate::schema;
    pub use crate::tasks;
    pub use crate::timers::{self, TimerFlags, TimerHandle, add_timer};
    pub use crate::translations::{self, Localizer};
    pub use crate::user_messages::{self, OwnedUserMessage, UserMessage, UserMessageHook};
    pub use crate::{ApiError, Client, Player, error, info, plugin, warn};
    pub use crate::{
        command_helper, command_listener, commands, console_command, hook_command, hook_command_listener, on_command, on_command_listener,
        register_command,
    };
    pub use crate::{events, game_event_handler, register_event};
    pub use crate::{interfaces, plugin_interface};
    pub use crate::{listener, listeners, register_listener};
    pub use crate::{register_user_message, user_message_handler};
}

pub use source2rust_macros::{
    command_helper, command_listener, console_command, hook_command, hook_command_listener, on_command, on_command_listener,
    register_command,
};

/// Game facade cleanup called by the plugin lifecycle macro.
#[doc(hidden)]
pub fn __shutdown() {}
