use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::c_void;

use source2rust_abi::S2REngineTaskFn;

use crate::plugins::{ActivePlugin, active_plugin};

struct Task {
    owner: usize,
    call: S2REngineTaskFn,
    data: *mut c_void,
    release: S2REngineTaskFn,
}

impl Drop for Task {
    fn drop(&mut self) {
        let _active = ActivePlugin::enter(self.owner);
        unsafe { (self.release)(self.data) };
    }
}

#[derive(Default)]
struct TaskQueue {
    pending: VecDeque<Task>,
    generation: u64,
    clearing: bool,
    running: bool,
}

thread_local! {
    static FRAME: RefCell<TaskQueue> = RefCell::default();
    static WORLD: RefCell<TaskQueue> = RefCell::default();
}

fn queue(world_update: bool) -> &'static std::thread::LocalKey<RefCell<TaskQueue>> {
    if world_update { &WORLD } else { &FRAME }
}

pub(crate) fn add(world_update: bool, call: S2REngineTaskFn, data: *mut c_void, release: S2REngineTaskFn) -> bool {
    let owner = active_plugin();
    if owner == 0 {
        return false;
    }
    queue(world_update).with_borrow_mut(|queue| {
        if queue.clearing {
            return false;
        }
        queue.pending.push_back(Task {
            owner,
            call,
            data,
            release,
        });
        true
    })
}

pub(crate) fn run(world_update: bool) {
    let queue = queue(world_update);
    let Some((count, generation)) = queue.with_borrow_mut(|queue| {
        if queue.clearing || queue.running || queue.pending.is_empty() {
            return None;
        }
        queue.running = true;
        Some((queue.pending.len(), queue.generation))
    }) else {
        return;
    };
    for _ in 0..count {
        let Some(task) = queue.with_borrow_mut(|queue| {
            if queue.generation != generation {
                return None;
            }
            queue.pending.pop_front()
        }) else {
            break;
        };
        let _active = ActivePlugin::enter(task.owner);
        unsafe { (task.call)(task.data) };
    }
    queue.with_borrow_mut(|queue| {
        queue.running = false;
    });
}

pub(crate) fn clear_plugin(owner: usize) {
    clear(Some(owner));
}

pub(crate) fn clear_all() {
    clear(None);
}

