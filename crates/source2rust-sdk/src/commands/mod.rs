//! Command registration, arguments and replies shared by game SDKs.
//!
//! # Register a command
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[console_command("rs_echo", "Print an argument")]
//! fn echo(_player: Option<Client>, command: &CommandInfo) {
//!     let text = command.arguments().get(0).unwrap_or("Hello!");
//!     command.reply(text);
//! }
//! ```
//!
//! The `plugin!` entry point registers attributed commands on load. To register
//! the same handler in `on_load`, remove the attribute and call
//! `register_command!("rs_echo", "Print an argument", echo);`. Use `Client` for
//! player-only commands or `Option<Client>` to allow the server console.
//! Command handlers run synchronously and return `()`. Handle errors inside the callback.
//!
//! Index zero is the first argument **after** the command name. With the default chat
//! triggers, `!echo hello` and `/echo hello` resolve to `rs_echo`; `/` hides the
//! original chat command. Trigger configuration belongs to the server.
//! Server console `say "!echo hello"` uses the same triggers. The callback has
//! chat calling context and server slot `-1`; replies still go to the server console.
//!
//! # Context and replies
//!
//! [`CommandInfo::caller`] returns `None` for the server console. Client console
//! commands are still client calls: [`CommandInfo::is_console`] alone does not mean
//! the caller is the server. Use `caller_slot() == -1` for that distinction.
//!
//! [`CommandInfo::reply`] selects server console, client console or chat from the
//! invocation. The common SDK sends plain text; a game SDK may add chat formatting.
//! Arguments borrow the callback's command data. Copy values you need to keep.
//!
//! # Permissions and listeners
//!
//! Use the command macro's admin requirements or [`register_admin_command`] to
//! check permissions before the handler. See [`crate::admin`] for overrides and
//! immunity; permission to run a command does not by itself permit targeting every
//! player. Game-specific target parsing lives in the game SDK.
//!
//! Prefer the safe `#[command_listener]` and `hook_command_listener!` macros to
//! the low-level callback functions below. Pre listeners can block dispatch;
//! Post listeners observe it. Plugin unload removes registrations automatically.
//!
//! # Remove a command
//!
//! [`remove_command`] removes one registration owned by the calling plugin,
//! including its chat triggers. Listeners are independent and stay registered.
//! The name can be registered again. Removal is allowed inside the handler.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//! assert!(commands::remove_command("rs_echo"));
//! assert!(!commands::remove_command("rs_echo")); // Already removed.
//! ```

mod handler;

use crate::console;
pub use crate::events::{Action, HookMode, IntoAction};
use crate::{
    expect_api,
    players::{Client, Player},
};
use core::marker::PhantomData;
use source2rust_host::events::commands as host;
pub use source2rust_host::events::commands::{CommandArgs, CommandCallback, CommandHook, CommandListenerCallback};

/// The input channel that invoked a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandCallingContext {
    /// A server or client console invocation.
    Console,
    /// An invocation through a configured chat trigger.
    Chat,
}

/// Which callers may enter a command handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandUsage {
    /// Require a connected client.
    ClientOnly,
    /// Allow only the server console; client attempts are silently rejected.
    ServerOnly,
    /// Accept either a client or the server console. The player parameter must be optional.
    ///
    /// ```compile_fail,E0277
    /// use source2rust_sdk::prelude::*;
    ///
    /// #[console_command("rs_status", "Show status")]
    /// #[command_helper(who_can_execute = ClientAndServer)]
    /// fn status(_player: Client, _command: &CommandInfo) {}
    /// ```
    ClientAndServer,
}

