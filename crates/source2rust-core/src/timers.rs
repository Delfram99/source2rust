use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::ffi::c_void;

use source2rust_abi::{RSTimerCallback, RSTimerDrop, TIMER_FLAG_REPEAT, TIMER_FLAG_STOP_ON_MAP_CHANGE};

use crate::plugins::{ActivePlugin, active_plugin};

struct Callback {
    owner: usize,
    call: RSTimerCallback,
    data: *mut c_void,
    release: RSTimerDrop,
}

impl Drop for Callback {
    fn drop(&mut self) {
        let _active = ActivePlugin::enter(self.owner);
        unsafe { (self.release)(self.data) };
    }
}

struct Timer {
    owner: usize,
    delay: f64,
    deadline: f64,
    flags: u32,
    callback: Option<Callback>,
    cancelled: bool,
    rescheduled: bool,
}

struct TimerSystem {
    timers: BTreeMap<usize, Timer>,
    ready: VecDeque<usize>,
    next_id: usize,
    time: f64,
    last_time: Option<f32>,
}

impl TimerSystem {
    const fn new() -> Self {
        Self {
            timers: BTreeMap::new(),
            ready: VecDeque::new(),
            next_id: 1,
            time: 0.0,
            last_time: None,
        }
    }
}

thread_local! {
    static SYSTEM: RefCell<TimerSystem> = const { RefCell::new(TimerSystem::new()) };
    static CLEARING: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn create(delay: f64, callback: RSTimerCallback, data: *mut c_void, flags: u32, release: RSTimerDrop) -> usize {
    let owner = active_plugin();
    let clearing = CLEARING.with_borrow(|owners| owners.contains(&0) || owners.contains(&owner));
    if !crate::plugins::can_register(owner)
        || clearing
        || !valid_delay(delay)
        || flags & !(TIMER_FLAG_REPEAT | TIMER_FLAG_STOP_ON_MAP_CHANGE) != 0
    {
        return 0;
    }

    SYSTEM.with_borrow_mut(|system| {
        let id = system.next_id;
        let Some(next_id) = id.checked_add(1) else {
            return 0;
        };
        system.next_id = next_id;

        system.timers.insert(
            id,
            Timer {
                owner,
                delay,
                deadline: system.time + delay,
                flags,
                callback: Some(Callback {
                    owner,
                    call: callback,
                    data,
                    release,
                }),
                cancelled: false,
                rescheduled: false,
            },
        );
        id
    })
}

pub(crate) fn kill(id: usize) -> bool {
    let removed = SYSTEM.with_borrow_mut(|system| {
        let timer = system.timers.get_mut(&id)?;
        if timer.owner != active_plugin() || timer.cancelled {
            return None;
        }

        timer.cancelled = true;
        Some(if timer.callback.is_some() {
            system.timers.remove(&id)
        } else {
            None
        })
    });

    let found = removed.is_some();
    drop(removed);
    found
}

pub(crate) fn reschedule(id: usize, delay: f64) -> bool {
    if !valid_delay(delay) {
        return false;
    }

    SYSTEM.with_borrow_mut(|system| {
        let Some(timer) = system.timers.get_mut(&id) else {
            return false;
        };
        if timer.owner != active_plugin() || timer.cancelled {
            return false;
        }

        timer.delay = delay;
        timer.deadline = system.time + delay;
        timer.rescheduled = true;
        true
    })
}

fn valid_delay(delay: f64) -> bool {
    delay.is_finite() && delay >= 0.0
}

pub(crate) fn time() -> f64 {
    SYSTEM.with_borrow(|system| system.time)
}

pub(crate) fn on_server_wake(curtime: f32) {
    // CS2 advances curtime while GameFrame is suspended. Keep the first tick
    // after wake, but exclude the time spent asleep.
    SYSTEM.with_borrow_mut(|system| {
        if let Some(previous) = &mut system.last_time {
            *previous = curtime;
        }
    });
}

pub(crate) fn begin_frame(simulating: bool, curtime: f32) {
    SYSTEM.with_borrow_mut(|system| {
        if simulating && let Some(previous) = system.last_time {
            system.time += f64::from((curtime - previous).max(0.0));
        }
        system.last_time = Some(curtime);

        // Snapshot only IDs before plugin reloads and listeners can schedule new work.
        system.ready.clear();
        for (&id, timer) in &mut system.timers {
            if timer.deadline <= system.time && !timer.cancelled && timer.callback.is_some() {
                timer.rescheduled = false;
                system.ready.push_back(id);
            }
        }
    });
}

pub(crate) fn run_ready() {
    while let Some(id) = SYSTEM.with_borrow_mut(|system| system.ready.pop_front()) {
        let callback = SYSTEM.with_borrow_mut(|system| {
            // Unloading, cancellation or rescheduling (even to zero) invalidates this entry.
            let timer = system.timers.get_mut(&id)?;
            if timer.cancelled || timer.rescheduled {
                return None;
            }

            timer.callback.take()
        });
        let Some(callback) = callback else {
            continue;
        };

        let keep = {
            let _active = ActivePlugin::enter(callback.owner);
            unsafe { (callback.call)(id, callback.data) }
        };

        let mut callback = Some(callback);
        SYSTEM.with_borrow_mut(|system| {
            let Some(timer) = system.timers.get_mut(&id) else {
                return;
            };

            if !keep || timer.cancelled || (timer.flags & TIMER_FLAG_REPEAT == 0 && !timer.rescheduled) {
                system.timers.remove(&id);
            } else {
                if !timer.rescheduled {
                    timer.deadline = system.time + timer.delay;
                }
                timer.callback = callback.take();
            }
        });

        drop(callback);
    }
}

pub(crate) fn on_map_start() {
    if SYSTEM.with_borrow(|system| system.last_time.is_some()) {
        on_map_end();
    }
}

pub(crate) fn on_map_end() {
    SYSTEM.with_borrow_mut(|system| system.last_time = None);
    clear_matching(0, |timer| timer.flags & TIMER_FLAG_STOP_ON_MAP_CHANGE != 0);
}

pub(crate) fn clear_plugin(owner: usize) {
    clear_matching(owner, |timer| timer.owner == owner);
}

pub(crate) fn clear_all() {
    clear_matching(0, |_| true);
    SYSTEM.with_borrow_mut(|system| {
        system.ready.clear();
        system.time = 0.0;
        system.last_time = None;
    });
}

fn clear_matching(owner: usize, matches: impl Fn(&Timer) -> bool) {
    struct Clearing;
    impl Drop for Clearing {
        fn drop(&mut self) {
            CLEARING.with_borrow_mut(|owners| owners.pop());
        }
    }

    CLEARING.with_borrow_mut(|owners| owners.push(owner));
    let _clearing = Clearing;

    let removed: Vec<_> = SYSTEM.with_borrow_mut(|system| {
        system
            .timers
            .extract_if(.., |_, timer| {
                if !matches(timer) {
                    return false;
                }

                timer.cancelled = true;
                timer.callback.is_some()
            })
            .map(|(_, timer)| timer)
            .collect()
    });

    // Release captures outside the borrow, before the plugin library is closed.
    drop(removed);
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        static FIRED: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
    }

    unsafe extern "C" fn record(id: usize, _: *mut c_void) -> bool {
        FIRED.with_borrow_mut(|ids| ids.push(id));
        true
    }

    unsafe extern "C" fn noop(_: *mut c_void) {}

    fn on_game_frame(simulating: bool, curtime: f32) {
        begin_frame(simulating, curtime);
        run_ready();
    }

    #[test]
    fn timers_created_during_frame_setup_start_from_the_current_tick() {
        clear_all();
        let _active = ActivePlugin::enter(1);
        let tick = 1.0 / 64.0;
        on_game_frame(true, 5.0);

        begin_frame(true, 5.0 + tick);
        assert_eq!(time(), f64::from(tick));
        let zero = create(0.0, record, std::ptr::null_mut(), 0, noop);
        let one = create(f64::from(tick), record, std::ptr::null_mut(), 0, noop);
        let two = create(f64::from(2.0 * tick), record, std::ptr::null_mut(), 0, noop);
        run_ready();
        assert!(FIRED.take().is_empty());

        on_game_frame(true, 5.0 + 2.0 * tick);
        assert_eq!(FIRED.take(), [zero, one]);
        on_game_frame(true, 5.0 + 3.0 * tick);
        assert_eq!(FIRED.take(), [two]);
    }

    #[test]
    fn ready_timers_can_be_unloaded_cancelled_or_rescheduled_before_dispatch() {
        clear_all();
        let _active = ActivePlugin::enter(1);
        create(0.0, record, std::ptr::null_mut(), TIMER_FLAG_REPEAT, noop);
        let _other = ActivePlugin::enter(2);
        let cancelled = create(0.0, record, std::ptr::null_mut(), 0, noop);
        let deferred = create(0.0, record, std::ptr::null_mut(), 0, noop);
        let remaining = create(0.0, record, std::ptr::null_mut(), 0, noop);

        begin_frame(true, 5.0);
        clear_plugin(1);
        assert!(kill(cancelled));
        assert!(reschedule(deferred, 0.0));
        run_ready();
        assert_eq!(FIRED.take(), [remaining]);

        on_game_frame(true, 5.25);
        assert_eq!(FIRED.take(), [deferred]);
        on_game_frame(true, 5.5);
        assert!(FIRED.take().is_empty());
    }

    #[test]
    fn wake_preserves_remaining_time_and_delays_started_during_sleep() {
        clear_all();
        let _active = ActivePlugin::enter(1);
        on_game_frame(true, 5.0);
        let prior = create(0.5, record, std::ptr::null_mut(), TIMER_FLAG_REPEAT, noop);
        on_game_frame(true, 5.25);
        let during = create(0.5, record, std::ptr::null_mut(), TIMER_FLAG_STOP_ON_MAP_CHANGE, noop);

        on_server_wake(14.0);
        assert_eq!(time(), 0.25);
        on_game_frame(true, 14.0 + 1.0 / 64.0);
        assert_eq!(time(), 0.25 + 1.0 / 64.0);
        assert!(FIRED.take().is_empty());

        on_game_frame(true, 14.25);
        assert_eq!(FIRED.take(), [prior]);
        on_game_frame(true, 14.5);
        assert_eq!(FIRED.take(), [during]);
        on_game_frame(true, 14.75);
        assert_eq!(FIRED.take(), [prior]);
        clear_all();
    }

    #[test]
    fn wake_before_the_first_frame_does_not_end_the_map() {
        clear_all();
        let _active = ActivePlugin::enter(1);
        let timer = create(1.0, record, std::ptr::null_mut(), TIMER_FLAG_STOP_ON_MAP_CHANGE, noop);

        on_server_wake(10.0);
        on_map_start();
        assert!(kill(timer));
    }
}
