//! Typed CS2 game events and hooks.
//!
//! # Observe an event
//!
//! The event type selects the engine event name. The attribute registers the handler
//! when `plugin!` loads your plugin and removes it on unload. `Post` is the default.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[game_event_handler]
//! fn on_death(event: PlayerDeathEvent) {
//!     if let Some(player) = event.userid {
//!         info!("Player slot {} died with weapon {}", player.slot(), event.weapon);
//!     }
//! }
//! ```
//!
//! Player and entity fields are `Option`: world damage, disconnections, or an invalid
//! handle can leave them empty. A stored player wrapper must still be valid when used
//! later; a slot alone can be reused by another player.
//!
//! # Read selected fields
//!
//! Put the event type in the attribute and take a borrowed [`GameEvent`] to skip
//! the full snapshot. Each getter reads just the requested field.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[game_event_handler(PlayerHurtEvent)]
//! fn on_hurt(event: GameEvent<'_>) {
//!     let damage = event.get_int("dmg_health");
//!     info!("Damage: {damage}");
//! }
//! ```
//!
//! For a Pre hook use `#[game_event_handler(PlayerHurtEvent, pre)]`. To register
//! in `on_load`, omit the attribute and use `register_event!(PlayerHurtEvent, on_hurt)`.
//! Match the key and getter to the event definition. A static [`EventKey`] caches
//! the key ID across calls, e.g. `static DAMAGE: EventKey = EventKey::new(c"dmg_health");`
//! with `event.get_int(&DAMAGE)`.
//!
//! # Modify before dispatch
//!
//! Generated event structs are **owned snapshots**, not mutable engine views.
//! Changing a struct field does not change the live event. Use the second argument,
//! [`GameEventInfo`], to modify it during a `Pre` hook:
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[game_event_handler(pre)]
//! fn hide_death_notice(_event: PlayerDeathEvent, info: GameEventInfo) -> Action {
//!     info.set_dont_broadcast(true);
//!     Action::Continue
//! }
//! ```
//!
//! This suppresses the client broadcast, not the damage or death that caused the
//! event. To change a field, use `info.event().set_bool("headshot", false)` or the
//! matching typed setter with a field defined by that event.
//!
//! | Pre result | Effect |
//! | --- | --- |
//! | [`Action::Continue`] | Continue dispatch |
//! | [`Action::Changed`] | Continue dispatch after a modification |
//! | [`Action::Handled`] | Block engine dispatch, but allow remaining Pre hooks |
//! | [`Action::Stop`] | Block engine dispatch and skip remaining Pre hooks |
//!
//! Setters update the event immediately; returning `Changed` does not perform the
//! write. Post hooks observe a copy, their return values do not block dispatch,
//! and modifying that copy cannot change a broadcast that already happened.
//! Do not use a Post hook as proof that the engine delivered an event to clients.
//!
//! # Register in `on_load`
//!
//! [`register_event!`](crate::register_event!) defaults to `post`. As with
//! `#[game_event_handler]`, the second [`GameEventInfo`] parameter is optional.
//! See the [plugin example](crate#register-handlers-in-on_load).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! fn on_round(event: RoundStartEvent) {
//!     info!("Round time limit: {}", event.timelimit);
//! }
//!
//! // Inside on_load
//! register_event!(RoundStartEvent, on_round);
//! ```
//!
//! Dropping a hook handle does not unregister it. Plugin unload removes its hooks
//! automatically; use [`EventHook::unregister`] to stop earlier.
//!
//! # Create an event
//!
//! [`EventSpec::create`] and [`OwnedEvent::create`] allocate an engine event whose
//! name must already be defined. `force = true` allows creation without listeners;
//! it does not define a new event type. Set fields through `event()`, then consume
//! the owner with `fire()` or `cancel()`. Dropping an unfired owner frees it.
//!
//! ```no_run
//! use source2rust_cs2::events::{EventSpec, RoundStartEvent};
//!
//! let event = RoundStartEvent::create(true);
//! event.event().set_int("timelimit", 120);
//! // Cancel this illustrative event instead of announcing a round that never started.
//! event.cancel();
//! ```
//!
//! Firing an event announces data; it does not itself start a round, kill a player,
//! or apply the underlying gameplay operation.
//!
//! # Lifetimes and errors
//!
//! Use engine events on the game thread. Borrowed [`GameEvent`] and [`GameEventInfo`]
//! cannot outlive the callback. Snapshot strings and numbers can be retained, but
//! pointer fields must not be treated as owned data. Engine failures panic in these
//! SDK wrappers; callback boundaries catch and log those panics.
//!
//! # Definition sources
//!
//! Typed events and field descriptions are generated from Valve's
//! [core.gameevents](https://github.com/SteamTracking/GameTracking-CS2/blob/master/game/core/pak01_dir/resource/core.gameevents),
//! [game.gameevents](https://github.com/SteamTracking/GameTracking-CS2/blob/master/game/csgo/pak01_dir/resource/game.gameevents)
//! and [mod.gameevents](https://github.com/SteamTracking/GameTracking-CS2/blob/master/game/csgo/pak01_dir/resource/mod.gameevents).
//! These files also contain client-only and legacy events. A generated type alone
//! does not guarantee server-side emission. Descriptions retain documented units;
//! fields without source descriptions do not acquire guessed units or enum values.
//! Numeric engine fields remain numeric, while player/entity fields resolve to the
//! wrappers shown on each event's page. The linked upstream files may be newer than
//! the snapshot used by this SDK revision.

use crate::{
    CCSPlayerController,
    schema::wrappers::{CBaseEntity, CCSPlayerPawn},
};
#[doc(hidden)]
pub use source2rust_sdk::events::EventHandler;
pub use source2rust_sdk::events::{
    Action, AsEventKey, EventHook, EventKey, EventSpec, HookMode, IntoAction, TypedGameEvent, TypedGameEventInfo, TypedOwnedEvent,
    load_events_from_file,
};
/// A borrowed live event with CS2 player-controller helpers.
pub type GameEvent<'a> = source2rust_sdk::events::TypedGameEvent<'a, CCSPlayerController>;
/// Callback context for accessing the event and controlling its broadcast.
pub type GameEventInfo<'a> = source2rust_sdk::events::TypedGameEventInfo<'a, CCSPlayerController>;
/// An engine event owned by this plugin until fired, canceled or dropped.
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
