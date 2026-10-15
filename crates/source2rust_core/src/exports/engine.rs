use std::ffi::c_void;

use source2rust_abi::S2REngineTaskFn;
use source2rust_runtime::panic_guard;

/// # Safety
/// Callbacks must not unwind and must remain valid until drop_callback releases user_data.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_engine_next_frame(callback: S2REngineTaskFn, user_data: *mut c_void, drop_callback: S2REngineTaskFn) -> bool {
    panic_guard::catch_or_default("next_frame", || crate::tasks::add(false, callback, user_data, drop_callback))
}

/// # Safety
/// Callbacks must not unwind and must remain valid until drop_callback releases user_data.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_engine_next_world_update(
    callback: S2REngineTaskFn,
    user_data: *mut c_void,
    drop_callback: S2REngineTaskFn,
) -> bool {
    panic_guard::catch_or_default("next_world_update", || crate::tasks::add(true, callback, user_data, drop_callback))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_engine_run_tasks(world_update: bool) {
    panic_guard::catch_or_ignore("run_engine_tasks", || crate::tasks::run(world_update));
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_engine_get_ticked_time() -> f64 {
    crate::timers::time()
}
