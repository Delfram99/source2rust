//! Background async work using Tokio. Start tasks from a plugin callback.
//! The executor starts on first use; plugin unload cancels pending async work
//! and waits for running blocking work before releasing the plugin library.
//!
//! | API | Purpose |
//! | --- | --- |
//! | [`run`] | Spawn an async operation owned by the current plugin |
//! | [`run_blocking`] | Run blocking work; unload waits for running calls |
//! | [`sleep`] | Await a Tokio clock delay, independent of game time |
//! | [`timeout`] | Limit how long a yielding future may take |
//! | [`JoinHandle`] | Await a task result or request cancellation |
//! | [`JoinError`] | Inspect task cancellation or panic |
//!
//! Tokio types and time helpers link to their original reference documentation.
//! Construct `sleep` and `timeout` inside a running async task, not directly in a
//! game callback: they require Tokio's timer context.
//!
//! # Background I/O and game-thread work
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
//! # Unload, cancellation and blocking work
//!
//! Futures and their results must be `Send + 'static`. Copy the data needed by
//! the request before starting it; access game objects inside a game callback.
//! Keep timeouts on external requests. Blocking work cannot be forcibly cancelled.
//! Signal long-running blocking work to stop in `on_unload`; the runtime joins it
//! after that callback returns. Async code must yield instead of blocking its worker.
//! Never block waiting for a game callback: unload must be able to join the worker.
//!
//! # Timeouts and explicit cancellation
//!
//! A timeout drops the future it is polling. If that future is a `JoinHandle`,
//! dropping the handle only detaches the spawned task; abort the task explicitly
//! when that is the intended behavior. Already running blocking work still cannot
//! be forcibly stopped by `abort`.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//! use std::time::Duration;
//!
//! tasks::run(async {
//!     let result = tasks::timeout(Duration::from_secs(2), async {
//!         // Replace this with an asynchronous operation that yields while waiting.
//!         tasks::sleep(Duration::from_millis(50)).await;
//!         42
//!     }).await;
//!     engine::next_frame_async(move || {
//!         match result {
//!             Ok(value) => info!("Operation returned {value}"),
//!             Err(_) => warn!("Operation timed out"),
//!         }
//!     }).await;
//! });
//! ```
//!
//! # Blocking work with an owned result
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//! use std::path::PathBuf;
//!
//! fn read_cache(path: PathBuf) {
//!     let read = tasks::run_blocking(move || std::fs::read(path));
//!     tasks::run(async move {
//!         let report = match read.await {
//!             Ok(Ok(bytes)) => format!("Loaded {} bytes", bytes.len()),
//!             Ok(Err(error)) => format!("Read failed: {error}"),
//!             Err(error) => format!("Background task failed: {error}"),
//!         };
//!         engine::next_frame_async(move || info!("{report}")).await;
//!     });
//! }
//! ```

#[doc(no_inline)]
pub use source2rust_runtime::tasks::{JoinError, JoinHandle, sleep, timeout};
pub use source2rust_runtime::tasks::{run, run_blocking};
