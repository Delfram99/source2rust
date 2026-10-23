//! Voice routing settings, shared by all plugins and reset when a client disconnects.
//! Methods run on the game thread. The engine applies changes on its next voice routing update.
//!
//! # Routing precedence
//!
//! Personal client mutes and `MUTED` take precedence over `Hear` and the other flags.
//! Personal mutes are tracked from the first 32-bit `vban` mask, as in Sharp.
//! Flags and explicit pair overrides work for all supported player slots.
//! `TEAM` and `LISTEN_TEAM` follow SourceMod: they grant team communication without
//! disabling other routes already allowed by the game (for example, alltalk).
//!
//! # Configure one direction
//!
//! ```no_run
//! use source2rust_cs2::{CCSPlayerController, players::{ListenOverride, VoiceFlags}};
//!
//! fn configure(receiver: &CCSPlayerController, sender: &CCSPlayerController) {
//!     sender.set_voice_flags(VoiceFlags::MUTED);
//!     sender.set_voice_flags(VoiceFlags::NORMAL);
//!     receiver.set_listen_override(sender, ListenOverride::Mute);
//!     assert_eq!(receiver.get_listen_override(sender), ListenOverride::Mute);
//!     receiver.set_listen_override(sender, ListenOverride::Default);
//! }
//! ```

use crate::{expect_api, schema::wrappers::CCSPlayerController};
use source2rust_abi as abi;
use source2rust_host::players as host;

bitflags::bitflags! {
    /// Per-player voice settings. Setting flags replaces the previous set.
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct VoiceFlags: u8 {
        /// Use the game's normal voice rules.
        const NORMAL = abi::VOICE_NORMAL;
        /// Prevent everyone from hearing this player, including explicit `Hear` overrides.
        const MUTED = abi::VOICE_MUTED;
        /// Allow this player to speak to everyone.
        const ALL = abi::VOICE_ALL;
        /// Allow this player to hear everyone.
        const LISTEN_ALL = abi::VOICE_LISTEN_ALL;
        /// Allow this player to speak to teammates, including when dead.
        const TEAM = abi::VOICE_TEAM;
        /// Allow this player to hear teammates, including dead teammates.
        const LISTEN_TEAM = abi::VOICE_LISTEN_TEAM;
    }
}

/// A directional override: the receiver's ability to hear one sender.
#[repr(u8)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ListenOverride {
    /// Apply voice flags and game rules normally.
    #[default]
    Default = abi::LISTEN_DEFAULT,
    /// Force this receiver not to hear the sender.
    Mute = abi::LISTEN_MUTE,
    /// Allow hearing unless the sender is muted globally or personally by this receiver.
    Hear = abi::LISTEN_HEAR,
}

impl CCSPlayerController {
    /// Returns this player's current framework voice flags.
    #[track_caller]
    pub fn voice_flags(&self) -> VoiceFlags {
        VoiceFlags::from_bits_retain(expect_api(host::get_voice_flags(self.schema()), "CCSPlayerController::voice_flags"))
    }

    /// Replaces flags for this client. Use `NORMAL` to restore the game's rules.
    #[track_caller]
    pub fn set_voice_flags(&self, flags: VoiceFlags) {
        expect_api(
            host::set_voice_flags(self.schema(), flags.bits()),
            "CCSPlayerController::set_voice_flags",
        );
    }

    /// Returns this receiver's stored override for `sender`, not the final audibility.
    #[track_caller]
    pub fn get_listen_override(&self, sender: &CCSPlayerController) -> ListenOverride {
        match expect_api(
            host::get_listen_override(self.schema(), sender.schema()),
            "CCSPlayerController::get_listen_override",
        ) {
            abi::LISTEN_DEFAULT => ListenOverride::Default,
            abi::LISTEN_MUTE => ListenOverride::Mute,
            abi::LISTEN_HEAR => ListenOverride::Hear,
            value => panic!("CCSPlayerController::get_listen_override: invalid host value {value}"),
        }
    }

    /// Changes whether this receiver hears `sender`; the reverse direction is unaffected.
    /// Settings are shared between plugins. Reset them explicitly when no longer needed.
    #[track_caller]
    pub fn set_listen_override(&self, sender: &CCSPlayerController, value: ListenOverride) {
        expect_api(
            host::set_listen_override(self.schema(), sender.schema(), value as u8),
            "CCSPlayerController::set_listen_override",
        );
    }
}
