//! Server ConVars and client queries.
//!
//! # Server variables and change hooks
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! let enabled = ConVar::create_bool("rs_enabled", true, "Enable the plugin", ConVarFlags::NOTIFY);
//! let limit = ConVar::create_i32("rs_limit", 10, "Player limit", ConVarFlags::empty(), Some(1), Some(64));
//! let speed = ConVar::create_f32("rs_speed", 1.0, "Speed multiplier", ConVarFlags::empty(), Some(0.1), None);
//! let prefix = ConVar::create_string("rs_prefix", "[RS]", "Chat prefix", ConVarFlags::empty());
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
//! # Metadata and vectors
//!
//! [`ConVar::name`] copies the engine's canonical name; [`ConVar::value_type`]
//! returns its native type. Cache a found handle instead of looking it up each frame.
//! Vector access copies three floats, with no string conversion or heap allocation.
//! It requires [`ConVarType::Vector3`]; other types are rejected. Setters reject
//! NaN/infinity and use engine callbacks, including deferred writes from a callback.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//! let offset = ConVar::create_vector("rs_offset", Vector::new(0.0, 0.0, 64.0), "Spawn offset", ConVarFlags::empty());
//! assert_eq!(offset.name(), "rs_offset");
//! assert_eq!(offset.value_type(), ConVarType::Vector3);
//! let mut value = offset.get_vector(); // A local copy, not a reference into engine memory.
//! value.z += 16.0;
//! offset.set_vector(value);
//! ```
//!
//! # Lifetime and client queries
//!
//! ConVars are shared by name. Creating an existing name reuses the ConVar only if
//! its native type matches; it does not reset its current/default value, flags, bounds or description.
//! A type mismatch or a conflicting console command is an error.
//!
//! Plugin unload removes its subscriptions, pending queries and deferred writes, **not** the shared
//! ConVar. The engine retains ConVar values and definitions until the server process exits,
//! including across a full Source2Rust unload/reload.
//! Reloading with a different default therefore preserves the server's existing setting.
//! Use a setter to change the current value explicitly; use stable names across reloads.
//! New defaults and bounds passed to `create_*` take effect after a server restart.
//! Copying or dropping a [`ConVar`] handle does not change that lifetime.
//! Setters respect engine bounds and change callbacks. Writing to a ConVar from its own change
//! callback defers the write until the next game frame or pre-world update during hibernation.
//! Only the last pending write from a still-loaded plugin applies. If the ConVar changes again
//! before then, the pending writes for that ConVar are discarded.
//!
//! [`get_client_value`] reads cached userinfo. [`query_client_value`] asks a real
//! client asynchronously and reports a [`QueryCvarStatus`]; see its example below.
//! [`replicate_to_client`] changes a client-side value without changing the server ConVar.

use std::ffi::c_void;
use std::marker::PhantomData;
use std::rc::Rc;

use crate::{expect_api, math::Vector, players::Player};
use source2rust_host::convars as host;

pub use host::ConVarHook;

/// The native s2sdk ConVar storage type. Scalar getters may perform engine conversions;
/// vector access requires an exact Vector3 match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConVarType {
    /// Boolean.
    Bool,
    /// Signed 16-bit integer.
    Int16,
    /// Unsigned 16-bit integer.
    UInt16,
    /// Signed 32-bit integer.
    Int32,
    /// Unsigned 32-bit integer.
    UInt32,
    /// Signed 64-bit integer.
    Int64,
    /// Unsigned 64-bit integer.
    UInt64,
    /// 32-bit float.
    Float32,
    /// 64-bit float.
    Float64,
    /// Engine string.
    String,
    /// Packed engine color.
    Color,
    /// Two-component vector.
    Vector2,
    /// Three-component vector; accessible with get_vector/set_vector.
    Vector3,
    /// Four-component vector.
    Vector4,
    /// Euler angles in degrees.
    QAngle,
    /// Engine world-space vector storage.
    VectorWS,
    /// An unrecognized native discriminant, preserved without an invalid enum cast.
    Unknown(i32),
}

impl From<i32> for ConVarType {
    fn from(value: i32) -> Self {
        match value {
            0 => Self::Bool,
            1 => Self::Int16,
            2 => Self::UInt16,
            3 => Self::Int32,
            4 => Self::UInt32,
            5 => Self::Int64,
            6 => Self::UInt64,
            7 => Self::Float32,
            8 => Self::Float64,
            9 => Self::String,
            10 => Self::Color,
            11 => Self::Vector2,
            12 => Self::Vector3,
            13 => Self::Vector4,
            14 => Self::QAngle,
            15 => Self::VectorWS,
            value => Self::Unknown(value),
        }
    }
}

