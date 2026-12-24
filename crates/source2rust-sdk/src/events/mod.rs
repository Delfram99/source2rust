//! Game-independent event transport, hook results and snapshot traits.
//!
//! For named game events and registration examples, use your game SDK's `events`
//! module. CS2 specializes these types with its player-controller wrapper and
//! generates one [`EventSpec`] per engine event.
//!
//! # Read a borrowed event
//!
//! ```no_run
//! use source2rust_sdk::events::GameEvent;
//!
//! fn inspect(event: &GameEvent<'_>) {
//!     let name = event.name();
//!     if name == "round_start" {
//!         let time_limit = event.get_int("timelimit");
//!         source2rust_sdk::info!("{name}: {time_limit}");
//!     }
//! }
//! ```
//!
//! # Ownership and dispatch
//!
//! - [`TypedGameEvent`] borrows an engine event. Keep access inside its callback.
//! - [`EventSpec`] converts that view into an owned snapshot. Editing a snapshot
//!   does not write back to the engine.
//! - [`TypedGameEventInfo`] exposes the callback's live view and broadcast flag.
//! - [`TypedOwnedEvent`] owns a newly created event. Firing or canceling consumes
//!   it; dropping it without firing releases it.
//!
//! Use [`HookMode::Pre`] to modify or block dispatch. Post hooks see a copy and
//! cannot change what clients already received. Setters write immediately;
//! returning [`Action::Changed`] is not what commits a change.
//!
//! # Errors and thread use
//!
//! Engine calls require the game thread and a loaded plugin. These SDK wrappers
//! panic on host errors; the framework catches panics at callback boundaries.
//! Field names and types must match the engine's event definition. A missing key
//! can produce an engine default, so a successful read does not validate a schema.

use crate::{
    expect_api,
    players::{Client, Player},
};
use core::marker::PhantomData;

use source2rust_host::events::game_events as host;
pub use source2rust_host::events::game_events::{AsEventKey, EventHook, EventKey};

/// A borrowed engine event, specialized for a game SDK player type.
pub struct TypedGameEvent<'event, P: Player>(host::GameEvent<'event>, PhantomData<fn() -> P>);

impl<P: Player> Copy for TypedGameEvent<'_, P> {}
impl<P: Player> Clone for TypedGameEvent<'_, P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P: Player> TypedGameEvent<'_, P> {
    /// Copies the engine event name into an owned string.
    #[track_caller]
    pub fn name(&self) -> String {
        expect_api(self.0.name(), "name")
    }

    /// Reads the boolean field named by `key`.
    #[track_caller]
    pub fn get_bool(&self, key: &(impl AsEventKey + ?Sized)) -> bool {
        expect_api(self.0.get_bool(key), "get_bool")
    }

    /// Writes the boolean field immediately; use a Pre hook to affect dispatch.
    #[track_caller]
    pub fn set_bool(&self, key: &(impl AsEventKey + ?Sized), value: bool) {
        expect_api(self.0.set_bool(key, value), "set_bool")
    }

    /// Reads the integer field named by `key`.
    #[track_caller]
    pub fn get_int(&self, key: &(impl AsEventKey + ?Sized)) -> i32 {
        expect_api(self.0.get_int(key), "get_int")
    }

    /// Writes the integer field immediately; use a Pre hook to affect dispatch.
    #[track_caller]
    pub fn set_int(&self, key: &(impl AsEventKey + ?Sized), value: i32) {
        expect_api(self.0.set_int(key, value), "set_int")
    }

    /// Reads the floating-point field named by `key`.
    #[track_caller]
    pub fn get_float(&self, key: &(impl AsEventKey + ?Sized)) -> f32 {
        expect_api(self.0.get_float(key), "get_float")
    }

    /// Writes the floating-point field immediately; use a Pre hook to affect dispatch.
    #[track_caller]
    pub fn set_float(&self, key: &(impl AsEventKey + ?Sized), value: f32) {
        expect_api(self.0.set_float(key, value), "set_float")
    }

    /// Copies the string field named by `key`.
    #[track_caller]
    pub fn get_string(&self, key: &(impl AsEventKey + ?Sized)) -> String {
        expect_api(self.0.get_string(key), "get_string")
    }

    /// Writes the string field immediately; use a Pre hook to affect dispatch.
    #[track_caller]
    pub fn set_string(&self, key: &(impl AsEventKey + ?Sized), value: &str) {
        expect_api(self.0.set_string(key, value), "set_string")
    }

    /// Reads the unsigned 64-bit field named by `key`.
    #[track_caller]
    pub fn get_uint64(&self, key: &(impl AsEventKey + ?Sized)) -> u64 {
        expect_api(self.0.get_uint64(key), "get_uint64")
    }

    /// Writes the unsigned 64-bit field immediately; use a Pre hook to affect dispatch.
    #[track_caller]
    pub fn set_uint64(&self, key: &(impl AsEventKey + ?Sized), value: u64) {
        expect_api(self.0.set_uint64(key, value), "set_uint64")
    }

