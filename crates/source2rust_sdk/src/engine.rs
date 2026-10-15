//! Engine state, resources, sounds and deferred tasks.
//!
//! Register resources from `on_load` or a helper called by it:
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! fn on_load() -> bool {
//!     precache_resources();
//!     true
//! }
//!
//! fn precache_resources() {
//!     engine::precache_resource("agents/models/ctm_sas/ctm_sas.vmdl");
//! }
//!
//! fn defer_work() {
//!     engine::next_frame(|| info!("Next frame"));
//!     engine::next_world_update(|| info!("Next world update"));
//! }
//! ```
//!
//! Deferred tasks run once and survive map changes. Plugin unload cancels its pending tasks.
//! Each queue runs all pending tasks in FIFO order; tasks added during dispatch wait for its next pass.

use crate::{
    CCSPlayerController, expect_api,
    schema::wrappers::{CBaseEntity, CCSGameRules, CCSGameRulesProxy, CCSTeam},
};
use source2rust_host::engine as host;
use std::{ffi::c_void, ptr::NonNull};

#[track_caller]
pub fn get_current_map() -> String {
    expect_api(host::get_current_map(), "engine::get_current_map")
}

#[track_caller]
pub fn is_map_valid(map: &str) -> bool {
    expect_api(host::is_map_valid(map), "engine::is_map_valid")
}

#[track_caller]
pub fn get_game_time() -> f32 {
    expect_api(host::get_game_time(), "engine::get_game_time")
}

#[track_caller]
pub fn get_game_tick_count() -> i32 {
    expect_api(host::get_game_tick_count(), "engine::get_game_tick_count")
}

#[track_caller]
pub fn get_game_frame_time() -> f32 {
    expect_api(host::get_game_frame_time(), "engine::get_game_frame_time")
}

#[track_caller]
pub fn get_max_clients() -> i32 {
    expect_api(host::get_max_clients(), "engine::get_max_clients")
}

#[track_caller]
pub fn get_engine_time() -> f64 {
    expect_api(host::get_engine_time(), "engine::get_engine_time")
}

#[track_caller]
pub fn get_game_directory() -> String {
    expect_api(host::get_game_directory(), "engine::get_game_directory")
}

#[track_caller]
pub fn is_server_paused() -> bool {
    expect_api(host::is_server_paused(), "engine::is_server_paused")
}

/// Registers a resource for each map until the plugin unloads.
/// Adds it immediately during `OnBuildGameSessionManifest`, otherwise at the next manifest build.
#[track_caller]
pub fn precache_resource(resource: &str) {
    expect_api(host::precache_resource(resource), "engine::precache_resource")
}

/// Checks resources added to this map's manifest or in the engine generic precache.
/// A registration waiting for the next manifest build is not precached yet.
/// This does not validate files or enumerate resources added by the map.
#[track_caller]
pub fn is_resource_precached(resource: &str) -> bool {
    expect_api(host::is_resource_precached(resource), "engine::is_resource_precached")
}

#[track_caller]
pub fn server_command(command: &str) {
    expect_api(host::server_command(command), "engine::server_command")
}

#[track_caller]
pub fn get_game_rules_proxy() -> Option<CCSGameRulesProxy> {
    CCSGameRulesProxy::from_handle(expect_api(host::get_game_rules_proxy(), "engine::get_game_rules_proxy"))
}

#[track_caller]
pub fn get_game_rules() -> Option<CCSGameRules> {
    expect_api(host::get_game_rules(), "engine::get_game_rules").map(CCSGameRules::new)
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
pub fn get_public_address(only_base: bool) -> String {
    expect_api(host::get_public_address(only_base), "engine::get_public_address")
}

#[track_caller]
pub fn get_local_address(only_base: bool) -> String {
    expect_api(host::get_local_address(only_base), "engine::get_local_address")
}

/// Looks up an interface in a loaded module such as `server` or `engine2`.
/// The pointer is opaque; calling a native interface requires a separate unsafe FFI layer.
#[track_caller]
pub fn query_interface(module: &str, name: &str) -> Option<NonNull<c_void>> {
    expect_api(host::query_interface(module, name), "engine::query_interface")
}

#[track_caller]
pub fn get_tick_interval() -> f64 {
    expect_api(host::get_tick_interval(), "engine::get_tick_interval")
}

/// Elapsed game time used by timers; map loading does not advance it.
#[track_caller]
pub fn get_ticked_time() -> f64 {
    expect_api(host::get_ticked_time(), "engine::get_ticked_time")
}

#[track_caller]
pub fn is_dedicated_server() -> bool {
    expect_api(host::is_dedicated_server(), "engine::is_dedicated_server")
}

/// Queues a callback for the next game frame. It does not run while the server is hibernating.
#[track_caller]
pub fn next_frame(callback: impl FnOnce() + 'static) {
    expect_api(host::next_frame(callback), "engine::next_frame");
}

/// Queues a callback for the next pre-world update, including while the server is hibernating.
#[track_caller]
pub fn next_world_update(callback: impl FnOnce() + 'static) {
    expect_api(host::next_world_update(callback), "engine::next_world_update");
}

/// Runs a callback on a game frame and awaits its result. Pauses during hibernation.
/// Use from `tasks::run`; the async task resumes on its executor after the callback.
pub async fn next_frame_async<T: Send + 'static>(callback: impl FnOnce() -> T + Send + 'static) -> T {
    source2rust_runtime::tasks::on_game_thread(false, callback).await
}

/// Runs a callback on a pre-world update and awaits its result, including during hibernation.
pub async fn next_world_update_async<T: Send + 'static>(callback: impl FnOnce() -> T + Send + 'static) -> T {
    source2rust_runtime::tasks::on_game_thread(true, callback).await
}

#[track_caller]
pub fn get_server_language() -> String {
    expect_api(host::get_server_language(), "engine::get_server_language")
}

#[track_caller]
pub fn get_follow_cs2_guidelines() -> bool {
    expect_api(host::get_follow_cs2_guidelines(), "engine::get_follow_cs2_guidelines")
}
