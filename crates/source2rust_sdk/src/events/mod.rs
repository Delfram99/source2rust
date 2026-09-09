use crate::schema::wrappers::{CBaseEntity, CCSPlayerPawn};
use crate::{ApiError, CCSPlayerController};

use source2rust_host::events::game_events as host;
pub use source2rust_host::events::game_events::{AsEventKey, EventHook, EventKey, load_events_from_file};

#[rustfmt::skip]
mod generated;
pub use generated::*;

#[derive(Clone, Copy)]
pub struct GameEvent<'event>(host::GameEvent<'event>);

impl GameEvent<'_> {
    pub fn fire_to_client(&self, player: &CCSPlayerController) -> Result<(), ApiError> {
        self.0.fire_to_client(player.checked_slot()?)
    }

    pub fn set_player(&self, key: &(impl AsEventKey + ?Sized), player: Option<&CCSPlayerController>) -> Result<(), ApiError> {
        let slot = player.map(CCSPlayerController::checked_slot).transpose()?.unwrap_or(-1);
        self.0.set_player_slot(key, slot)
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
    pub fn create(name: &str, force: bool) -> Result<Self, ApiError> {
        host::OwnedEvent::create(name, force).map(Self)
    }

    pub fn event(&self) -> GameEvent<'_> {
        self.0.event().into()
    }

    /// Consumes the event even when the engine reports that it was blocked.
    pub fn fire(self, dont_broadcast: bool) -> Result<bool, ApiError> {
        self.0.fire(dont_broadcast)
    }

    pub fn cancel(self) -> Result<(), ApiError> {
        self.0.cancel()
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
    fn from_event(event: &GameEvent<'_>) -> Result<Self, ApiError>;

    fn create(force: bool) -> Result<OwnedEvent, ApiError> {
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

fn read_controller(event: &GameEvent<'_>, key: &EventKey) -> Result<Option<CCSPlayerController>, ApiError> {
    let handle = event.get_player_controller_handle(key)?;
    let player = CCSPlayerController::from_slot(event.get_player_slot(key)?);
    Ok(player.filter(|player| player.handle() == handle))
}

fn read_pawn(event: &GameEvent<'_>, key: &EventKey) -> Result<Option<CCSPlayerPawn>, ApiError> {
    Ok(CCSPlayerPawn::from_handle(event.get_player_pawn_handle(key)?))
}

fn read_entity(event: &GameEvent<'_>, key: &EventKey) -> Result<Option<CBaseEntity>, ApiError> {
    Ok(CBaseEntity::from_handle(event.get_entity_handle(key)?))
}
