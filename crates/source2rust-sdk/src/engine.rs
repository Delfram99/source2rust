//! Engine state, resources and deferred tasks.
//!
//! # Resources and scheduling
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
//!     engine::precache_resource("models/example/model.vmdl");
//! }
//!
//! fn defer_work() {
//!     engine::next_frame(|| info!("Next frame"));
//!     engine::next_world_update(|| info!("Next world update"));
//! }
//! ```
//!
//! # Queue lifetime
//!
//! Deferred tasks run once and survive map changes. Plugin unload cancels its pending tasks.
//! Each queue runs all pending tasks in FIFO order; tasks added during dispatch wait for its next pass.
//!
//! # Returning from background work
//!
//! `next_frame` and `next_world_update` are for game-thread callers. From
//! [`crate::tasks::run`], use `next_frame_async` or `next_world_update_async`
//! and await the result. The closure runs on the game thread; the awaiting task
//! resumes on its background executor. See [`crate::tasks`] for a complete example.

use crate::expect_api;
use source2rust_host::engine as host;
use std::{ffi::c_void, ptr::NonNull};

/// Copies the current map name.
#[track_caller]
pub fn get_current_map() -> String {
    expect_api(host::get_current_map(), "engine::get_current_map")
}

/// Asks the engine whether this map can be loaded.
#[track_caller]
pub fn is_map_valid(map: &str) -> bool {
    expect_api(host::is_map_valid(map), "engine::is_map_valid")
}

/// Returns simulation time in seconds; this is not a wall-clock timestamp.
#[track_caller]
pub fn get_game_time() -> f32 {
    expect_api(host::get_game_time(), "engine::get_game_time")
}

/// Returns the current simulation tick count.
#[track_caller]
pub fn get_game_tick_count() -> i32 {
    expect_api(host::get_game_tick_count(), "engine::get_game_tick_count")
}

/// Returns the current simulation frame duration in seconds.
#[track_caller]
pub fn get_game_frame_time() -> f32 {
    expect_api(host::get_game_frame_time(), "engine::get_game_frame_time")
}

/// Returns the server's maximum client-slot count.
#[track_caller]
pub fn get_max_clients() -> i32 {
    expect_api(host::get_max_clients(), "engine::get_max_clients")
}

/// Returns the engine clock in seconds, distinct from simulation time.
#[track_caller]
pub fn get_engine_time() -> f64 {
    expect_api(host::get_engine_time(), "engine::get_engine_time")
}

/// Copies the filesystem path of the active game directory.
#[track_caller]
pub fn get_game_directory() -> String {
    expect_api(host::get_game_directory(), "engine::get_game_directory")
}

/// Whether the server simulation is currently paused.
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

/// Submits command text to the server console.
///
/// Do not concatenate untrusted input into command text.
#[track_caller]
pub fn server_command(command: &str) {
    expect_api(host::server_command(command), "engine::server_command")
}

/// Copies the server's public endpoint; `only_base` omits the port.
#[track_caller]
pub fn get_public_address(only_base: bool) -> String {
    expect_api(host::get_public_address(only_base), "engine::get_public_address")
}

/// Copies the local endpoint; `only_base` omits the port.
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

/// Returns the simulation tick interval in seconds.
#[track_caller]
pub fn get_tick_interval() -> f64 {
    expect_api(host::get_tick_interval(), "engine::get_tick_interval")
}

/// Elapsed game time used by timers; map loading does not advance it.
#[track_caller]
pub fn get_ticked_time() -> f64 {
    expect_api(host::get_ticked_time(), "engine::get_ticked_time")
}

/// Whether this is a dedicated server.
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

/// Copies the configured server language used for default translations.
#[track_caller]
pub fn get_server_language() -> String {
    expect_api(host::get_server_language(), "engine::get_server_language")
}
