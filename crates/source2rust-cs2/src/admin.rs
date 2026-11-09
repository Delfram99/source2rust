//! Permission and immunity checks for CS2 players.
//!
//! The shared [`source2rust_sdk::admin`] module owns the cache, groups and overrides.
//! This module re-exports that API and specializes convenience checks for
//! [`CCSPlayerController`]. Admin configuration is supplied by a provider plugin.
//!
//! # Check a permission and target separately
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! fn may_kick(caller: Option<&CCSPlayerController>, target: &CCSPlayerController) -> bool {
//!     admin::check_access(caller, "s2r_kick", AdminFlags::KICK)
//!         && admin::can_target(caller, target)
//! }
//! ```
//!
//! `None` is the server console, not an unauthenticated player. Prefer command
//! permission attributes and `CommandInfo::targets` for ordinary admin commands;
//! those entry points apply the same checks before your gameplay operation.

use crate::CCSPlayerController;
pub use source2rust_sdk::admin::*;
/// Checks registered command requirements, global overrides and group rules for a CS2 caller.
#[track_caller]
pub fn check_access(player: Option<&CCSPlayerController>, command: &str, flags: AdminFlags) -> bool {
    source2rust_sdk::admin::check_access_for(player, command, flags)
}

/// Checks a named permission without using a registered command's requirements.
#[track_caller]
pub fn check_override(player: Option<&CCSPlayerController>, name: &str, flags: AdminFlags) -> bool {
    source2rust_sdk::admin::check_override_for(player, name, flags)
}

/// Checks immunity for a CS2 target; `None` denotes the server console.
#[track_caller]
pub fn can_target(source: Option<&CCSPlayerController>, target: &CCSPlayerController) -> bool {
    source2rust_sdk::admin::can_target(source, target)
}
