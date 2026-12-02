//! Common imports for plugin code, including registration macros and SDK types.

pub use crate::admin::{self, AdminFlags};
pub use crate::commands::{self, CommandArgs, CommandCallingContext, CommandInfo, CommandUsage};
pub use crate::configs::Config;
pub use crate::console::{self, HudDestination};
pub use crate::convars::{self, ConVar, ConVarFlags, ConVarHook, ConVarType, QueryCvarStatus};
pub use crate::entity_keyvalues::EntityKeyValues;
pub use crate::events::{self, *};
pub use crate::gamedata::GameData;
pub use crate::keyvalues::{KeyValues, KeyValuesRef};
pub use crate::math::{QAngle, Vector, Vector2D, Vector4D};
pub use crate::native_functions::{self, NativeFunction, NativeHook};
pub use crate::players::{self, NetworkFlow};
pub use crate::timers::{self, TimerFlags, TimerHandle, add_timer};
pub use crate::translations::{self, Localizer};
pub use crate::user_messages::{self, OwnedUserMessage, UserMessage, UserMessageHook};
pub use crate::{ApiError, Client, Player, engine, interfaces, listeners, logging, schema, tasks};

pub use crate::{
    command_helper, command_listener, console_command, error, game_event_handler, hook_command_listener, info, listener, on_command,
    on_command_listener, plugin, plugin_config, plugin_interface, register_command, register_event, register_listener,
    register_user_message, requires_permissions, user_message_handler, warn,
};
