//! Engine scheduling and resources, plus CS2 game rules, sound and particles.
//!
//! Shared time, map, resource and scheduling functions are re-exported from
//! [`source2rust_sdk::engine`]. CS2-specific operations below require an active map
//! and the game thread.
//!
//! # Read match state
//!
//! ```no_run
//! use source2rust_cs2::{engine, info};
//!
//! fn report_match() {
//!     if engine::get_game_rules().is_some() {
//!         info!("Map {}: {} rounds played", engine::get_current_map(), engine::get_game_total_rounds_played());
//!     }
//! }
//! ```
//!
//! Game-rules and team wrappers refer to map-owned objects; do not retain them across
//! map changes. `None` means the requested object could not be resolved.
//!
//! # Effects and round control
//!
//! Prefer [`crate::builders::Sound`] and [`crate::builders::Particle`] for readable
//! effect configuration. Sound names are engine sound-event names, not arbitrary
//! file paths. Particle resources must be available and precached for clients.
//!
//! [`terminate_round`] invokes the engine operation. Firing a `round_end` event by
//! itself only announces an event and does not perform that operation.

use crate::{
    CCSPlayerController, expect_api,
    players::Player,
    schema::{
        SchemaObject,
        wrappers::{CBaseEntity, CCSGameRules, CCSGameRulesProxy, CCSTeam},
    },
};
use source2rust_host::engine as host;
pub use source2rust_sdk::engine::*;

/// Resolves the current map's CS2 game-rules proxy entity.
#[track_caller]
pub fn get_game_rules_proxy() -> Option<CCSGameRulesProxy> {
    CCSGameRulesProxy::from_handle(expect_api(host::get_game_rules_proxy(), "engine::get_game_rules_proxy"))
}

/// Resolves the current map's CS2 game-rules object through its proxy.
#[track_caller]
pub fn get_game_rules() -> Option<CCSGameRules> {
    expect_api(host::get_game_rules(), "engine::get_game_rules")
        .map(|handle| CCSGameRules::new(SchemaObject::from_entity(handle).follow(c"CCSGameRulesProxy", c"m_pGameRules")))
}

/// Resolves the team manager for an engine team number.
#[track_caller]
pub fn get_game_team_manager(team: i32) -> Option<CCSTeam> {
    CCSTeam::from_handle(expect_api(host::get_game_team_manager(team), "engine::get_game_team_manager"))
}

/// Reads the team score using an engine team number (T = 2, CT = 3).
#[track_caller]
pub fn get_game_team_score(team: i32) -> i32 {
    expect_api(host::get_game_team_score(team), "engine::get_game_team_score")
}

/// Returns the engine's player count for the requested team.
#[track_caller]
pub fn get_game_player_count(team: i32) -> i32 {
    expect_api(host::get_game_player_count(team), "engine::get_game_player_count")
}

/// Returns the match's total rounds played.
#[track_caller]
pub fn get_game_total_rounds_played() -> i32 {
    expect_api(host::get_game_total_rounds_played(), "engine::get_game_total_rounds_played")
}

/// Requests round termination after `delay` seconds with an engine round-end reason code.
#[track_caller]
pub fn terminate_round(delay: f32, reason: i32) {
    expect_api(host::terminate_round(delay, reason), "engine::terminate_round");
}

/// Emits a named sound event from an entity; pitch 100 and volume 1.0 are defaults, delay is seconds.
#[track_caller]
pub fn emit_sound(entity: &CBaseEntity, sound: &str, pitch: i32, volume: f32, delay: f32) {
    expect_api(host::emit_sound(entity.schema(), sound, pitch, volume, delay), "engine::emit_sound");
}

/// Dispatches the configured particle from the entity to its selected recipients.
#[track_caller]
pub fn dispatch_particle(entity: &CBaseEntity, particle: &crate::builders::Particle<'_>) {
    expect_api(
        host::dispatch_particle(
            entity.schema(),
            particle.name,
            particle.attachment.0 as i32,
            particle.attachment_point,
            particle.attachment_name,
            particle.recipients,
        ),
        "engine::dispatch_particle",
    );
}

/// Stops the named sound event on an entity.
#[track_caller]
pub fn stop_sound(entity: &CBaseEntity, sound: &str) {
    expect_api(host::stop_sound(entity.schema(), sound), "engine::stop_sound");
}

/// Emits a sound event for one player. `sound_time` is an absolute game time (0 means now).
#[track_caller]
pub fn emit_sound_to_client(
    player: &CCSPlayerController,
    sound: &str,
    volume: f32,
    flags: i32,
    pitch: i32,
    origin: [f32; 3],
    sound_time: f32,
) {
    let slot = expect_api(player.checked_slot(), "engine::emit_sound_to_client");
    expect_api(
        host::emit_sound_to_client(slot, sound, volume, flags, pitch, origin, sound_time),
        "engine::emit_sound_to_client",
    );
}

/// Returns the framework's configured CS2-guidelines policy.
#[track_caller]
pub fn get_follow_cs2_guidelines() -> bool {
    expect_api(host::get_follow_cs2_guidelines(), "engine::get_follow_cs2_guidelines")
}
