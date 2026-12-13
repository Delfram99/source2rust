use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::ffi::c_void;

use source2rust_abi::RSEngineTaskFn;

use crate::plugins::{ActivePlugin, active_plugin};

struct Task {
    owner: usize,
    call: RSEngineTaskFn,
    data: *mut c_void,
    release: RSEngineTaskFn,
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
    scheduled: BTreeMap<(i32, u64), Task>,
    sequence: u64,
    generation: u64,
    clearing: bool,
    running: bool,
}

thread_local! {
    static NEXT_FRAME: RefCell<TaskQueue> = RefCell::default();
    static FRAME: RefCell<TaskQueue> = RefCell::default();
    static WORLD: RefCell<TaskQueue> = RefCell::default();
    static TICK: RefCell<TaskQueue> = RefCell::default();
}

type Queue = &'static std::thread::LocalKey<RefCell<TaskQueue>>;
const ALL_QUEUES: &[Queue] = &[&NEXT_FRAME, &FRAME, &WORLD, &TICK];

pub(crate) fn begin_frame() {
    // Freeze this frame's work before any callbacks can queue more. Both buffers
    // stay visible to plugin cleanup until dispatch.
    FRAME.with_borrow_mut(|frame| {
        if !frame.clearing && !frame.running && frame.pending.is_empty() {
            NEXT_FRAME.with_borrow_mut(|next| std::mem::swap(&mut frame.pending, &mut next.pending));
        }
    });
}

pub(crate) fn add(world_update: bool, call: RSEngineTaskFn, data: *mut c_void, release: RSEngineTaskFn) -> bool {
    let owner = active_plugin();
    if !crate::plugins::can_register(owner) {
        return false;
    }

    let queue = if world_update { &WORLD } else { &NEXT_FRAME };
    queue.with_borrow_mut(|queue| {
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
    run_queue(if world_update { &WORLD } else { &FRAME });
}

pub(crate) fn add_on_tick(tick: i32, call: RSEngineTaskFn, data: *mut c_void, release: RSEngineTaskFn) -> bool {
    let owner = active_plugin();
    if !crate::plugins::can_register(owner) || tick < 0 {
        return false;
    }

    TICK.with_borrow_mut(|queue| {
        if queue.clearing {
            return false;
        }

        let Some(sequence) = queue.sequence.checked_add(1) else {
            return false;
        };
        queue.sequence = sequence;
        queue.scheduled.insert(
            (tick, sequence),
            Task {
                owner,
                call,
                data,
                release,
            },
        );
        true
    })
}

pub(crate) fn run_tick(tick: i32) {
    TICK.with_borrow_mut(|queue| {
        if queue.clearing || queue.running {
            return;
        }

        // Snapshot only due work. Tasks registered by a callback wait for another pass.
        while queue
            .scheduled
            .first_key_value()
            .is_some_and(|(&(deadline, _), _)| deadline <= tick)
        {
            let (_, task) = queue.scheduled.pop_first().expect("due task");
            queue.pending.push_back(task);
        }
    });

    run_queue(&TICK);
}

fn run_queue(queue: Queue) {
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
    clear(ALL_QUEUES, Some(owner));
}

pub(crate) fn clear_all() {
    clear(ALL_QUEUES, None);
}

pub(crate) fn clear_ticks() {
    clear(&[&TICK], None);
}

fn clear(queues: &[Queue], owner: Option<usize>) {
    if ALL_QUEUES.iter().any(|queue| queue.with_borrow(|queue| queue.clearing)) {
        return;
    }

    for queue in queues {
        queue.with_borrow_mut(|queue| {
            queue.clearing = true;
            if owner.is_none() {
                queue.generation = queue.generation.wrapping_add(1);
            }
        });
    }

    for queue in queues {
        let (mut tasks, mut scheduled) =
            queue.with_borrow_mut(|queue| (std::mem::take(&mut queue.pending), std::mem::take(&mut queue.scheduled)));

        let retain = |task: &mut Task| {
            if owner.is_some_and(|owner| task.owner != owner) {
                return true;
            }
            task.owner = 0;
            false
        };
        tasks.retain_mut(retain);
        scheduled.retain(|_, task| retain(task));

        if owner.is_some() {
            queue.with_borrow_mut(|queue| {
                queue.pending = tasks;
                queue.scheduled = scheduled;
            });
        }
    }

    for queue in queues {
        queue.with_borrow_mut(|queue| queue.clearing = false);
    }
}

#[cfg(test)]
mod tests;
