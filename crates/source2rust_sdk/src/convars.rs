//! Server ConVars and client queries.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! let enabled = ConVar::create_bool("s2r_enabled", true, "Enable the plugin", ConVarFlags::NOTIFY);
//! let limit = ConVar::create_i32("s2r_limit", 10, "Player limit", ConVarFlags::empty(), Some(1), Some(64));
//! let speed = ConVar::create_f32("s2r_speed", 1.0, "Speed multiplier", ConVarFlags::empty(), Some(0.1), None);
//! let prefix = ConVar::create_string("s2r_prefix", "[S2R]", "Chat prefix", ConVarFlags::empty());
//!
//! let hook = limit.on_change(|convar, old, new| info!("Limit: {old} -> {new} (value={})", convar.get_i32()));
//! limit.set_i32(20);
//! hook.unhook();
//!
//! if let Some(cheats) = ConVar::find("sv_cheats") {
//!     info!("sv_cheats = {}", cheats.get_bool());
//! }
//! ```
//!
//! ConVars are shared by name. Plugin unload removes its subscriptions and pending queries.
//! Setters respect engine bounds and change callbacks. Writes inside a change callback may be deferred to the next frame.

use std::ffi::c_void;
use std::marker::PhantomData;
use std::rc::Rc;

use crate::{CCSPlayerController, expect_api};
use source2rust_host::convars as host;

