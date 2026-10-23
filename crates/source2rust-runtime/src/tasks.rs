use std::any::Any;
use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::thread::{self, ThreadId};

use futures_util::FutureExt;
use source2rust_host::ApiError;
use tokio::runtime::{Builder, Handle, Runtime};
use tokio::sync::oneshot;
#[doc(no_inline)]
pub use tokio::task::{JoinError, JoinHandle};
#[doc(no_inline)]
pub use tokio::time::{sleep, timeout};

type Callback = Box<dyn FnOnce() + Send>;
type Register = fn() -> Result<(), ApiError>;

struct State {
    game_thread: Option<ThreadId>,
    register: Option<Register>,
    runtime: Option<Runtime>,
    stopping: bool,
    queues: [Vec<Callback>; 2],
    spare_queues: [Vec<Callback>; 2],
    dispatching: [bool; 2],
}

static STATE: Mutex<State> = Mutex::new(State {
    game_thread: None,
    register: None,
    runtime: None,
    stopping: false,
    queues: [Vec::new(), Vec::new()],
    spare_queues: [Vec::new(), Vec::new()],
    dispatching: [false; 2],
});
static PENDING: [AtomicBool; 2] = [const { AtomicBool::new(false) }; 2];

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[doc(hidden)]
pub fn initialize(register: Register) {
    let mut state = state();
    assert!(state.game_thread.is_none(), "Task runtime is already initialized");
    state.game_thread = Some(thread::current().id());
    state.register = Some(register);
    state.stopping = false;
}

fn runtime(state: &mut State) -> &Runtime {
    assert!(!state.stopping && state.game_thread.is_some(), "Task runtime is not available");
    if state.runtime.is_none() {
        assert_eq!(
            state.game_thread,
            Some(thread::current().id()),
            "Start tasks from a plugin callback first"
        );
        let runtime = Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("s2r-async")
            .enable_all()
            .build()
            .expect("Cannot start the task runtime");
        source2rust_host::expect_api(state.register.expect("initialized task runtime")(), "tasks::register");
        state.runtime = Some(runtime);
    }
    state.runtime.as_ref().expect("started task runtime")
}

fn runtime_handle() -> Handle {
    runtime(&mut state()).handle().clone()
}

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
    runtime_handle().spawn(async move {
        match AssertUnwindSafe(future).catch_unwind().await {
            Ok(value) => value,
            Err(payload) => {
                report_panic(payload.as_ref());
                resume_unwind(payload)
            }
        }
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
    runtime_handle().spawn_blocking(move || match catch_unwind(AssertUnwindSafe(callback)) {
        Ok(value) => value,
        Err(payload) => {
            report_panic(payload.as_ref());
            resume_unwind(payload)
        }
    })
}

fn enqueue(world_update: bool, callback: Callback) {
    let index = usize::from(world_update);
    let mut state = state();
    runtime(&mut state);
    state.queues[index].push(callback);
    PENDING[index].store(true, Ordering::Release);
}

/// Queues a Send closure and awaits its result on a game frame or pre-world update.
///
/// After the closure, the task resumes on its executor. Prefer the SDK engine helpers.
pub async fn on_game_thread<F, T>(world_update: bool, callback: F) -> T
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let (sender, receiver) = oneshot::channel();
    let callback = move || {
        if !sender.is_closed() {
            let _ = sender.send(catch_unwind(AssertUnwindSafe(callback)));
        }
    };
    let on_game_thread = state().game_thread == Some(thread::current().id());
    if on_game_thread {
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
        enqueue(world_update, Box::new(callback));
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
    let (sender, receiver) = oneshot::channel();
    let callback = move || {
        if !sender.is_closed() {
            let _ = sender.send(catch_unwind(AssertUnwindSafe(callback)));
        }
    };
    let on_main_thread = state().game_thread == Some(thread::current().id());
    let result = if on_main_thread {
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

fn report_panic(payload: &(dyn Any + Send)) {
    let message = format!("Background task panicked: {}", source2rust_host::panic_message(payload));
    let mut state = state();
    if state.stopping {
        eprintln!("[Source2Rust][ERROR] {message}");
        return;
    }
    state.queues[1].push(Box::new(move || {
        let _ = source2rust_host::log(source2rust_abi::LOG_ERROR, &message);
    }));
    PENDING[1].store(true, Ordering::Release);
}

#[doc(hidden)]
pub fn dispatch(world_update: bool) {
    let index = usize::from(world_update);
    if !PENDING[index].load(Ordering::Acquire) {
        return;
    }
    let mut callbacks = {
        let mut state = state();
        assert_eq!(
            state.game_thread,
            Some(thread::current().id()),
            "Game callbacks require the game thread"
        );
        if state.dispatching[index] {
            return;
        }
        state.dispatching[index] = true;
        PENDING[index].store(false, Ordering::Release);
        let spare = std::mem::take(&mut state.spare_queues[index]);
        std::mem::replace(&mut state.queues[index], spare)
    };
    for callback in callbacks.drain(..) {
        crate::panic_guard::catch_or_ignore("async game callback", callback);
    }
    let mut state = state();
    state.spare_queues[index] = callbacks;
    state.dispatching[index] = false;
}

#[doc(hidden)]
pub fn shutdown() {
    let runtime = {
        let mut state = state();
        if state.game_thread.is_none() {
            return;
        }
        assert_eq!(state.game_thread, Some(thread::current().id()), "Stop tasks on the game thread");
        state.stopping = true;
        state.runtime.take()
    };
    // Dropping the runtime joins its workers, including any running blocking work.
    drop(runtime);
    let queues = {
        let mut state = state();
        state.game_thread = None;
        state.register = None;
        for pending in &PENDING {
            pending.store(false, Ordering::Release);
        }
        state.spare_queues = [Vec::new(), Vec::new()];
        std::mem::take(&mut state.queues)
    };
    for callback in queues.into_iter().flatten() {
        crate::panic_guard::catch_or_ignore("async callback cleanup", || drop(callback));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn dispatch_reuses_buffers_and_defers_callbacks_added_during_dispatch() {
        initialize(|| Ok(()));
        let calls = Arc::new(AtomicUsize::new(0));
        let nested_calls = calls.clone();
        enqueue(
            false,
            Box::new(move || {
                nested_calls.fetch_add(1, Ordering::Relaxed);
                enqueue(
                    false,
                    Box::new(move || {
                        nested_calls.fetch_add(1, Ordering::Relaxed);
                    }),
                );
                dispatch(false);
            }),
        );
        dispatch(false);
        assert_eq!(calls.load(Ordering::Relaxed), 1);
        assert!(PENDING[0].load(Ordering::Acquire));
        dispatch(false);
        assert_eq!(calls.load(Ordering::Relaxed), 2);

        let buffers = {
            let state = state();
            [state.queues[0].as_ptr(), state.spare_queues[0].as_ptr()]
        };
        for _ in 0..8 {
            enqueue(false, Box::new(|| {}));
            dispatch(false);
            let state = state();
            assert!(buffers.contains(&state.queues[0].as_ptr()));
            assert!(buffers.contains(&state.spare_queues[0].as_ptr()));
            assert!(!PENDING[0].load(Ordering::Acquire));
        }
        shutdown();
        let state = state();
        assert_eq!(state.queues[0].capacity(), 0);
        assert_eq!(state.spare_queues[0].capacity(), 0);
    }
}
