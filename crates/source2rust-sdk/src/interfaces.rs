//! Share services between a core plugin and its modules.
//!
//! # Define a shared contract
//!
//! Put the contract in an ordinary Rust library crate used by both plugins.
//! It is compiled into each plugin; no shared DLL or runtime is required.
//!
//! ```
//! use source2rust_sdk::plugin_interface;
//!
//! #[plugin_interface(name = "training:score", version = 1)]
//! pub trait ScoreApi {
//!     fn points(&self, steam_id: u64) -> i32;
//!     fn add_points(&self, steam_id: u64, amount: i32);
//!     fn label(&self, steam_id: u64) -> String;
//! }
//! ```
//!
//! # Register the provider
//!
//! In the core plugin, implement `ScoreApi` on a service and call
//! `ScoreApiRegistrar::register(service)` from `on_load`. The host owns the
//! service and drops it before unloading the plugin. Use `Cell`/`RefCell` for
//! mutable state; methods take `&self` so nested interface calls cannot create
//! aliased mutable references.
//!
//! # Resolve from a consumer
//!
//! In a module, add `dependencies: ["Training Core"],` to `plugin!` (the provider's
//! exact plugin name). Then obtain `ScoreApiClient::get().expect("Score API")`
//! in `on_load` and cache it. Call `api.add_points(steam_id, 10)` normally, with
//! the `ScoreApi` trait in scope. Providers load first; consumers unload first.
//! Missing, failed or cyclic dependencies prevent the affected modules loading.
//!
//! For an optional service, omit the dependency and resolve it in
//! `#[listener(OnAllPluginsLoaded)]` during initial server startup. That notification
//! is not replayed for a plugin loaded later; optional integrations must also handle
//! a missing provider and resolve again at an appropriate lifecycle point.
//! `get()` returns `None` if the provider is missing or its version/contract does not
//! match. A cached client does not automatically reconnect to a reloaded provider.
//! Calls through a stale client panic instead of dereferencing unloaded code;
//! generated plugin callback boundaries catch and log the panic.
//!
//! # Provider and consumer example
//!
//! The three parts below belong in the shared contract crate, provider plugin and
//! consumer plugin respectively. They are shown together so the whole contract is
//! type-checked. Call `load_provider` and `load_consumer` from their plugins' `on_load`
//! callbacks, and declare the provider as a dependency in the consumer's `plugin!`.
//!
//! ```no_run
//! use source2rust_sdk::plugin_interface;
//! use std::{cell::RefCell, collections::HashMap};
//!
//! // Shared contract crate, depended on by both plugins.
//! #[plugin_interface(name = "training:score", version = 1)]
//! pub trait ScoreApi {
//!     fn points(&self, steam_id: u64) -> i32;
//!     fn add_points(&self, steam_id: u64, amount: i32);
//! }
//!
//! // Provider plugin.
//! #[derive(Default)]
//! struct Scores(RefCell<HashMap<u64, i32>>);
//!
//! impl ScoreApi for Scores {
//!     fn points(&self, steam_id: u64) -> i32 {
//!         self.0.borrow().get(&steam_id).copied().unwrap_or(0)
//!     }
//!     fn add_points(&self, steam_id: u64, amount: i32) {
//!         let mut scores = self.0.borrow_mut();
//!         let points = scores.entry(steam_id).or_default();
//!         *points = points.saturating_add(amount);
//!     }
//! }
//!
//! fn load_provider() {
//!     ScoreApiRegistrar::register(Scores::default());
//! }
//!
//! // Consumer plugin: keep the client in game-thread plugin state.
//! fn load_consumer() -> ScoreApiClient {
//!     ScoreApiClient::get().expect("Training Core must load first")
//! }
//!
//! fn award_points(api: &ScoreApiClient, steam_id: u64) -> i32 {
//!     api.add_points(steam_id, 10);
//!     api.points(steam_id)
//! }
//! ```
//!
//! Release `RefCell` borrows before calling another plugin that might call back
//! into this provider. Nested calls are synchronous; an overlapping mutable borrow
//! would panic. The registrar takes ownership of the service; the client is only
//! a checked reference to that registration.
//!
//! # Values and versioning
//!
//! Supported values: integers through 64 bits, usize/isize, f32/f64 and bool.
//! Arguments additionally accept `&str` and `&[u8]`; results accept `()`,
//! `String` and `Vec<u8>`.
//! Pass entity handles or Steam IDs instead of Rust entity wrapper objects.
//! Inputs are borrowed only for the synchronous call. Returned strings/bytes
//! are copied into the consumer's allocation and freed by that same DLL.
//! Increment the interface version when changing its contract. Versions match
//! exactly; the generated wire signature also detects accidental mismatches.
//!
//! # Thread and unload safety
//!
//! Interface calls run on the game thread, with the provider as active owner
//! for timers, listeners and other resources it creates. Clients are not Send
//! or Sync; background jobs must return through `engine::next_frame_async`.
//!
//! # Manual ABI contracts
//!
//! Advanced manual contracts can use `register_raw`, `find` and
//! `InterfaceHandle::invoke`. Registration/invocation are unsafe: define the
//! same `repr(C)` arguments/output and contract string on both sides, catch
//! callback panics, and release provider allocations in the provider DLL.
//! Never pass Rust trait objects, `String`, `Vec` or Rust references as ABI data.

pub use source2rust_host::interfaces::{InterfaceHandle, find, register_raw};
