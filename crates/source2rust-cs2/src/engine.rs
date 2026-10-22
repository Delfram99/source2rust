//! Shared engine operations and CS2 game rules, particles and sound events.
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

#[track_caller]
pub fn get_game_rules_proxy() -> Option<CCSGameRulesProxy> {
    CCSGameRulesProxy::from_handle(expect_api(host::get_game_rules_proxy(), "engine::get_game_rules_proxy"))
}

#[track_caller]
pub fn get_game_rules() -> Option<CCSGameRules> {
    expect_api(host::get_game_rules(), "engine::get_game_rules")
        .map(|handle| CCSGameRules::new(SchemaObject::from_entity(handle).follow(c"CCSGameRulesProxy", c"m_pGameRules")))
}

#[track_caller]
pub fn get_game_team_manager(team: i32) -> Option<CCSTeam> {
    CCSTeam::from_handle(expect_api(host::get_game_team_manager(team), "engine::get_game_team_manager"))
}

#[track_caller]
pub fn get_game_team_score(team: i32) -> i32 {
    expect_api(host::get_game_team_score(team), "engine::get_game_team_score")
}

#[track_caller]
pub fn get_game_player_count(team: i32) -> i32 {
    expect_api(host::get_game_player_count(team), "engine::get_game_player_count")
}

#[track_caller]
pub fn get_game_total_rounds_played() -> i32 {
    expect_api(host::get_game_total_rounds_played(), "engine::get_game_total_rounds_played")
}

#[track_caller]
pub fn terminate_round(delay: f32, reason: i32) {
    expect_api(host::terminate_round(delay, reason), "engine::terminate_round");
}

#[track_caller]
pub fn emit_sound(entity: &CBaseEntity, sound: &str, pitch: i32, volume: f32, delay: f32) {
    expect_api(host::emit_sound(entity.schema(), sound, pitch, volume, delay), "engine::emit_sound");
}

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

#[track_caller]
pub fn get_follow_cs2_guidelines() -> bool {
    expect_api(host::get_follow_cs2_guidelines(), "engine::get_follow_cs2_guidelines")
}
