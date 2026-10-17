//! Console commands and PRE/POST command listeners.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[console_command("s2r_echo", "Print arguments")]
//! #[command_helper(min_args = 1, usage = "<message>")]
//! fn echo(_player: Option<CCSPlayerController>, command: &CommandInfo) {
//!     command.reply(command.args());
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

pub mod targeting;

use crate::console;
pub use crate::events::{Action, HookMode, IntoAction};
use crate::{CCSPlayerController, expect_api};
use source2rust_host::events::commands as host;
pub use source2rust_host::events::commands::{CommandArgs, CommandCallback, CommandHook, CommandListenerCallback};
pub use targeting::{TargetError, TargetFlags, Targets};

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

    /// Resolves an argument (zero is the first one) and replies with a localized
    /// error on failure. Immunity is checked unless NO_IMMUNITY is explicitly set.
    pub fn targets(&self, index: usize, flags: TargetFlags) -> Option<Targets> {
        let Some(pattern) = self.arguments.get(index) else {
            self.validate(CommandUsage::ClientAndServer, index.saturating_add(1), "");
            return None;
        };
        let caller = self.caller();
        let result = if self.slot != -1 && caller.is_none() {
            Err(TargetError::NotInGame)
        } else {
            targeting::process_target_string(pattern, caller.as_ref(), flags)
        };
        match result {
            Ok(targets) => Some(targets),
            Err(error) => {
                error.reply(self);
                None
            }
        }
    }

    /// Resolves one player and rejects group selectors, like SourceMod FindTarget.
    pub fn target(&self, index: usize, flags: TargetFlags) -> Option<CCSPlayerController> {
        self.targets(index, flags | TargetFlags::NO_MULTI)?.pop()
    }

    #[track_caller]
    pub fn reply<'m>(&self, message: impl Into<console::Message<'m>>) {
        let result = message.into().with_text(self.slot, |text| {
            if self.slot == -1 {
                source2rust_host::console::print_to_server(&format!("{text}\n"))
            } else if self.is_chat() {
                source2rust_host::console::print_to_client(self.slot, console::HudDestination::Chat as i32, &console::prepare_chat(text))
            } else {
                source2rust_host::console::print_to_client(self.slot, console::HudDestination::Console as i32, &format!("{text}\n"))
            }
        });
        expect_api(result, "command.reply");
    }

    #[doc(hidden)]
    pub fn validate(&self, usage: CommandUsage, min_args: usize, syntax: &str) -> bool {
        let error = match usage {
            CommandUsage::ClientOnly if self.slot < 0 => {
                self.reply("This command can only be executed by clients.");
                return false;
            }
            CommandUsage::ServerOnly if self.slot >= 0 => return false,
            _ if self.arguments.count() < min_args => Some(if syntax.is_empty() {
                crate::translations::CORE.for_command(self, "command.usage_min_args", &[&self.command(), &min_args])
            } else {
                crate::translations::CORE.for_command(self, "command.usage", &[&self.command(), &syntax])
            }),
            _ => None,
        };
        if let Some(error) = error {
            self.reply(&error);
            false
        } else {
            true
        }
    }
}

#[track_caller]
pub fn client_command(player: &CCSPlayerController, command: &str) {
    expect_api(
        player.checked_slot().and_then(|slot| host::client_command(slot, command)),
        "client_command",
    )
}

#[track_caller]
pub fn fake_client_command(player: &CCSPlayerController, command: &str) {
    expect_api(
        player.checked_slot().and_then(|slot| host::fake_client_command(slot, command)),
        "fake_client_command",
    )
}

#[track_caller]
pub fn reply_to_command<'a>(info: &CommandInfo<'_>, message: impl Into<console::Message<'a>>) {
    info.reply(message);
}

#[track_caller]
pub fn register_command(name: &str, description: &str, callback: CommandCallback) {
    expect_api(host::register_command(name, description, callback), "register_command")
}

#[track_caller]
pub fn add_listener(name: &str, callback: CommandListenerCallback) -> CommandHook {
    add_listener_with_mode(name, HookMode::Pre, callback)
}

#[track_caller]
pub fn add_listener_with_mode(name: &str, mode: HookMode, callback: CommandListenerCallback) -> CommandHook {
    expect_api(host::add_listener(name, mode as i32, callback), "add_listener_with_mode")
}

#[track_caller]
pub fn remove_listener(name: &str, callback: CommandListenerCallback) {
    remove_listener_with_mode(name, HookMode::Pre, callback);
}

#[track_caller]
pub fn remove_listener_with_mode(name: &str, mode: HookMode, callback: CommandListenerCallback) {
    expect_api(host::remove_listener(name, mode as i32, callback), "remove_listener_with_mode")
}

/// Registers a command with SourceMod flag requirements and an optional command group.
/// Access is checked by the host before calling the callback, including chat aliases.
#[track_caller]
pub fn register_admin_command(name: &str, description: &str, callback: CommandCallback, flags: crate::admin::AdminFlags, group: &str) {
    expect_api(
        host::register_admin_command(name, description, callback, flags.bits(), group),
        "register_admin_command",
    )
}