    /// Reads an opaque pointer value. It is not owned and must not outlive the engine object.
    #[track_caller]
    pub fn get_ptr(&self, key: &(impl AsEventKey + ?Sized)) -> *mut core::ffi::c_void {
        expect_api(self.0.get_ptr(key), "get_ptr")
    }

    /// Reads the player slot represented by this event key; no player is represented by `-1`.
    #[track_caller]
    pub fn get_player_slot(&self, key: &(impl AsEventKey + ?Sized)) -> i32 {
        expect_api(self.0.get_player_slot(key), "get_player_slot")
    }

    /// Sets a player key from a slot. Prefer `set_player` when you have a player wrapper.
    #[track_caller]
    pub fn set_player_slot(&self, key: &(impl AsEventKey + ?Sized), value: i32) {
        expect_api(self.0.set_player_slot(key, value), "set_player_slot")
    }

    /// Reads the full pawn handle associated with a player event key.
    #[track_caller]
    pub fn get_player_pawn_handle(&self, key: &(impl AsEventKey + ?Sized)) -> i32 {
        expect_api(self.0.get_player_pawn_handle(key), "get_player_pawn_handle")
    }

    /// Reads an entity handle, including its serial number; this is not an entity index.
    #[track_caller]
    pub fn get_entity_handle(&self, key: &(impl AsEventKey + ?Sized)) -> i32 {
        expect_api(self.0.get_entity_handle(key), "get_entity_handle")
    }

    /// Writes a full entity handle to an entity-valued event key.
    #[track_caller]
    pub fn set_entity_handle(&self, key: &(impl AsEventKey + ?Sized), value: i32) {
        expect_api(self.0.set_entity_handle(key, value), "set_entity_handle")
    }

    /// Reads the full controller handle associated with a player event key.
    #[track_caller]
    pub fn get_player_controller_handle(&self, key: &(impl AsEventKey + ?Sized)) -> i32 {
        expect_api(self.0.get_player_controller_handle(key), "get_player_controller_handle")
    }

    /// Writes a full controller handle to a player-valued event key.
    #[track_caller]
    pub fn set_player_controller_handle(&self, key: &(impl AsEventKey + ?Sized), value: i32) {
        expect_api(self.0.set_player_controller_handle(key, value), "set_player_controller_handle")
    }

    /// Sends the event to one valid player without consuming the event owner.
    #[track_caller]
    pub fn fire_to_client(&self, player: &P) {
        expect_api(player.checked_slot().and_then(|slot| self.0.fire_to_client(slot)), "fire_to_client")
    }

    /// Sets a player event key after validating its identity; `None` clears it with slot `-1`.
    #[track_caller]
    pub fn set_player(&self, key: &(impl AsEventKey + ?Sized), player: Option<&P>) {
        let slot = expect_api(player.map(P::checked_slot).transpose(), "event.set_player").unwrap_or(-1);
        expect_api(self.0.set_player_slot(key, slot), "event.set_player");
    }
}

impl<'event, P: Player> From<host::GameEvent<'event>> for TypedGameEvent<'event, P> {
    fn from(event: host::GameEvent<'event>) -> Self {
        Self(event, PhantomData)
    }
}

impl<'event, P: Player> core::ops::Deref for TypedGameEvent<'event, P> {
    type Target = host::GameEvent<'event>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// An engine event released on drop unless already consumed by `fire` or `cancel`.
pub struct TypedOwnedEvent<P: Player>(host::OwnedEvent, PhantomData<fn() -> P>);

impl<P: Player> TypedOwnedEvent<P> {
    /// Creates a defined engine event. `force` permits creation without listeners.
    ///
    /// Panics if the name is unknown or the engine refuses creation.
    #[track_caller]
    pub fn create(name: &str, force: bool) -> Self {
        Self(expect_api(host::OwnedEvent::create(name, force), "event.create"), PhantomData)
    }

    /// Borrows the event for reading or writing; the view cannot outlive its owner or callback.
    pub fn event(&self) -> TypedGameEvent<'_, P> {
        self.0.event().into()
    }

    /// Consumes the event even when the engine reports that it was blocked.
    #[track_caller]
    pub fn fire(self, dont_broadcast: bool) -> bool {
        expect_api(self.0.fire(dont_broadcast), "event.fire")
    }

    /// Releases this event without firing it.
    #[track_caller]
    pub fn cancel(self) {
        expect_api(self.0.cancel(), "event.cancel")
    }
}

#[repr(i32)]
/// Hook result. The containing hook API determines which actions it supports.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Action {
    #[default]
    /// Continue dispatch without requesting cancellation.
    Continue = source2rust_abi::HOOK_CONTINUE,
    /// Continue dispatch after changing hook data; setters already apply the change.
    Changed = source2rust_abi::HOOK_CHANGED,
    /// For Pre game-event hooks, block engine dispatch but continue remaining Pre handlers.
    Handled = source2rust_abi::HOOK_HANDLED,
    /// For Pre game-event hooks, block engine dispatch and stop remaining Pre handlers.
    Stop = source2rust_abi::HOOK_STOP,
}