/// Borrowed command arguments and caller context specialized for a player type.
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

    /// Returns the client slot, or `-1` for the server console.
    pub fn caller_slot(&self) -> i32 {
        self.slot
    }

    /// Resolves the caller as a player, or returns `None` for the server or unavailable identity.
    pub fn caller(&self) -> Option<P> {
        P::from_slot(self.slot)
    }

    /// Returns whether input came through chat or a console.
    pub fn calling_context(&self) -> CommandCallingContext {
        self.context
    }

    /// Whether this invocation originated from a chat trigger.
    pub fn is_chat(&self) -> bool {
        self.context == CommandCallingContext::Chat
    }

    /// Whether this is a console invocation, including the client console.
    pub fn is_console(&self) -> bool {
        self.context == CommandCallingContext::Console
    }

    /// Returns the registered command name, excluding arguments.
    pub fn command(&self) -> &str {
        self.arguments.command()
    }

    /// Returns the raw argument string, excluding the command name.
    pub fn args(&self) -> &str {
        self.arguments.args_string()
    }

    /// Borrows parsed arguments; index zero is the first argument after the command name.
    pub fn arguments(&self) -> &CommandArgs<'a> {
        &self.arguments
    }

    /// Consumes the context and returns its borrowed argument view.
    pub fn into_arguments(self) -> CommandArgs<'a> {
        self.arguments
    }

    /// Replies in the caller's language and input channel; console replies include a newline.
    #[track_caller]
    pub fn reply<'m>(&self, message: impl Into<console::Message<'m>>) {
        let result = message.into().with_text(self.slot, |text| {
            let text = console::prefix::plain_message(&console::prefix::for_slot(self.slot), text);

            if self.slot == -1 {
                source2rust_host::console::print_to_server(&format!("{text}\n"))
            } else if self.is_chat() {
                source2rust_host::console::print_to_client(self.slot, console::HudDestination::Chat as i32, &text)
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
        match usage {
            CommandUsage::ClientOnly if self.slot < 0 => {
                reply("This command can only be executed by clients.");
                return false;
            }
            CommandUsage::ServerOnly if self.slot >= 0 => return false,
            _ => {}
        }

        if self.arguments.count() >= min_args {
            return true;
        }

        let error = if syntax.is_empty() {
            crate::translations::CORE.for_command(self, "command.usage_min_args", &[&self.command(), &min_args])
        } else {
            crate::translations::CORE.for_command(self, "command.usage", &[&self.command(), &syntax])
        };
        reply(&error);
        false
    }
}

/// Sends a command to the client for execution, subject to engine restrictions.
///
/// Do not concatenate untrusted input into command text.
#[track_caller]
pub fn client_command(player: &impl Player, command: &str) {
    expect_api(
        player.checked_slot().and_then(|slot| host::client_command(slot, command)),
        "client_command",
    )
}

/// Executes a command on the server as if issued by this client.
///
/// This is not the same as asking the remote client to execute it.
#[track_caller]
pub fn fake_client_command(player: &impl Player, command: &str) {
    expect_api(
        player.checked_slot().and_then(|slot| host::fake_client_command(slot, command)),
        "fake_client_command",
    )
}

/// Replies using the invocation context; equivalent to `info.reply(message)`.
#[track_caller]
pub fn reply_to_command<'a>(info: &TypedCommandInfo<'_, impl Player>, message: impl Into<console::Message<'a>>) {
    info.reply(message);
}

/// Registers a low-level command callback owned by the current plugin.
///
/// Use `#[console_command]` or `register_command!` for a typed, panic-guarded handler.
#[track_caller]
pub fn register_command(name: &str, description: &str, callback: CommandCallback) {
    expect_api(host::register_command(name, description, callback), "register_command")
}

/// Removes the calling plugin's command by its registered name (case-insensitive).
///
/// Returns false if absent or owned by another plugin/the engine. Pass `rs_echo`,
/// not its `!echo` chat alias. Independent command listeners are not removed.
#[track_caller]
pub fn remove_command(name: &str) -> bool {
    expect_api(host::remove_command(name), "remove_command")
}

/// Registers a low-level Pre command listener and returns its removal handle.
#[track_caller]
pub fn add_listener(name: &str, callback: CommandListenerCallback) -> CommandHook {
    add_listener_with_mode(name, HookMode::Pre, callback)
}

/// Registers a low-level listener in the requested mode. Prefer the registration macros.
#[track_caller]
pub fn add_listener_with_mode(name: &str, mode: HookMode, callback: CommandListenerCallback) -> CommandHook {
    expect_api(host::add_listener(name, mode as i32, callback), "add_listener_with_mode")
}

/// Removes the matching low-level Pre command listener.
#[track_caller]
pub fn remove_listener(name: &str, callback: CommandListenerCallback) {
    remove_listener_with_mode(name, HookMode::Pre, callback);
}

/// Removes the matching callback, command name and hook mode.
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

crate::__command_handlers!(Client);