bitflags::bitflags! {
    /// Engine ConVar flags controlling visibility, replication and policy.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct ConVarFlags: u64 {
        /// Development-only visibility in the engine.
        const DEVELOPMENT_ONLY = 1 << 1;
        /// Declared by the game server module.
        const GAME_DLL = 1 << 2;
        /// Declared by the client module.
        const CLIENT_DLL = 1 << 3;
        /// Hidden from ordinary ConVar listings.
        const HIDDEN = 1 << 4;
        /// Protects sensitive values such as passwords from ordinary disclosure.
        const PROTECTED = 1 << 5;
        /// Prevents clients changing the value while connected to a multiplayer server.
        const SINGLE_PLAYER_ONLY = 1 << 6;
        /// Persisted by the engine configuration system.
        const ARCHIVE = 1 << 7;
        /// Notify clients when the value changes.
        const NOTIFY = 1 << 8;
        /// Included in client userinfo.
        const USER_INFO = 1 << 9;
        /// Suppress normal change logging.
        const UNLOGGED = 1 << 11;
        /// Server value replicated to clients.
        const REPLICATED = 1 << 13;
        /// Subject to the engine cheat policy.
        const CHEAT = 1 << 14;
        /// Engine per-user/splitscreen variable behavior.
        const PER_USER = 1 << 15;
        /// Recorded as part of demo state.
        const DEMO = 1 << 16;
        /// Excluded from ordinary demo recording.
        const DONT_RECORD = 1 << 17;
        /// Available in release products.
        const RELEASE = 1 << 19;
        /// Preserves launch-option values during applicable reset operations.
        const COMMAND_LINE_ENFORCED = 1 << 21;
        /// Client changes restricted while connected to a server.
        const NOT_CONNECTED = 1 << 22;
        /// Client value must not be queried by the server.
        const SERVER_CANNOT_QUERY = 1 << 26;
        /// Engine defensive lookup/access flag.
        const DEFENSIVE = 1 << 32;
    }
}