#[repr(i32)]
/// When a callback runs relative to the engine operation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HookMode {
    /// Run before engine dispatch; can modify or block the event.
    Pre = source2rust_abi::EVENT_HOOK_PRE,
    #[default]
    /// Run after the dispatch attempt with a copy; return values cannot block it.
    Post = source2rust_abi::EVENT_HOOK_POST,
}

/// An owned snapshot of the fields at the time this handler runs.
pub trait EventSpec: Sized {
    /// Player identity used when resolving event player fields.
    type Player: Player;
    /// Exact engine event name used for registration and creation.
    const NAME: &'static str;
    /// Copies the fields from a borrowed engine event into a Rust snapshot.
    fn from_event(event: &TypedGameEvent<'_, Self::Player>) -> Self;

    /// Creates an owned engine event with this event type's name; see [`TypedOwnedEvent::create`].
    #[track_caller]
    fn create(force: bool) -> TypedOwnedEvent<Self::Player> {
        TypedOwnedEvent::create(Self::NAME, force)
    }
}

/// Callback-scoped access to the event view and broadcast policy.
pub struct TypedGameEventInfo<'event, P: Player> {
    event: TypedGameEvent<'event, P>,
}

impl<'event, P: Player> TypedGameEventInfo<'event, P> {
    #[doc(hidden)]
    pub fn new(event: TypedGameEvent<'event, P>) -> Self {
        Self { event }
    }

    /// Borrows the event for reading or writing; the view cannot outlive its owner or callback.
    pub fn event(&self) -> &TypedGameEvent<'event, P> {
        &self.event
    }

    /// Returns the broadcast flag stored in the current callback context.
    pub fn dont_broadcast(&self) -> bool {
        self.event.dont_broadcast()
    }

    /// Only Pre handlers can affect the event sent to clients.
    pub fn set_dont_broadcast(&self, value: bool) {
        self.event.set_dont_broadcast(value);
    }
}

#[doc(hidden)]
pub trait EventHandler<E: EventSpec, Args> {
    fn dispatch(self, event: TypedGameEvent<'_, E::Player>) -> Action;
}

impl<E: EventSpec, F: FnOnce(E) -> R, R: IntoAction> EventHandler<E, fn(E)> for F {
    fn dispatch(self, event: TypedGameEvent<'_, E::Player>) -> Action {
        self(E::from_event(&event)).into_action()
    }
}

impl<E: EventSpec, F, R: IntoAction> EventHandler<E, fn(E, TypedGameEventInfo<'_, E::Player>)> for F
where
    F: FnOnce(E, TypedGameEventInfo<'_, E::Player>) -> R,
{
    fn dispatch(self, event: TypedGameEvent<'_, E::Player>) -> Action {
        self(E::from_event(&event), TypedGameEventInfo::new(event)).into_action()
    }
}

impl<E: EventSpec, F, R: IntoAction> EventHandler<E, fn(TypedGameEvent<'_, E::Player>)> for F
where
    F: FnOnce(TypedGameEvent<'_, E::Player>) -> R,
{
    fn dispatch(self, event: TypedGameEvent<'_, E::Player>) -> Action {
        self(event).into_action()
    }
}

impl<E: EventSpec, F, R: IntoAction> EventHandler<E, fn(TypedGameEvent<'_, E::Player>, TypedGameEventInfo<'_, E::Player>)> for F
where
    F: for<'a> FnOnce(TypedGameEvent<'a, E::Player>, TypedGameEventInfo<'a, E::Player>) -> R,
{
    fn dispatch(self, event: TypedGameEvent<'_, E::Player>) -> Action {
        self(event, TypedGameEventInfo::new(event)).into_action()
    }
}

/// Converts a handler return value to a hook result; `()` means `Continue`.
pub trait IntoAction {
    /// Converts the handler result without performing another engine operation.
    fn into_action(self) -> Action;
}

impl IntoAction for Action {
    fn into_action(self) -> Action {
        self
    }
}

impl IntoAction for () {
    fn into_action(self) -> Action {
        Action::Continue
    }
}

/// Loads event definitions through the engine. The returned integer is engine-specific.
///
/// `path` is an engine filesystem path; `search_all` controls searching all mounted paths.
/// CS2 does not provide a reliable event count or success flag through this return value.
#[track_caller]
pub fn load_events_from_file(path: &str, search_all: bool) -> i32 {
    expect_api(host::load_events_from_file(path, search_all), "load_events_from_file")
}

/// An event accessed through a schema-independent client identity.
pub type GameEvent<'a> = TypedGameEvent<'a, Client>;
/// Callback context using a game-independent client identity.
pub type GameEventInfo<'a> = TypedGameEventInfo<'a, Client>;
/// Owned event using a game-independent client identity.
pub type OwnedEvent = TypedOwnedEvent<Client>;
