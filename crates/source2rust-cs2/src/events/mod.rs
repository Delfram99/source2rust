//! Typed snapshots of CS2 events, backed by shared event transport.
use crate::{
    CCSPlayerController,
    schema::wrappers::{CBaseEntity, CCSPlayerPawn},
};
pub use source2rust_sdk::events::{
    Action, AsEventKey, EventHook, EventKey, EventSpec, HookMode, IntoAction, TypedGameEvent, TypedGameEventInfo, TypedOwnedEvent,
    load_events_from_file,
};
pub type GameEvent<'a> = source2rust_sdk::events::TypedGameEvent<'a, CCSPlayerController>;
pub type GameEventInfo<'a> = source2rust_sdk::events::TypedGameEventInfo<'a, CCSPlayerController>;
pub type OwnedEvent = source2rust_sdk::events::TypedOwnedEvent<CCSPlayerController>;
#[rustfmt::skip]
mod generated;
pub use generated::*;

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
