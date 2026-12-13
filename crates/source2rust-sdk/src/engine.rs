//! Engine state, resources and deferred tasks.
//!
//! # Resources and scheduling
//!
//! Register resources from `on_load` or a helper called by it:
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! fn on_load(_hot_reload: bool) -> bool {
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
//! [`next_frame`] and [`next_world_update`] tasks run once and survive map changes.
//! Each phase queue runs pending tasks in FIFO order; nested tasks wait for its next pass.
//! [`run_on_tick`] uses absolute map ticks and cancels pending work at map end.
//! Plugin unload cancels its pending tasks in all queues.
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

pub use source2rust_host::engine::{Factory, InterfaceMatch};

/// Copies the current map name.
#[track_caller]
pub fn get_current_map() -> String {
    expect_api(host::get_current_map(), "engine::get_current_map")
}

/// Primary Workshop addon of the current map session, when its ID is numeric.
/// Additional search paths mounted by plugins do not affect this value.
#[track_caller]
pub fn current_map_workshop_id() -> Option<std::num::NonZeroU64> {
    expect_api(host::current_map_workshop_id(), "engine::current_map_workshop_id")
}

/// Queues a reload of the current stock, official addon or Workshop map on the game thread.
/// Success means the engine command was queued. The map change completes asynchronously.
pub fn reload_current_map() -> Result<(), crate::ApiError> {
    host::reload_current_map()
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

/// Elapsed game time used by timers. Excludes pauses, server hibernation and map loading.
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

/// Queues a callback for an absolute, nonnegative [`get_game_tick_count`] value.
///
/// Runs on the first game-frame scheduler pass at or after `tick`, never inline.
/// Equal deadlines preserve registration order. Work added during dispatch waits
/// for another pass, including already elapsed deadlines. Hibernation pauses it.
/// Map end and plugin unload cancel pending callbacks and drop their captures.
/// Registration requires the game thread; use [`run_on_tick_async`] from background tasks.
///
/// ```no_run
/// use source2rust_sdk::prelude::*;
/// let tick = engine::get_game_tick_count() + 5;
/// engine::run_on_tick(tick, || info!("Five ticks later"));
/// ```
#[track_caller]
pub fn run_on_tick(tick: i32, callback: impl FnOnce() + 'static) {
    expect_api(host::run_on_tick(tick, callback), "engine::run_on_tick");
}

/// Schedules an absolute-tick callback and awaits its result.
///
/// Uses [`run_on_tick`]'s ordering and cancellation rules. Background callers first
/// register on a pre-world update, in the map active at registration. A deadline
/// already passed at registration runs on the next scheduler pass.
/// Dropping this future skips the callback if it has not started yet.
///
/// # Panics
/// A negative tick, registration failure, cancellation by map end/unload, or a
/// callback panic is propagated to the awaiting task, as with [`next_frame_async`].
///
/// ```no_run
/// use source2rust_sdk::prelude::*;
/// let tick = engine::get_game_tick_count() + 5;
/// tasks::run(async move {
///     let executed_at = engine::run_on_tick_async(tick, engine::get_game_tick_count).await;
///     // The async task resumes on its executor; executed_at is an owned value.
/// });
/// ```
pub async fn run_on_tick_async<T: Send + 'static>(tick: i32, callback: impl FnOnce() -> T + Send + 'static) -> T {
    source2rust_runtime::tasks::on_tick(tick, callback).await
}

/// Copies the configured server language used for default translations.
#[track_caller]
pub fn get_server_language() -> String {
    expect_api(host::get_server_language(), "engine::get_server_language")
}
