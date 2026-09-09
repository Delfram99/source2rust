//! Console commands and PRE/POST command listeners.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[console_command("s2r_echo", "Print arguments")]
//! #[command_helper(min_args = 1, usage = "<message>")]
//! fn echo(_player: Option<CCSPlayerController>, command: &CommandInfo) {
//!     let _ = command.reply(command.args());
//! }
//!
//! #[command_listener("jointeam", pre)]
//! fn jointeam(_player: Option<CCSPlayerController>, _command: &CommandInfo) -> Action {
//!     Action::Continue
//! }
//! ```
//!
//! Registered commands also accept `!echo` and `/echo` in chat; `/` hides the trigger.
//! Command listeners default to PRE. An empty listener name matches all commands.
//! PRE can block execution with
//! `Action::Handled` or `Action::Stop`; Stop also stops subsequent listeners.
//! POST observes the completed dispatch and cannot cancel it.
//! Use `register_command!` and `hook_command_listener!` for registration in `on_load`.
//! `CommandArgs::get(0)` is the first argument after the command name.

use crate::console;
pub use crate::events::{Action, HookMode, IntoAction};
use crate::{ApiError, CCSPlayerController};
use source2rust_host::events::commands as host;
pub use source2rust_host::events::commands::{CommandArgs, CommandCallback, CommandHook, CommandListenerCallback, register_command};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandCallingContext {
    Console,
    Chat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandUsage {
    ClientOnly,
    ServerOnly,
    ClientAndServer,
}

#[derive(Debug)]
pub struct CommandInfo<'a> {
    slot: i32,
    context: CommandCallingContext,
    arguments: CommandArgs<'a>,
}

impl<'a> CommandInfo<'a> {
    #[doc(hidden)]
    pub fn new(slot: i32, context: i32, arguments: CommandArgs<'a>) -> Self {
        Self {
            slot,
            context: if context == source2rust_abi::COMMAND_CONTEXT_CHAT {
                CommandCallingContext::Chat
            } else {
                CommandCallingContext::Console
            },
            arguments,
        }
    }

    pub fn caller_slot(&self) -> i32 {
        self.slot
    }

    pub fn caller(&self) -> Option<CCSPlayerController> {
        CCSPlayerController::from_slot(self.slot)
    }

    pub fn calling_context(&self) -> CommandCallingContext {
        self.context
    }

    pub fn is_chat(&self) -> bool {
        self.context == CommandCallingContext::Chat
    }

    pub fn is_console(&self) -> bool {
        self.context == CommandCallingContext::Console
    }

    pub fn command(&self) -> &str {
        self.arguments.command()
    }

    pub fn args(&self) -> &str {
        self.arguments.args_string()
    }

    pub fn arguments(&self) -> &CommandArgs<'a> {
        &self.arguments
    }

    pub fn into_arguments(self) -> CommandArgs<'a> {
        self.arguments
    }

    pub fn reply(&self, message: &str) -> Result<(), ApiError> {
        if self.slot == -1 {
            console::print_to_server(&format!("{message}\n"))
        } else if self.is_chat() {
            source2rust_host::console::print_to_client(self.slot, console::HudDestination::Chat as i32, message)
        } else {
            source2rust_host::console::print_to_client(self.slot, console::HudDestination::Console as i32, &format!("{message}\n"))
        }
    }

    #[doc(hidden)]
    pub fn validate(&self, usage: CommandUsage, min_args: usize, syntax: &str) -> bool {
        let error = match usage {
            CommandUsage::ClientOnly if self.slot < 0 => Some("This command can only be executed by clients.".to_owned()),
            CommandUsage::ServerOnly if self.slot >= 0 => Some("This command can only be executed from the server console.".to_owned()),
            _ if self.arguments.count() < min_args => Some(if syntax.is_empty() {
                format!("Usage: {} (requires at least {min_args} arguments)", self.command())
            } else {
                format!("Usage: {} {syntax}", self.command())
            }),
            _ => None,
        };
        if let Some(error) = error {
            let _ = self.reply(&error);
            false
        } else {
            true
        }
    }
}

pub fn client_command(player: &CCSPlayerController, command: &str) -> Result<(), ApiError> {
    host::client_command(player.checked_slot()?, command)
}

pub fn fake_client_command(player: &CCSPlayerController, command: &str) -> Result<(), ApiError> {
    host::fake_client_command(player.checked_slot()?, command)
}

pub fn reply_to_command(info: &CommandInfo<'_>, message: &str) -> Result<(), ApiError> {
    info.reply(message)
}

pub fn add_listener(name: &str, callback: CommandListenerCallback) -> Result<CommandHook, ApiError> {
    add_listener_with_mode(name, HookMode::Pre, callback)
}

pub fn add_listener_with_mode(name: &str, mode: HookMode, callback: CommandListenerCallback) -> Result<CommandHook, ApiError> {
    host::add_listener(name, mode as i32, callback)
}

pub fn remove_listener(name: &str, callback: CommandListenerCallback) -> Result<(), ApiError> {
    remove_listener_with_mode(name, HookMode::Pre, callback)
}

pub fn remove_listener_with_mode(name: &str, mode: HookMode, callback: CommandListenerCallback) -> Result<(), ApiError> {
    host::remove_listener(name, mode as i32, callback)
}
