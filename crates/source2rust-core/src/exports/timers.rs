use std::ffi::c_void;

use source2rust_abi::{RSTimerCallback, RSTimerDrop};
use source2rust_runtime::panic_guard;

use crate::timers;

/// # Safety
/// Callback pointers and data must stay valid until `drop_callback` runs.
/// Both callbacks must return without unwinding across the ABI.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_timer_create(
    delay: f64,
    callback: RSTimerCallback,
    user_data: *mut c_void,
    flags: u32,
    drop_callback: RSTimerDrop,
) -> usize {
    panic_guard::catch_or_default("timer_create", || timers::create(delay, callback, user_data, flags, drop_callback))
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_timer_kill(timer_id: usize) -> bool {
    panic_guard::catch_or_default("timer_kill", || timers::kill(timer_id))
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_timer_reschedule(timer_id: usize, delay: f64) -> bool {
    panic_guard::catch_or_default("timer_reschedule", || timers::reschedule(timer_id, delay))
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_timer_clear_plugin(plugin_id: usize) {
    let active = crate::plugins::active_plugin();
    if active == 0 || active == plugin_id {
        panic_guard::catch_or_ignore("timer_clear_plugin", || timers::clear_plugin(plugin_id));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_timer_begin_frame(simulating: bool, curtime: f32) {
    panic_guard::catch_or_ignore("timer_begin_frame", || timers::begin_frame(simulating, curtime));
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_timer_run_ready() {
    panic_guard::catch_or_ignore("timer_run_ready", timers::run_ready);
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_timer_on_server_wake(curtime: f32) {
    panic_guard::catch_or_ignore("timer_on_server_wake", || timers::on_server_wake(curtime));
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_timer_on_map_start() {
    panic_guard::catch_or_ignore("timer_on_map_start", timers::on_map_start);
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_timer_on_map_end() {
    panic_guard::catch_or_ignore("timer_on_map_end", timers::on_map_end);
}
