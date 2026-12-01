use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};

use source2rust_abi::LOG_ERROR;

use crate::{ApiError, host};

pub fn next_frame(callback: impl FnOnce() + 'static) -> Result<(), ApiError> {
    queue_task(false, callback)
}

pub fn next_world_update(callback: impl FnOnce() + 'static) -> Result<(), ApiError> {
    queue_task(true, callback)
}

pub fn run_on_tick(tick: i32, callback: impl FnOnce() + 'static) -> Result<(), ApiError> {
    let function = host::engine_api()?.run_on_tick.ok_or(ApiError::FunctionNotAvailable)?;
    queue_closure(|call, data, release| unsafe { function(tick, call, data, release) }, callback)
}

fn queue_task(world_update: bool, callback: impl FnOnce() + 'static) -> Result<(), ApiError> {
    let api = host::engine_api()?;
    let function = if world_update { api.next_world_update } else { api.next_frame }.ok_or(ApiError::FunctionNotAvailable)?;
    queue_closure(|call, data, release| unsafe { function(call, data, release) }, callback)
}

fn queue_closure<F: FnOnce() + 'static>(
    function: impl FnOnce(source2rust_abi::RSEngineTaskFn, *mut c_void, source2rust_abi::RSEngineTaskFn) -> bool,
    callback: F,
) -> Result<(), ApiError> {
    let data = Box::into_raw(Box::new(Some(callback))).cast();

    if !function(call::<F>, data, release::<F>) {
        // SAFETY: A rejected task leaves the allocation with the caller.
        unsafe { release::<F>(data) };
        return Err(ApiError::EngineOperationFailed);
    }

    Ok(())
}

unsafe extern "C" fn call<F: FnOnce()>(data: *mut c_void) {
    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| {
        let callback = unsafe { (&mut *data.cast::<Option<F>>()).take() };
        if let Some(callback) = callback {
            callback();
        }
    })) {
        let message = crate::panic_message(payload.as_ref());
        let _ = host::log(LOG_ERROR, &format!("Engine task panicked: {message}"));
    }
}

unsafe extern "C" fn release<F>(data: *mut c_void) {
    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(data.cast::<Option<F>>())) })) {
        let message = crate::panic_message(payload.as_ref());
        let _ = host::log(LOG_ERROR, &format!("Engine task cleanup panicked: {message}"));
    }
}
