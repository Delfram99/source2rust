//! Share services between a core plugin and its modules.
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
//! In the core plugin, implement `ScoreApi` on a service and call
//! `ScoreApiRegistrar::register(service)` from `on_load`. The host owns the
//! service and drops it before unloading the plugin. Use `Cell`/`RefCell` for
//! mutable state; methods take `&self` so nested interface calls cannot create
//! aliased mutable references.
//!
//! In a module, add `dependencies: ["Training Core"],` to `plugin!` (the provider's
//! exact plugin name). Then obtain `ScoreApiClient::get().expect("Score API")`
//! in `on_load` and cache it. Call `api.add_points(steam_id, 10)` normally, with
//! the `ScoreApi` trait in scope. Providers load first; consumers unload first.
//! Missing, failed or cyclic dependencies prevent the affected modules loading.
//!
//! For an optional service, omit the dependency and resolve it in
//! `#[listener(OnAllPluginsLoaded)]`. `get()` returns None if its version or
//! contract does not match. A call after provider removal fails at the current
//! plugin callback boundary instead of dereferencing unloaded code.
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
//! Interface calls run on the game thread, with the provider as active owner
//! for timers, listeners and other resources it creates. Clients are not Send
//! or Sync; background jobs must return through `engine::next_frame_async`.
//!
//! Advanced manual contracts can use `register_raw`, `find` and
//! `InterfaceHandle::invoke`. Registration/invocation are unsafe: define the
//! same `repr(C)` arguments/output and contract string on both sides, catch
//! callback panics, and release provider allocations in the provider DLL.
//! Never pass Rust trait objects, `String`, `Vec` or Rust references as ABI data.

pub use source2rust_host::interfaces::{InterfaceHandle, find, register_raw};
