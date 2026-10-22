//! Event transport and snapshots independent of generated game events.
//! Game SDKs specialize the typed forms for their own player controllers.

use crate::{
    expect_api,
    players::{Client, Player},
};
use core::marker::PhantomData;

use source2rust_host::events::game_events as host;
pub use source2rust_host::events::game_events::{AsEventKey, EventHook, EventKey};

pub struct TypedGameEvent<'event, P: Player>(host::GameEvent<'event>, PhantomData<fn() -> P>);

impl<P: Player> Copy for TypedGameEvent<'_, P> {}
impl<P: Player> Clone for TypedGameEvent<'_, P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P: Player> TypedGameEvent<'_, P> {
    #[track_caller]
    pub fn name(&self) -> String {
        expect_api(self.0.name(), "name")
    }

    #[track_caller]
    pub fn get_bool(&self, key: &(impl AsEventKey + ?Sized)) -> bool {
        expect_api(self.0.get_bool(key), "get_bool")
    }

    #[track_caller]
    pub fn set_bool(&self, key: &(impl AsEventKey + ?Sized), value: bool) {
        expect_api(self.0.set_bool(key, value), "set_bool")
    }

    #[track_caller]
    pub fn get_int(&self, key: &(impl AsEventKey + ?Sized)) -> i32 {
        expect_api(self.0.get_int(key), "get_int")
    }

    #[track_caller]
    pub fn set_int(&self, key: &(impl AsEventKey + ?Sized), value: i32) {
        expect_api(self.0.set_int(key, value), "set_int")
    }

    #[track_caller]
    pub fn get_float(&self, key: &(impl AsEventKey + ?Sized)) -> f32 {
        expect_api(self.0.get_float(key), "get_float")
    }

    #[track_caller]
    pub fn set_float(&self, key: &(impl AsEventKey + ?Sized), value: f32) {
        expect_api(self.0.set_float(key, value), "set_float")
    }

    #[track_caller]
    pub fn get_string(&self, key: &(impl AsEventKey + ?Sized)) -> String {
        expect_api(self.0.get_string(key), "get_string")
    }

    #[track_caller]
    pub fn set_string(&self, key: &(impl AsEventKey + ?Sized), value: &str) {
        expect_api(self.0.set_string(key, value), "set_string")
    }

    #[track_caller]
    pub fn get_uint64(&self, key: &(impl AsEventKey + ?Sized)) -> u64 {
        expect_api(self.0.get_uint64(key), "get_uint64")
    }

    #[track_caller]
    pub fn set_uint64(&self, key: &(impl AsEventKey + ?Sized), value: u64) {
        expect_api(self.0.set_uint64(key, value), "set_uint64")
    }

    #[track_caller]
    pub fn get_ptr(&self, key: &(impl AsEventKey + ?Sized)) -> *mut core::ffi::c_void {
        expect_api(self.0.get_ptr(key), "get_ptr")
    }

    #[track_caller]
    pub fn get_player_slot(&self, key: &(impl AsEventKey + ?Sized)) -> i32 {
        expect_api(self.0.get_player_slot(key), "get_player_slot")
    }

    #[track_caller]
    pub fn set_player_slot(&self, key: &(impl AsEventKey + ?Sized), value: i32) {
        expect_api(self.0.set_player_slot(key, value), "set_player_slot")
    }

    #[track_caller]
    pub fn get_player_pawn_handle(&self, key: &(impl AsEventKey + ?Sized)) -> i32 {
        expect_api(self.0.get_player_pawn_handle(key), "get_player_pawn_handle")
    }

    #[track_caller]
    pub fn get_entity_handle(&self, key: &(impl AsEventKey + ?Sized)) -> i32 {
        expect_api(self.0.get_entity_handle(key), "get_entity_handle")
    }

    #[track_caller]
    pub fn set_entity_handle(&self, key: &(impl AsEventKey + ?Sized), value: i32) {
        expect_api(self.0.set_entity_handle(key, value), "set_entity_handle")
    }

    #[track_caller]
    pub fn get_player_controller_handle(&self, key: &(impl AsEventKey + ?Sized)) -> i32 {
        expect_api(self.0.get_player_controller_handle(key), "get_player_controller_handle")
    }

    #[track_caller]
    pub fn set_player_controller_handle(&self, key: &(impl AsEventKey + ?Sized), value: i32) {
        expect_api(self.0.set_player_controller_handle(key, value), "set_player_controller_handle")
    }

    #[track_caller]
    pub fn fire_to_client(&self, player: &P) {
        expect_api(player.checked_slot().and_then(|slot| self.0.fire_to_client(slot)), "fire_to_client")
    }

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

pub struct TypedOwnedEvent<P: Player>(host::OwnedEvent, PhantomData<fn() -> P>);

impl<P: Player> TypedOwnedEvent<P> {
    #[track_caller]
    pub fn create(name: &str, force: bool) -> Self {
        Self(expect_api(host::OwnedEvent::create(name, force), "event.create"), PhantomData)
    }

    pub fn event(&self) -> TypedGameEvent<'_, P> {
        self.0.event().into()
    }

    /// Consumes the event even when the engine reports that it was blocked.
    #[track_caller]
    pub fn fire(self, dont_broadcast: bool) -> bool {
        expect_api(self.0.fire(dont_broadcast), "event.fire")
    }

    #[track_caller]
    pub fn cancel(self) {
        expect_api(self.0.cancel(), "event.cancel")
    }
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Action {
    #[default]
    Continue = source2rust_abi::HOOK_CONTINUE,
    Changed = source2rust_abi::HOOK_CHANGED,
    Handled = source2rust_abi::HOOK_HANDLED,
    Stop = source2rust_abi::HOOK_STOP,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HookMode {
    Pre = source2rust_abi::EVENT_HOOK_PRE,
    #[default]
    Post = source2rust_abi::EVENT_HOOK_POST,
}

/// An owned snapshot of the fields at the time this handler runs.
pub trait EventSpec: Sized {
    type Player: Player;
    const NAME: &'static str;
    fn from_event(event: &TypedGameEvent<'_, Self::Player>) -> Self;

    #[track_caller]
    fn create(force: bool) -> TypedOwnedEvent<Self::Player> {
        TypedOwnedEvent::create(Self::NAME, force)
    }
}

pub struct TypedGameEventInfo<'event, P: Player> {
    event: TypedGameEvent<'event, P>,
}

impl<'event, P: Player> TypedGameEventInfo<'event, P> {
    #[doc(hidden)]
    pub fn new(event: TypedGameEvent<'event, P>) -> Self {
        Self { event }
    }

    pub fn event(&self) -> &TypedGameEvent<'event, P> {
        &self.event
    }

    pub fn dont_broadcast(&self) -> bool {
        self.event.dont_broadcast()
    }

    /// Only Pre handlers can affect the event sent to clients.
    pub fn set_dont_broadcast(&self, value: bool) {
        self.event.set_dont_broadcast(value);
    }
}

pub trait IntoAction {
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

#[track_caller]
pub fn load_events_from_file(path: &str, search_all: bool) -> i32 {
    expect_api(host::load_events_from_file(path, search_all), "load_events_from_file")
}

/// An event accessed through a schema-independent client identity.
pub type GameEvent<'a> = TypedGameEvent<'a, Client>;
pub type GameEventInfo<'a> = TypedGameEventInfo<'a, Client>;
pub type OwnedEvent = TypedOwnedEvent<Client>;
