//! Common imports for plugin code, including registration macros and SDK types.

pub use crate::admin::{self, AdminFlags};
pub use crate::requires_permissions;
pub use crate::{ApiError, error, info, plugin, warn};

pub use crate::CCSPlayerController;
pub use crate::players::{self, ListenOverride, NetworkFlow, Player, VoiceFlags};

pub use crate::{listener, listeners, logging, register_listener};

pub use crate::hooks::{self, HookPoint, HookTarget, TypedHook};
pub use crate::math::{QAngle, Vector, Vector2D, Vector4D};
pub use crate::native_functions::{self, NativeFunction, NativeHook};
pub use crate::schema;
pub use crate::schema::wrappers;

pub use crate::events::*;
pub use crate::{events, game_event_handler, register_event};

pub use crate::commands::{CommandArgs, CommandCallingContext, CommandInfo, CommandUsage, TargetError, TargetFlags, Targets};
pub use crate::{
    command_helper, command_listener, commands, console_command, hook_command_listener, on_command, on_command_listener, register_command,
};

pub use crate::console::{self, ChatColor, HudDestination};

pub use crate::timers::{self, TimerFlags, TimerHandle, add_timer};

pub use crate::tasks;

pub use crate::convars::{self, ConVar, ConVarFlags, ConVarHook, ConVarType, QueryCvarStatus};

pub use crate::entities;
pub use crate::entity_outputs::{CEntityIOOutput, CVariant, EntityOutputHook};
pub use crate::{entity_output_hook, register_entity_output};

pub use crate::user_messages::{
    self, CLC_Messages, EBaseUserMessages, ECstrike15UserMessages, NET_Messages, OwnedUserMessage, UserMessage, UserMessageHook,
};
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
