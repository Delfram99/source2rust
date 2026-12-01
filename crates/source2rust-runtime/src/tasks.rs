mod scheduler;

use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::thread;

use futures_util::FutureExt;
use tokio::sync::oneshot;

#[doc(hidden)]
pub use scheduler::{dispatch, initialize, shutdown};
#[doc(no_inline)]
pub use tokio::task::{JoinError, JoinHandle};
#[doc(no_inline)]
pub use tokio::time::{sleep, timeout};

/// Starts a Send future on the plugin's async executor.
///
/// Initialize from a plugin callback. The returned Tokio handle can be awaited or
/// aborted; dropping it alone does not cancel the task. Unload cancels pending async
/// work. Engine access must go through a game-thread callback.
pub fn run<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    scheduler::runtime_handle().spawn(async move {
        let result = AssertUnwindSafe(future).catch_unwind().await;
        finish_task(result)
    })
}

/// Runs blocking work on Tokio's blocking pool.
///
/// Running work cannot be forcibly canceled: plugin unload waits for it. Use bounded
/// operations and cooperative shutdown; never block waiting for a game callback.
pub fn run_blocking<F, T>(callback: F) -> JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    scheduler::runtime_handle().spawn_blocking(move || {
        let result = catch_unwind(AssertUnwindSafe(callback));
        finish_task(result)
    })
}

/// Queues a Send closure and awaits its result on a game frame or pre-world update.
///
/// After the closure, the task resumes on its executor. Prefer the SDK engine helpers.
pub async fn on_game_thread<F, T>(world_update: bool, callback: F) -> T
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let (callback, receiver) = callback_channel(callback);

    if scheduler::is_game_thread() {
        // Use the same phase queue as the synchronous SDK helpers. The runtime's
        // listener can still run later in this frame, so enqueueing there would
        // make next_frame_async execute before the next frame actually starts.
        let result = if world_update {
            source2rust_host::engine::next_world_update(callback)
        } else {
            source2rust_host::engine::next_frame(callback)
        };
        source2rust_host::expect_api(result, "tasks::on_game_thread");
    } else {
        scheduler::enqueue(world_update, Box::new(callback));
    }

    match receiver.await.expect("Game callback was cancelled during plugin unload") {
        Ok(value) => value,
        Err(payload) => resume_unwind(payload),
    }
}

/// Awaits a game-thread callback scheduled for an absolute tick.
/// Background callers first register through the pre-world queue. The request
/// belongs to the map active at registration; map end cancels pending tick work.
pub async fn on_tick<F, T>(tick: i32, callback: F) -> T
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let (callback, receiver) = callback_channel(callback);

    let result = if scheduler::is_game_thread() {
        source2rust_host::engine::run_on_tick(tick, callback)
    } else {
        on_game_thread(true, move || source2rust_host::engine::run_on_tick(tick, callback)).await
    };
    source2rust_host::expect_api(result, "tasks::on_tick");

    match receiver.await.expect("Tick callback was cancelled by map end or plugin unload") {
        Ok(value) => value,
        Err(payload) => resume_unwind(payload),
    }
}

fn finish_task<T>(result: thread::Result<T>) -> T {
    match result {
        Ok(value) => value,
        Err(payload) => {
            scheduler::report_panic(payload.as_ref());
            resume_unwind(payload)
        }
    }
}

fn callback_channel<T: Send>(callback: impl FnOnce() -> T + Send) -> (impl FnOnce() + Send, oneshot::Receiver<thread::Result<T>>) {
    let (sender, receiver) = oneshot::channel();
    let invoke = move || {
        if !sender.is_closed() {
            let _ = sender.send(catch_unwind(AssertUnwindSafe(callback)));
        }
    };

    (invoke, receiver)
}
