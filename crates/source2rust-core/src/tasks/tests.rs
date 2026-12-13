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

fn enqueue_tick(tick: i32, owner: usize, released: &Rc<Cell<usize>>, callback: impl FnOnce() + 'static) {
    let _active = ActivePlugin::enter(owner);
    let payload = Box::new(Payload {
        callback: Some(Box::new(callback)),
        released: released.clone(),
        owner,
    });
    assert!(add_on_tick(tick, call, Box::into_raw(payload).cast(), release));
}

#[test]
fn tick_tasks_order_deadlines_and_defer_nested_work() {
    clear_all();
    let released = Rc::new(Cell::new(0));
    let order = Rc::new(RefCell::new(Vec::new()));
    for (tick, value) in [(30, 3), (20, 1), (20, 2)] {
        let order = order.clone();
        enqueue_tick(tick, 1, &released, move || order.borrow_mut().push(value));
    }

    run_tick(19);
    assert!(order.borrow().is_empty());

    run_tick(20);
    assert_eq!(*order.borrow(), [1, 2]);

    run_tick(29);
    assert_eq!(released.get(), 2);

    let (nested_order, nested_released) = (order.clone(), released.clone());
    enqueue_tick(0, 1, &released, move || {
        nested_order.borrow_mut().push(0);
        enqueue_tick(0, 1, &nested_released, move || nested_order.borrow_mut().push(4));
        run_tick(30);
    });
    run_tick(30);
    assert_eq!(*order.borrow(), [1, 2, 0, 3]);

    run_tick(31);
    run_tick(31);
    assert_eq!(*order.borrow(), [1, 2, 0, 3, 4]);
    assert_eq!(released.get(), 5);
}

#[test]
fn next_frame_from_tick_waits_for_the_following_frame() {
    clear_all();
    let released = Rc::new(Cell::new(0));
    let calls = Rc::new(Cell::new(0));
    let called = calls.clone();
    enqueue(false, 1, &released, move || called.set(1));

    let called = calls.clone();
    let nested_released = released.clone();
    enqueue_tick(10, 1, &released, move || {
        enqueue(false, 1, &nested_released, move || called.set(2));
    });

    begin_frame();
    run_tick(10);
    run(false);
    assert_eq!((calls.get(), released.get()), (1, 2));

    begin_frame();
    run_tick(11);
    run(false);
    assert_eq!((calls.get(), released.get()), (2, 3));
}

#[test]
fn tick_unload_cancels_due_and_future_work_without_running_callbacks() {
    clear_all();
    let released = Rc::new(Cell::new(0));
    let calls = Rc::new(Cell::new(0));
    enqueue_tick(10, 1, &released, || clear_plugin(2));
    enqueue_tick(10, 2, &released, || panic!("unloaded due callback ran"));
    enqueue_tick(i32::MAX, 2, &released, || panic!("unloaded future callback ran"));
    let called = calls.clone();
    enqueue_tick(11, 3, &released, move || called.set(1));
    run_tick(10);
    assert_eq!(released.get(), 3);

    run_tick(11);
    assert_eq!((calls.get(), released.get()), (1, 4));

    run_tick(i32::MAX);
    assert_eq!(released.get(), 4);
}

#[test]
fn map_end_cancels_tick_work_but_preserves_phase_queues() {
    clear_all();
    let released = Rc::new(Cell::new(0));
    enqueue_tick(10, 1, &released, clear_ticks);
    enqueue_tick(10, 2, &released, || panic!("old map due callback ran"));
    enqueue_tick(100, 2, &released, || panic!("old map future callback ran"));
    let calls = Rc::new(Cell::new(0));
    for world in [false, true] {
        let called = calls.clone();
        enqueue(world, 3, &released, move || called.set(called.get() + 1));
    }

    begin_frame();
    run_tick(10);
    run_tick(100);
    assert_eq!(released.get(), 3);

    run(false);
    run(true);
    assert_eq!((calls.get(), released.get()), (2, 5));
    enqueue_tick(1, 3, &released, || {});
    run_tick(1);
    assert_eq!(released.get(), 6);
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
    begin_frame();
    run(false);
    assert_eq!((calls.get(), released.get()), (1, 1));
    assert_eq!(active_plugin(), 0);

    begin_frame();
    run(false);
    run(false);
    assert_eq!((calls.get(), released.get()), (2, 2));
}

#[test]
fn unloading_one_plugin_cancels_ready_and_future_tasks() {
    clear_all();
    let released = Rc::new(Cell::new(0));
    enqueue(false, 1, &released, || panic!("unloaded ready task ran"));
    begin_frame();
    enqueue(false, 1, &released, || panic!("unloaded task ran"));
    enqueue(true, 1, &released, || panic!("unloaded task ran"));
    let calls = Rc::new(Cell::new(0));
    let called = calls.clone();
    enqueue(true, 2, &released, move || called.set(1));
    clear_plugin(1);
    assert_eq!(released.get(), 3);

    run(false);
    run(true);
    assert_eq!((calls.get(), released.get()), (1, 4));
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
    crate::exports::timers::rs_timer_on_map_end();
    crate::exports::timers::rs_timer_on_map_start();
    begin_frame();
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
    begin_frame();
    run(false);
    run(true);
    assert_eq!(released.get(), 3);

    let calls = Rc::new(Cell::new(0));
    let called = calls.clone();
    enqueue(false, 1, &released, move || called.set(1));
    begin_frame();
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
        begin_frame();
        run(world);
        assert_eq!(released.get(), TASK_COUNT);
        assert_eq!(*order.borrow(), (0..TASK_COUNT).collect::<Vec<_>>());

        begin_frame();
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
