use std::ffi::c_void;

use crate::{ApiError, host};

/// # Safety
/// `callback` must match the listener's ABI signature, must not unwind, and must
/// remain callable until unregistered and all active dispatches have finished.
pub unsafe fn register_listener(listener_id: i32, callback: *const c_void) -> Result<bool, ApiError> {
    let function = host::listener_api()?.register_listener.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(listener_id, callback) })
}

/// # Safety
/// Any active dispatch may still call `callback` after it is unregistered.
pub unsafe fn unregister_listener(listener_id: i32, callback: *const c_void) -> Result<bool, ApiError> {
    let function = host::listener_api()?.unregister_listener.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(listener_id, callback) })
}

/// Higher priorities run first; equal priorities keep registration order.
///
/// # Safety
/// `callback` must satisfy the same requirements as `register_listener`.
pub unsafe fn register_listener_with_priority(listener_id: i32, callback: *const c_void, priority: i32) -> Result<bool, ApiError> {
    let function = host::listener_api()?
        .register_listener_with_priority
        .ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(listener_id, callback, priority) })
}