/// A non-owning handle to a shared native ConVar. Dropping it does not remove the variable.
///
/// Creation requires an active plugin that is not unloading; the variable outlives its unload.
/// See the [module's lifetime rules](crate::convars#lifetime-and-client-queries) for name reuse.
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

    /// Creates a boolean ConVar with a default, description and flags.
    #[track_caller]
    pub fn create_bool(name: &str, value: bool, description: &str, flags: ConVarFlags) -> Self {
        Self::from_handle(expect_api(
            host::create_bool(name, description, value, flags.bits()),
            "convar.create_bool",
        ))
    }

    /// Creates a 32-bit integer ConVar with a default, description and flags. Bounds are optional.
    #[track_caller]
    pub fn create_i32(name: &str, value: i32, description: &str, flags: ConVarFlags, min: Option<i32>, max: Option<i32>) -> Self {
        Self::from_handle(expect_api(
            host::create_i32(name, description, value, flags.bits(), min, max),
            "convar.create_i32",
        ))
    }

    /// Creates a floating-point ConVar with a default, description and flags. Bounds are optional.
    #[track_caller]
    pub fn create_f32(name: &str, value: f32, description: &str, flags: ConVarFlags, min: Option<f32>, max: Option<f32>) -> Self {
        Self::from_handle(expect_api(
            host::create_f32(name, description, value, flags.bits(), min, max),
            "convar.create_f32",
        ))
    }

    /// Creates a string ConVar with a default, description and flags.
    #[track_caller]
    pub fn create_string(name: &str, value: &str, description: &str, flags: ConVarFlags) -> Self {
        Self::from_handle(expect_api(
            host::create_string(name, description, value, flags.bits()),
            "convar.create_string",
        ))
    }

    /// Creates a three-component Vector ConVar. All components must be finite.
    #[track_caller]
    pub fn create_vector(name: &str, value: Vector, description: &str, flags: ConVarFlags) -> Self {
        Self::from_handle(expect_api(
            host::create_vector(name, description, [value.x, value.y, value.z], flags.bits()),
            "convar.create_vector",
        ))
    }

    /// Finds an existing ConVar without creating one.
    #[track_caller]
    pub fn find(name: &str) -> Option<Self> {
        expect_api(host::find(name), "convar.find").map(Self::from_handle)
    }

    /// Returns an owned copy of the engine's canonical name.
    #[track_caller]
    pub fn name(self) -> String {
        expect_api(host::get_name(self.handle), "convar.name")
    }

    /// Returns the native storage type without converting the value.
    #[track_caller]
    pub fn value_type(self) -> ConVarType {
        expect_api(host::get_type(self.handle), "convar.value_type").into()
    }

    /// Copies a Vector3 value. Modifying the returned Vector does not write it back.
    /// Panics if this ConVar is not a Vector3; use set_vector to update it.
    #[track_caller]
    pub fn get_vector(self) -> Vector {
        let [x, y, z] = expect_api(host::get_vector(self.handle), "convar.get_vector");
        Vector { x, y, z }
    }

    /// Sets a Vector3 through the engine, preserving bounds and change callbacks.
    /// Panics on a type mismatch or non-finite component. Callback writes may be deferred.
    #[track_caller]
    pub fn set_vector(self, value: Vector) {
        expect_api(host::set_vector(self.handle, [value.x, value.y, value.z]), "convar.set_vector");
    }

    /// Reads the ConVar as a boolean.
    #[track_caller]
    pub fn get_bool(self) -> bool {
        expect_api(host::get_bool(self.handle), "convar.get_bool")
    }

    /// Reads the ConVar as a 32-bit integer.
    #[track_caller]
    pub fn get_i32(self) -> i32 {
        expect_api(host::get_i32(self.handle), "convar.get_i32")
    }

    /// Reads the ConVar as a floating-point value.
    #[track_caller]
    pub fn get_f32(self) -> f32 {
        expect_api(host::get_f32(self.handle), "convar.get_f32")
    }

    /// Reads the ConVar as an owned string.
    #[track_caller]
    pub fn get_string(self) -> String {
        expect_api(host::get_string(self.handle), "convar.get_string")
    }

    /// Sets the ConVar from a boolean through the engine.
    #[track_caller]
    pub fn set_bool(self, value: bool) {
        expect_api(host::set_bool(self.handle, value), "convar.set_bool");
    }

    /// Sets the ConVar from a 32-bit integer through the engine.
    #[track_caller]
    pub fn set_i32(self, value: i32) {
        expect_api(host::set_i32(self.handle, value), "convar.set_i32");
    }

    /// Sets the ConVar from a floating-point value through the engine.
    #[track_caller]
    pub fn set_f32(self, value: f32) {
        expect_api(host::set_f32(self.handle, value), "convar.set_f32");
    }

    /// Sets the ConVar from a string through the engine.
    #[track_caller]
    pub fn set_string(self, value: &str) {
        expect_api(host::set_string(self.handle, value), "convar.set_string");
    }

    /// Returns the native ConVar flags.
    #[track_caller]
    pub fn flags(self) -> ConVarFlags {
        ConVarFlags::from_bits_retain(expect_api(host::get_flags(self.handle), "convar.flags"))
    }

    /// Replaces the native ConVar flags.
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

/// Completion status of an asynchronous client ConVar query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryCvarStatus {
    /// Query canceled before a usable reply.
    Cancelled,
    /// The client returned a value.
    ValueIntact,
    /// No client ConVar with this name exists.
    CvarNotFound,
    /// The name refers to something other than a ConVar.
    NotACvar,
    /// The client refuses to disclose this ConVar.
    CvarProtected,
    /// An unrecognized engine status code, preserved for diagnostics.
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
pub fn get_client_value(player: &impl Player, name: &str) -> Option<String> {
    expect_api(
        player.checked_slot().and_then(|slot| host::get_client_value(slot, name)),
        "convar.get_client_value",
    )
}

/// Queries a real client asynchronously. The callback receives [`QueryCvarStatus::Cancelled`]
/// on disconnect, map end, or after 10 seconds without a reply. For bots, it runs
/// immediately with the same status. Unloading the plugin drops the callback without calling it.
///
/// ```no_run
/// use source2rust_sdk::prelude::*;
/// fn query(player: &Client) {
///     convars::query_client_value(player, "cl_language", |player, status, name, value| {
///         if status == QueryCvarStatus::ValueIntact {
///             info!("{player:?}: {name}={value}");
///         }
///     });
/// }
/// ```
#[track_caller]
pub fn query_client_value<P: Player>(player: &P, name: &str, callback: impl FnOnce(Option<P>, QueryCvarStatus, &str, &str) + 'static) {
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
pub fn replicate_to_client(player: &impl Player, name: &str, value: &str) {
    expect_api(
        player.checked_slot().and_then(|slot| host::replicate_to_client(slot, name, value)),
        "convar.replicate_to_client",
    );
}

/// Sends multiple client-side ConVar values without changing the server ConVars.
#[track_caller]
pub fn send_multiple_values(player: &impl Player, values: &[(&str, &str)]) {
    expect_api(
        player.checked_slot().and_then(|slot| host::send_multiple_values(slot, values)),
        "convar.send_multiple_values",
    );
}
