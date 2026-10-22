//! Shared command registration, arguments and calling context.

use crate::console;
pub use crate::events::{Action, HookMode, IntoAction};
use crate::{
    expect_api,
    players::{Client, Player},
};
use core::marker::PhantomData;
use source2rust_host::events::commands as host;
pub use source2rust_host::events::commands::{CommandArgs, CommandCallback, CommandHook, CommandListenerCallback};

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
pub struct TypedCommandInfo<'a, P: Player> {
    player: PhantomData<fn() -> P>,
    slot: i32,
    context: CommandCallingContext,
    arguments: CommandArgs<'a>,
}

impl<'a, P: Player> TypedCommandInfo<'a, P> {
    #[doc(hidden)]
    pub fn new(slot: i32, context: i32, arguments: CommandArgs<'a>) -> Self {
        Self {
            player: PhantomData,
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

    pub fn caller(&self) -> Option<P> {
        P::from_slot(self.slot)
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

    #[track_caller]
    pub fn reply<'m>(&self, message: impl Into<console::Message<'m>>) {
        let result = message.into().with_text(self.slot, |text| {
            if self.slot == -1 {
                source2rust_host::console::print_to_server(&format!("{text}\n"))
            } else if self.is_chat() {
                source2rust_host::console::print_to_client(self.slot, console::HudDestination::Chat as i32, text)
            } else {
                source2rust_host::console::print_to_client(self.slot, console::HudDestination::Console as i32, &format!("{text}\n"))
            }
        });
        expect_api(result, "command.reply");
    }

    #[doc(hidden)]
    pub fn validate(&self, usage: CommandUsage, min_args: usize, syntax: &str) -> bool {
        self.validate_with_reply(usage, min_args, syntax, |text| self.reply(text))
    }

    #[doc(hidden)]
    pub fn validate_with_reply(&self, usage: CommandUsage, min_args: usize, syntax: &str, reply: impl FnOnce(&str)) -> bool {
        let error = match usage {
            CommandUsage::ClientOnly if self.slot < 0 => {
                reply("This command can only be executed by clients.");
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
            reply(&error);
            false
        } else {
            true
        }
    }
}

#[track_caller]
pub fn client_command(player: &impl Player, command: &str) {
    expect_api(
        player.checked_slot().and_then(|slot| host::client_command(slot, command)),
        "client_command",
    )
}

#[track_caller]
pub fn fake_client_command(player: &impl Player, command: &str) {
    expect_api(
        player.checked_slot().and_then(|slot| host::fake_client_command(slot, command)),
        "fake_client_command",
    )
}

#[track_caller]
pub fn reply_to_command<'a>(info: &TypedCommandInfo<'_, impl Player>, message: impl Into<console::Message<'a>>) {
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

/// Command context for shared plugins that do not use a game-specific controller.
pub type CommandInfo<'a> = TypedCommandInfo<'a, Client>;
