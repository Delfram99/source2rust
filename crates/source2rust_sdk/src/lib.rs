#![forbid(unsafe_code)]

//! SDK operations return values directly. API failures end the current plugin callback;
//! the callback boundary catches and logs the error. Earlier operations are not rolled back.

use source2rust_host::expect_api;

pub mod admin;
pub mod players;

pub mod listeners;

pub mod schema;

pub mod math;

pub mod events;

pub mod commands;

pub mod console;

pub mod timers;

pub mod tasks;

pub mod convars;

pub mod entities;

pub mod entity_outputs;

pub mod user_messages;

pub mod engine;

pub mod keyvalues;

pub mod entity_keyvalues;

pub mod custom_hud;

pub mod nav_mesh;
pub mod trace;

pub mod translations;

pub mod menu;

pub mod configs;
pub mod gamedata;
pub mod interfaces;
mod paths;
pub use serde;

pub mod builders;

pub use builders::{Damage, Particle, Sound};
pub use players::CCSPlayerController;
pub use source2rust_host::ApiError;
pub use source2rust_macros::plugin_config;
pub use source2rust_macros::plugin_interface;
pub use source2rust_macros::requires_permissions;
pub use source2rust_macros::{entity_output_hook, register_entity_output};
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
    pub use crate::requires_permissions;
    pub use crate::{ApiError, error, info, plugin, warn};

    pub use crate::CCSPlayerController;
    pub use crate::players::{self, ListenOverride, NetworkFlow, VoiceFlags};

    pub use crate::{listener, listeners, register_listener};

    pub use crate::math::{QAngle, Vector, Vector2D, Vector4D};
    pub use crate::schema;
    pub use crate::schema::wrappers;

    pub use crate::events::*;
    pub use crate::{events, game_event_handler, register_event};

    pub use crate::commands::{CommandArgs, CommandCallingContext, CommandInfo, CommandUsage, TargetError, TargetFlags, Targets};
    pub use crate::{
        command_helper, command_listener, commands, console_command, hook_command, hook_command_listener, on_command, on_command_listener,
        register_command,
    };

    pub use crate::console::{self, ChatColor, HudDestination};

    pub use crate::timers::{self, TimerFlags, TimerHandle, add_timer};

    pub use crate::tasks;

    pub use crate::convars::{self, ConVar, ConVarFlags, ConVarHook, QueryCvarStatus};

    pub use crate::entities;
    pub use crate::entity_outputs::{CEntityIOOutput, CVariant, EntityOutputHook};
    pub use crate::{entity_output_hook, register_entity_output};

    pub use crate::user_messages::{self, EBaseUserMessages, ECstrike15UserMessages, OwnedUserMessage, UserMessage, UserMessageHook};
    pub use crate::{register_user_message, user_message_handler};

    pub use crate::engine;

    pub use crate::configs::Config;
    pub use crate::gamedata::GameData;
    pub use crate::menu::{self, Menu, MenuBuilder, MenuItem};
    pub use crate::plugin_config;
    pub use crate::translations::{self, Localizer};
    pub use crate::{interfaces, plugin_interface};

    pub use crate::entity_keyvalues::EntityKeyValues;
    pub use crate::keyvalues::{KeyValues, KeyValuesRef};

    pub use crate::custom_hud::{self, CCSCustomHudLayout};

    pub use crate::nav_mesh::CCSNavArea;
    pub use crate::trace::{self, TraceOptions, TraceResult};

    pub use crate::builders::{self, Damage, Particle, Sound};
}

pub use source2rust_macros::{
    command_helper, command_listener, console_command, hook_command, hook_command_listener, on_command, on_command_listener,
    register_command,
};
