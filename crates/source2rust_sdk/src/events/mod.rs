use crate::schema::wrappers::{CBaseEntity, CCSPlayerPawn};
use crate::{ApiError, CCSPlayerController};

pub use source2rust_host::events::game_events::{AsEventKey, EventHook, EventKey, GameEvent, OwnedEvent, load_events_from_file};

#[rustfmt::skip]
mod generated;
pub use generated::*;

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
