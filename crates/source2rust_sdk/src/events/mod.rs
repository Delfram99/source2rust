use crate::schema::wrappers::{CBaseEntity, CCSPlayerPawn};
use crate::{CCSPlayerController, expect_api};

use source2rust_host::events::game_events as host;
pub use source2rust_host::events::game_events::{AsEventKey, EventHook, EventKey};

#[rustfmt::skip]
mod generated;
pub use generated::*;

#[derive(Clone, Copy)]
pub struct GameEvent<'event>(host::GameEvent<'event>);

impl GameEvent<'_> {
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
    pub fn fire_to_client(&self, player: &CCSPlayerController) {
        expect_api(player.checked_slot().and_then(|slot| self.0.fire_to_client(slot)), "fire_to_client")
    }

    #[track_caller]
    pub fn set_player(&self, key: &(impl AsEventKey + ?Sized), player: Option<&CCSPlayerController>) {
        let slot = expect_api(player.map(CCSPlayerController::checked_slot).transpose(), "event.set_player").unwrap_or(-1);
        expect_api(self.0.set_player_slot(key, slot), "event.set_player");
    }
}

impl<'event> From<host::GameEvent<'event>> for GameEvent<'event> {
    fn from(event: host::GameEvent<'event>) -> Self {
        Self(event)
    }
}

impl<'event> core::ops::Deref for GameEvent<'event> {
    type Target = host::GameEvent<'event>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub struct OwnedEvent(host::OwnedEvent);

impl OwnedEvent {
    #[track_caller]
    pub fn create(name: &str, force: bool) -> Self {
        Self(expect_api(host::OwnedEvent::create(name, force), "event.create"))
    }

    pub fn event(&self) -> GameEvent<'_> {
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
    const NAME: &'static str;
    fn from_event(event: &GameEvent<'_>) -> Self;

    #[track_caller]
    fn create(force: bool) -> OwnedEvent {
        OwnedEvent::create(Self::NAME, force)
    }
}

pub struct GameEventInfo<'event> {
    event: GameEvent<'event>,
}

impl<'event> GameEventInfo<'event> {
    #[doc(hidden)]
    pub fn new(event: GameEvent<'event>) -> Self {
        Self { event }
    }

    pub fn event(&self) -> &GameEvent<'event> {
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

fn read_controller(event: &GameEvent<'_>, key: &EventKey) -> Option<CCSPlayerController> {
    let handle = event.get_player_controller_handle(key);
    let player = CCSPlayerController::from_slot(event.get_player_slot(key));
    player.filter(|player| player.handle() == handle)
}

fn read_pawn(event: &GameEvent<'_>, key: &EventKey) -> Option<CCSPlayerPawn> {
    CCSPlayerPawn::from_handle(event.get_player_pawn_handle(key))
}

fn read_entity(event: &GameEvent<'_>, key: &EventKey) -> Option<CBaseEntity> {
    CBaseEntity::from_handle(event.get_entity_handle(key))
}

#[track_caller]
pub fn load_events_from_file(path: &str, search_all: bool) -> i32 {
    expect_api(host::load_events_from_file(path, search_all), "load_events_from_file")
}
