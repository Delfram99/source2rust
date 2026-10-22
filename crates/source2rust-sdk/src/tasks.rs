//! Background async work using Tokio. Start tasks from a plugin callback.
//! The executor starts on first use; plugin unload cancels pending async work
//! and waits for running blocking work before releasing the plugin library.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//! use std::time::Duration;
//!
//! tasks::run(async {
//!     // Await an HTTP/database client here, without blocking the game thread.
//!     tasks::sleep(Duration::from_secs(1)).await;
//!     let map = engine::next_frame_async(|| engine::get_current_map()).await;
//!     engine::next_world_update_async(move || info!("Current map: {map}")).await;
//! });
//! ```
//!
//! Futures and their results must be `Send + 'static`. Copy the data needed by
//! the request before starting it; access game objects inside a game callback.
//! Keep timeouts on external requests. Blocking work cannot be forcibly cancelled.
//! Signal long-running blocking work to stop in `on_unload`; the runtime joins it
//! after that callback returns. Async code must yield instead of blocking its worker.
//! Never block waiting for a game callback: unload must be able to join the worker.

pub use source2rust_runtime::tasks::{JoinError, JoinHandle, run, run_blocking, sleep, timeout};