fn clear(owner: Option<usize>) {
    if FRAME.with_borrow(|queue| queue.clearing) {
        return;
    }
    for queue in [&FRAME, &WORLD] {
        queue.with_borrow_mut(|queue| {
            queue.clearing = true;
            if owner.is_none() {
                queue.generation = queue.generation.wrapping_add(1);
            }
        });
    }
    for queue in [&FRAME, &WORLD] {
        let mut tasks = queue.with_borrow_mut(|queue| std::mem::take(&mut queue.pending));
        tasks.retain_mut(|task| {
            if owner.is_some_and(|owner| task.owner != owner) {
                return true;
            }
            task.owner = 0;
            false
        });
        if owner.is_some() {
            queue.with_borrow_mut(|queue| queue.pending = tasks);
        }
    }
    FRAME.with_borrow_mut(|queue| queue.clearing = false);
    WORLD.with_borrow_mut(|queue| queue.clearing = false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    struct Payload {
        callback: Option<Box<dyn FnOnce()>>,
        released: Rc<Cell<usize>>,
        owner: usize,
    }

    unsafe extern "C" fn call(data: *mut c_void) {
        let payload = unsafe { &mut *data.cast::<Payload>() };
        assert_eq!(active_plugin(), payload.owner);
        payload.callback.take().unwrap()();
    }

    unsafe extern "C" fn release(data: *mut c_void) {
        let payload = unsafe { Box::from_raw(data.cast::<Payload>()) };
        assert_eq!(active_plugin(), if payload.callback.is_some() { 0 } else { payload.owner });
        payload.released.set(payload.released.get() + 1);
    }

    fn enqueue(world: bool, owner: usize, released: &Rc<Cell<usize>>, callback: impl FnOnce() + 'static) {
        let _active = ActivePlugin::enter(owner);
        let payload = Box::new(Payload {
            callback: Some(Box::new(callback)),
            released: released.clone(),
            owner,
        });
        assert!(add(world, call, Box::into_raw(payload).cast(), release));
    }

    #[test]
    fn callback_tasks_wait_for_the_next_dispatch_and_release_once() {
        clear_all();
        let released = Rc::new(Cell::new(0));
        let calls = Rc::new(Cell::new(0));
        let (nested_released, nested_calls) = (released.clone(), calls.clone());
        enqueue(false, 7, &released, move || {
            nested_calls.set(1);
            enqueue(false, 7, &nested_released, move || nested_calls.set(2));
            run(false);
        });
        run(false);
        assert_eq!((calls.get(), released.get()), (1, 1));
        assert_eq!(active_plugin(), 0);
        run(false);
        run(false);
        assert_eq!((calls.get(), released.get()), (2, 2));
    }

    #[test]
    fn unloading_one_plugin_cancels_its_tasks_in_both_queues() {
        clear_all();
        let released = Rc::new(Cell::new(0));
        enqueue(false, 1, &released, || panic!("unloaded task ran"));
        enqueue(true, 1, &released, || panic!("unloaded task ran"));
        let calls = Rc::new(Cell::new(0));
        let called = calls.clone();
        enqueue(true, 2, &released, move || called.set(1));
        clear_plugin(1);
        assert_eq!(released.get(), 2);
        run(false);
        run(true);
        assert_eq!((calls.get(), released.get()), (1, 3));
    }

    #[test]
    fn map_transition_keeps_both_task_queues() {
        clear_all();
        let released = Rc::new(Cell::new(0));
        let calls = Rc::new(Cell::new(0));
        for world in [false, true] {
            let calls = calls.clone();
            enqueue(world, 1, &released, move || calls.set(calls.get() + 1));
        }
        crate::exports::timers::s2r_timer_on_map_end();
        crate::exports::timers::s2r_timer_on_map_start();
        run(false);
        run(true);
        assert_eq!((calls.get(), released.get()), (2, 2));
    }

    #[test]
    fn shutdown_cancels_the_remaining_dispatch_and_other_queue() {
        clear_all();
        let released = Rc::new(Cell::new(0));
        enqueue(false, 1, &released, clear_all);
        enqueue(false, 2, &released, || panic!("old map task ran"));
        enqueue(true, 2, &released, || panic!("old map task ran"));
        run(false);
        run(true);
        assert_eq!(released.get(), 3);
        let calls = Rc::new(Cell::new(0));
        let called = calls.clone();
        enqueue(false, 1, &released, move || called.set(1));
        run(false);
        assert_eq!((calls.get(), released.get()), (1, 4));
    }

    #[test]
    fn dispatch_runs_all_pending_tasks_in_fifo_order() {
        const TASK_COUNT: usize = 2048;

        for world in [false, true] {
            clear_all();
            let released = Rc::new(Cell::new(0));
            let order = Rc::new(RefCell::new(Vec::new()));
            let nested_order = order.clone();
            let nested_released = released.clone();
            enqueue(world, 1, &released, move || {
                nested_order.borrow_mut().push(0);
                enqueue(world, 1, &nested_released, move || nested_order.borrow_mut().push(TASK_COUNT));
            });
            for index in 1..TASK_COUNT {
                let order = order.clone();
                enqueue(world, 1, &released, move || order.borrow_mut().push(index));
            }
            run(world);
            assert_eq!(released.get(), TASK_COUNT);
            assert_eq!(*order.borrow(), (0..TASK_COUNT).collect::<Vec<_>>());
            run(world);
            assert_eq!(released.get(), TASK_COUNT + 1);
            assert_eq!(*order.borrow(), (0..=TASK_COUNT).collect::<Vec<_>>());
        }
    }

    #[test]
    fn cancelled_task_cleanup_cannot_register_callbacks() {
        struct Probe {
            timer: Cell<usize>,
            task: Cell<bool>,
        }

        unsafe extern "C" fn timer(_: usize, _: *mut c_void) -> bool {
            false
        }
        unsafe extern "C" fn noop(_: *mut c_void) {}
        unsafe extern "C" fn release(data: *mut c_void) {
            let probe = unsafe { &*data.cast::<Probe>() };
            probe.timer.set(crate::timers::create(1.0, timer, std::ptr::null_mut(), 0, noop));
            probe.task.set(add(true, noop, std::ptr::null_mut(), noop));
        }

        clear_all();
        let probe = Probe {
            timer: Cell::new(0),
            task: Cell::new(false),
        };
        {
            let _active = ActivePlugin::enter(7);
            assert!(add(false, noop, std::ptr::from_ref(&probe).cast_mut().cast(), release));
        }
        crate::timers::clear_plugin(7);
        clear_plugin(7);
        let timer = probe.timer.get();
        let task = probe.task.get();
        crate::timers::clear_plugin(7);
        clear_all();
        assert_eq!(timer, 0);
        assert!(!task);
    }
}