pub use host::ConVarHook;

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct ConVarFlags: u64 {
        const DEVELOPMENT_ONLY = 1 << 1;
        const GAME_DLL = 1 << 2;
        const CLIENT_DLL = 1 << 3;
        const HIDDEN = 1 << 4;
        const PROTECTED = 1 << 5;
        const SINGLE_PLAYER_ONLY = 1 << 6;
        const ARCHIVE = 1 << 7;
        const NOTIFY = 1 << 8;
        const USER_INFO = 1 << 9;
        const UNLOGGED = 1 << 11;
        const REPLICATED = 1 << 13;
        const CHEAT = 1 << 14;
        const PER_USER = 1 << 15;
        const DEMO = 1 << 16;
        const DONT_RECORD = 1 << 17;
        const RELEASE = 1 << 19;
        const COMMAND_LINE_ENFORCED = 1 << 21;
        const NOT_CONNECTED = 1 << 22;
        const SERVER_CANNOT_QUERY = 1 << 26;
        const DEFENSIVE = 1 << 32;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConVar {
    handle: u64,
    _local: PhantomData<Rc<()>>,
}

impl ConVar {
    fn from_handle(handle: u64) -> Self {
        Self {
            handle,
            _local: PhantomData,
        }
    }

    #[track_caller]
    pub fn create_bool(name: &str, value: bool, description: &str, flags: ConVarFlags) -> Self {
        Self::from_handle(expect_api(
            host::create_bool(name, description, value, flags.bits()),
            "convar.create_bool",
        ))
    }

    #[track_caller]
    pub fn create_i32(name: &str, value: i32, description: &str, flags: ConVarFlags, min: Option<i32>, max: Option<i32>) -> Self {
        Self::from_handle(expect_api(
            host::create_i32(name, description, value, flags.bits(), min, max),
            "convar.create_i32",
        ))
    }

    #[track_caller]
    pub fn create_f32(name: &str, value: f32, description: &str, flags: ConVarFlags, min: Option<f32>, max: Option<f32>) -> Self {
        Self::from_handle(expect_api(
            host::create_f32(name, description, value, flags.bits(), min, max),
            "convar.create_f32",
        ))
    }

    #[track_caller]
    pub fn create_string(name: &str, value: &str, description: &str, flags: ConVarFlags) -> Self {
        Self::from_handle(expect_api(
            host::create_string(name, description, value, flags.bits()),
            "convar.create_string",
        ))
    }

    #[track_caller]
    pub fn find(name: &str) -> Option<Self> {
        expect_api(host::find(name), "convar.find").map(Self::from_handle)
    }

    #[track_caller]
    pub fn get_bool(self) -> bool {
        expect_api(host::get_bool(self.handle), "convar.get_bool")
    }

    #[track_caller]
    pub fn get_i32(self) -> i32 {
        expect_api(host::get_i32(self.handle), "convar.get_i32")
    }

    #[track_caller]
    pub fn get_f32(self) -> f32 {
        expect_api(host::get_f32(self.handle), "convar.get_f32")
    }

    #[track_caller]
    pub fn get_string(self) -> String {
        expect_api(host::get_string(self.handle), "convar.get_string")
    }

    #[track_caller]
    pub fn set_bool(self, value: bool) {
        expect_api(host::set_bool(self.handle, value), "convar.set_bool");
    }

    #[track_caller]
    pub fn set_i32(self, value: i32) {
        expect_api(host::set_i32(self.handle, value), "convar.set_i32");
    }

    #[track_caller]
    pub fn set_f32(self, value: f32) {
        expect_api(host::set_f32(self.handle, value), "convar.set_f32");
    }

    #[track_caller]
    pub fn set_string(self, value: &str) {
        expect_api(host::set_string(self.handle, value), "convar.set_string");
    }

    #[track_caller]
    pub fn flags(self) -> ConVarFlags {
        ConVarFlags::from_bits_retain(expect_api(host::get_flags(self.handle), "convar.flags"))
    }

    #[track_caller]
    pub fn set_flags(self, flags: ConVarFlags) {
        expect_api(host::set_flags(self.handle, flags.bits()), "convar.set_flags");
    }

    /// The callback receives the previous value followed by the new value.
    #[track_caller]
    pub fn on_change(self, mut callback: impl FnMut(ConVar, &str, &str) + 'static) -> ConVarHook {
        expect_api(
            host::hook_change(self.handle, move |handle, old, new| callback(Self::from_handle(handle), old, new)),
            "convar.on_change",
        )
    }

    /// Raw CVValue_t storage. Direct writes bypass bounds, callbacks and replication.
    #[track_caller]
    pub fn value_ptr(self) -> *mut c_void {
        expect_api(host::value_ptr(self.handle), "convar.value_ptr")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryCvarStatus {
    Cancelled,
    ValueIntact,
    CvarNotFound,
    NotACvar,
    CvarProtected,
    Unknown(i32),
}

impl From<i32> for QueryCvarStatus {
    fn from(value: i32) -> Self {
        match value {
            -1 => Self::Cancelled,
            0 => Self::ValueIntact,
            1 => Self::CvarNotFound,
            2 => Self::NotACvar,
            3 => Self::CvarProtected,
            value => Self::Unknown(value),
        }
    }
}

/// Reads the server's cached userinfo value. Use query_client_value for other client ConVars.
#[track_caller]
pub fn get_client_value(player: &CCSPlayerController, name: &str) -> Option<String> {
    expect_api(
        player.checked_slot().and_then(|slot| host::get_client_value(slot, name)),
        "convar.get_client_value",
    )
}

/// Queries a real client asynchronously. Disconnect/map end reports Cancelled; plugin unload only releases the callback.
///
/// ```no_run
/// use source2rust_sdk::prelude::*;
/// fn query(player: &CCSPlayerController) {
///     convars::query_client_value(player, "cl_language", |player, status, name, value| {
///         if status == QueryCvarStatus::ValueIntact {
///             info!("{player:?}: {name}={value}");
///         }
///     });
/// }
/// ```
#[track_caller]
pub fn query_client_value(
    player: &CCSPlayerController,
    name: &str,
    callback: impl FnOnce(Option<CCSPlayerController>, QueryCvarStatus, &str, &str) + 'static,
) {
    let player = player.clone();
    let result = player.checked_slot().and_then(|slot| {
        host::query_client_value(slot, name, move |_, status, name, value| {
            let player = (status != -1 && player.is_valid()).then_some(player);
            callback(player, status.into(), name, value);
        })
    });
    expect_api(result, "convar.query_client_value");
}

/// Sends a client-side override without changing the server's ConVar.
#[track_caller]
pub fn replicate_to_client(player: &CCSPlayerController, name: &str, value: &str) {
    expect_api(
        player.checked_slot().and_then(|slot| host::replicate_to_client(slot, name, value)),
        "convar.replicate_to_client",
    );
}

#[track_caller]
pub fn send_multiple_values(player: &CCSPlayerController, values: &[(&str, &str)]) {
    expect_api(
        player.checked_slot().and_then(|slot| host::send_multiple_values(slot, values)),
        "convar.send_multiple_values",
    );
}
