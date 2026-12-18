//! Console commands and PRE/POST command listeners.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[console_command("rs_echo", "Print arguments")]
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
//! `CommandArgs::get(0)` is the first argument after the command name.
//!
//! # Register in `on_load`
//!
//! [`register_command!`](crate::register_command!) passes the full command text as `&str`.
//! [`hook_command_listener!`](crate::hook_command_listener!) passes [`&CommandInfo`](CommandInfo).
//! Use plain functions without registration attributes, as in the [plugin example](crate#register-handlers-in-on_load).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! fn echo(player: Option<CCSPlayerController>, text: &str) {
//!     if let Some(player) = player {
//!         console::print_to_chat(&player, text);
//!     }
//! }
//!
//! fn on_join(_player: Option<CCSPlayerController>, command: &CommandInfo) {
//!     info!("Team requested: {}", command.args());
//! }
//!
//! // Inside on_load
//! register_command!("rs_echo", "Echo the full command", echo);
//! hook_command_listener!("jointeam", mode = HookMode::Post, on_join);
//! ```
//!
//! For admin commands, pass [`on_command!(echo)`](crate::on_command!) to [`register_admin_command`]
//! with the required flags and group. Use [`remove_command`] with `"rs_echo"` to remove the
//! command. [`CommandHook::unregister`] removes a listener independently.

mod activity;
pub mod targeting;

use crate::CCSPlayerController;

// CommandInfo and reply_to_command are specialized for CS2 below.
pub use source2rust_sdk::commands::{
    Action, CommandArgs, CommandCallback, CommandCallingContext, CommandHook, CommandListenerCallback, CommandUsage, HookMode, IntoAction,
    TypedCommandInfo, add_listener, add_listener_with_mode, client_command, fake_client_command, register_admin_command, register_command,
    remove_command, remove_listener, remove_listener_with_mode,
};
pub use targeting::{TargetError, TargetFlags, Targets};

/// CS2 command context with typed player selection and chat colors.
#[derive(Debug)]
pub struct CommandInfo<'a>(source2rust_sdk::commands::TypedCommandInfo<'a, CCSPlayerController>);

impl<'a> CommandInfo<'a> {
    #[doc(hidden)]
    pub fn new(slot: i32, context: i32, arguments: CommandArgs<'a>) -> Self {
        Self(source2rust_sdk::commands::TypedCommandInfo::new(slot, context, arguments))
    }

    /// Consumes this context and returns its borrowed parsed arguments.
    pub fn into_arguments(self) -> CommandArgs<'a> {
        self.0.into_arguments()
    }

    /// Resolves an argument (zero is the first one) and replies with a localized
    /// error on failure. Immunity is checked unless NO_IMMUNITY is explicitly set.
    pub fn targets(&self, index: usize, flags: TargetFlags) -> Option<Targets> {
        let Some(pattern) = self.arguments().get(index) else {
            self.validate(CommandUsage::ClientAndServer, index.saturating_add(1), "");
            return None;
        };

        let caller = self.caller();
        let result = if self.caller_slot() != -1 && caller.is_none() {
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

    #[doc(hidden)]
    pub fn validate(&self, usage: CommandUsage, min_args: usize, syntax: &str) -> bool {
        self.0.validate_with_reply(usage, min_args, syntax, |text| self.reply(text))
    }

    /// Replies through the caller's chat or console, applying CS2 chat tags only for chat output.
    #[track_caller]
    pub fn reply<'m>(&self, message: impl Into<crate::console::Message<'m>>) {
        let slot = self.caller_slot();
        if self.is_chat() && slot >= 0 {
            message.into().with_text(slot, |text| {
                crate::expect_api(crate::console::send_chat(slot, None, text), "command.reply")
            });
        } else {
            self.0.reply(message);
        }
    }
}

impl<'a> core::ops::Deref for CommandInfo<'a> {
    type Target = source2rust_sdk::commands::TypedCommandInfo<'a, CCSPlayerController>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Replies using the same destination and formatting as `CommandInfo::reply`.
#[track_caller]
pub fn reply_to_command<'a>(info: &CommandInfo<'_>, message: impl Into<crate::console::Message<'a>>) {
    info.reply(message);
}
