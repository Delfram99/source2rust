use std::ffi::c_void;

use source2rust_abi::RSEngineTaskFn;
use source2rust_runtime::panic_guard;

/// # Safety
/// Callbacks must not unwind and must remain valid until drop_callback releases user_data.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_engine_next_frame(callback: RSEngineTaskFn, user_data: *mut c_void, drop_callback: RSEngineTaskFn) -> bool {
    panic_guard::catch_or_default("next_frame", || crate::tasks::add(false, callback, user_data, drop_callback))
}

/// # Safety
/// Callbacks must not unwind and must remain valid until drop_callback releases user_data.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_engine_next_world_update(
    callback: RSEngineTaskFn,
    user_data: *mut c_void,
    drop_callback: RSEngineTaskFn,
) -> bool {
    panic_guard::catch_or_default("next_world_update", || crate::tasks::add(true, callback, user_data, drop_callback))
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_engine_begin_frame() {
    panic_guard::catch_or_ignore("begin_frame", crate::tasks::begin_frame);
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_engine_run_tasks(world_update: bool) {
    panic_guard::catch_or_ignore("run_engine_tasks", || crate::tasks::run(world_update));
}

/// # Safety
/// Call on the game thread. Callbacks and data must remain valid until drop_callback runs.
/// Callbacks must not unwind across the ABI.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_engine_run_on_tick(
    tick: i32,
    callback: RSEngineTaskFn,
    user_data: *mut c_void,
    drop_callback: RSEngineTaskFn,
) -> bool {
    panic_guard::catch_or_default("run_on_tick", || {
        crate::tasks::add_on_tick(tick, callback, user_data, drop_callback)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_engine_run_tick_tasks(tick: i32) {
    panic_guard::catch_or_ignore("run_tick_tasks", || crate::tasks::run_tick(tick));
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_engine_clear_tick_tasks() {
    panic_guard::catch_or_ignore("clear_tick_tasks", crate::tasks::clear_ticks);
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_engine_get_ticked_time() -> f64 {
    crate::timers::time()
}
