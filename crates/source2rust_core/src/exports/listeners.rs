use std::ffi::c_void;
use std::mem::MaybeUninit;

use source2rust_runtime::panic_guard;

use crate::dispatch::listener_dispatch::{self, LISTENER_DISPATCHER};

#[unsafe(no_mangle)]
pub extern "C" fn s2r_listener_register(listener_id: i32, callback: *const c_void) -> bool {
    s2r_listener_register_with_priority(listener_id, callback, 0)
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_listener_register_with_priority(listener_id: i32, callback: *const c_void, priority: i32) -> bool {
    panic_guard::catch_or_default("listener_register", || {
        LISTENER_DISPATCHER
            .write()
            .unwrap_or_else(|error| error.into_inner())
            .register(listener_id, callback as usize, priority)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_listener_unregister(listener_id: i32, callback: *const c_void) -> bool {
    panic_guard::catch_or_default("listener_unregister", || {
        LISTENER_DISPATCHER
            .write()
            .unwrap_or_else(|error| error.into_inner())
            .unregister(listener_id, callback as usize)
    })
}

/// Returns the total number of listeners, which may exceed `max_count`.
///
/// # Safety
/// `out_callbacks` must be writable for `max_count` pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_listener_collect(listener_id: i32, out_callbacks: *mut *const c_void, max_count: i32) -> i32 {
    if max_count <= 0 || out_callbacks.is_null() {
        return 0;
    }

    panic_guard::catch_or_default("listener_collect", || {
        let callbacks = unsafe { std::slice::from_raw_parts_mut(out_callbacks.cast::<MaybeUninit<usize>>(), max_count as usize) };
        LISTENER_DISPATCHER
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .collect_into(listener_id, callbacks) as i32
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_listener_count(listener_id: i32) -> i32 {
    listener_dispatch::count(listener_id) as i32
}
