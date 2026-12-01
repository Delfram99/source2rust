use std::any::Any;
use std::mem;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::thread::{self, ThreadId};

use source2rust_host::ApiError;
use tokio::runtime::{Builder, Handle, Runtime};

type Callback = Box<dyn FnOnce() + Send>;
type Register = fn() -> Result<(), ApiError>;

const PRE_WORLD_UPDATE: usize = 1;

struct PhaseQueue {
    pending: Vec<Callback>,
    spare: Vec<Callback>,
    dispatching: bool,
}

impl PhaseQueue {
    const fn new() -> Self {
        Self {
            pending: Vec::new(),
            spare: Vec::new(),
            dispatching: false,
        }
    }
}

struct State {
    game_thread: Option<ThreadId>,
    register: Option<Register>,
    runtime: Option<Runtime>,
    stopping: bool,
    queues: [PhaseQueue; 2],
}

impl State {
    fn runtime(&mut self) -> &Runtime {
        assert!(!self.stopping && self.game_thread.is_some(), "Task runtime is not available");

        self.runtime.get_or_insert_with(|| {
            assert_eq!(
                self.game_thread,
                Some(thread::current().id()),
                "Start tasks from a plugin callback first"
            );

            let runtime = Builder::new_multi_thread()
                .worker_threads(1)
                .thread_name("rs-async")
                .enable_all()
                .build()
                .expect("Cannot start the task runtime");

            let register = self.register.expect("initialized task runtime");
            source2rust_host::expect_api(register(), "tasks::register");
            runtime
        })
    }

    fn push_callback(&mut self, phase: usize, callback: Callback) {
        self.queues[phase].pending.push(callback);
        PENDING[phase].store(true, Ordering::Release);
    }
}

static STATE: Mutex<State> = Mutex::new(State {
    game_thread: None,
    register: None,
    runtime: None,
    stopping: false,
    queues: [const { PhaseQueue::new() }; 2],
});

// Empty phases can skip the scheduler lock on the game thread.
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

pub(super) fn runtime_handle() -> Handle {
    state().runtime().handle().clone()
}

pub(super) fn is_game_thread() -> bool {
    state().game_thread == Some(thread::current().id())
}

pub(super) fn enqueue(world_update: bool, callback: Callback) {
    let mut state = state();
    state.runtime();
    state.push_callback(usize::from(world_update), callback);
}

pub(super) fn report_panic(payload: &(dyn Any + Send)) {
    let message = format!("Background task panicked: {}", source2rust_host::panic_message(payload));
    let mut state = state();

    if state.stopping {
        eprintln!("[Source2Rust][ERROR] {message}");
        return;
    }

    state.push_callback(
        PRE_WORLD_UPDATE,
        Box::new(move || {
            let _ = source2rust_host::log(source2rust_abi::LOG_ERROR, &message);
        }),
    );
}

#[doc(hidden)]
pub fn dispatch(world_update: bool) {
    let phase = usize::from(world_update);
    if !PENDING[phase].load(Ordering::Acquire) {
        return;
    }

    let mut callbacks = {
        let mut state = state();
        assert_eq!(
            state.game_thread,
            Some(thread::current().id()),
            "Game callbacks require the game thread"
        );

        let queue = &mut state.queues[phase];
        if queue.dispatching {
            return;
        }

        queue.dispatching = true;
        PENDING[phase].store(false, Ordering::Release);
        mem::replace(&mut queue.pending, mem::take(&mut queue.spare))
    };

    for callback in callbacks.drain(..) {
        crate::panic_guard::catch_or_ignore("async game callback", callback);
    }

    let mut state = state();
    let queue = &mut state.queues[phase];
    queue.spare = callbacks;
    queue.dispatching = false;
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

        state.queues.each_mut().map(|queue| {
            queue.spare = Vec::new();
            mem::take(&mut queue.pending)
        })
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

        for world_update in [false, true] {
            check_phase_dispatch(world_update);
        }

        shutdown();
        let state = state();
        for queue in &state.queues {
            assert_eq!(queue.pending.capacity(), 0);
            assert_eq!(queue.spare.capacity(), 0);
        }
    }

    fn check_phase_dispatch(world_update: bool) {
        let phase = usize::from(world_update);
        let calls = Arc::new(AtomicUsize::new(0));
        let nested_calls = calls.clone();
        enqueue(
            world_update,
            Box::new(move || {
                nested_calls.fetch_add(1, Ordering::Relaxed);
                enqueue(
                    world_update,
                    Box::new(move || {
                        nested_calls.fetch_add(1, Ordering::Relaxed);
                    }),
                );
                dispatch(world_update);
            }),
        );

        dispatch(!world_update);
        assert_eq!(calls.load(Ordering::Relaxed), 0);

        dispatch(world_update);
        assert_eq!(calls.load(Ordering::Relaxed), 1);
        assert!(PENDING[phase].load(Ordering::Acquire));

        dispatch(world_update);
        assert_eq!(calls.load(Ordering::Relaxed), 2);

        let buffers = {
            let state = state();
            [state.queues[phase].pending.as_ptr(), state.queues[phase].spare.as_ptr()]
        };
        for _ in 0..8 {
            enqueue(world_update, Box::new(|| {}));
            dispatch(world_update);

            let state = state();
            assert!(buffers.contains(&state.queues[phase].pending.as_ptr()));
            assert!(buffers.contains(&state.queues[phase].spare.as_ptr()));
            assert!(!PENDING[phase].load(Ordering::Acquire));
        }
    }
}
