use std::ffi::c_void;
use std::marker::PhantomData;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use source2rust_abi::LOG_ERROR;

use crate::{ApiError, expect_api, host};

/// Dropping a handle leaves its timer running. Cancel it explicitly when needed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimerHandle {
    id: usize,
    _local: PhantomData<Rc<()>>,
}

impl TimerHandle {
    /// Returns false if the timer has already ended.
    #[track_caller]
    pub fn cancel(self) -> bool {
        let api = expect_api(host::timer_api(), "timer.cancel");
        let function = expect_api(api.kill_timer.ok_or(ApiError::FunctionNotAvailable), "timer.cancel");
        unsafe { function(self.id) }
    }

    /// Changes the delay from now, including the interval of a repeating timer.
    /// Returns false if the timer has already ended.
    #[track_caller]
    pub fn reschedule(self, delay: f64) -> bool {
        let api = expect_api(host::timer_api(), "timer.reschedule");
        let function = expect_api(api.reschedule_timer.ok_or(ApiError::FunctionNotAvailable), "timer.reschedule");
        unsafe { function(self.id, delay) }
    }
}

pub fn create_timer<F>(delay: f64, flags: u32, callback: F) -> Result<TimerHandle, ApiError>
where
    F: FnMut() -> bool + 'static,
{
    let function = host::timer_api()?.create_timer.ok_or(ApiError::FunctionNotAvailable)?;
    let data = Box::into_raw(Box::new(callback)).cast::<c_void>();
    let id = unsafe { function(delay, call::<F>, data, flags, release::<F>) };

    if id == 0 {
        unsafe { release::<F>(data) };
        return Err(ApiError::TimerOperationFailed);
    }

    Ok(TimerHandle { id, _local: PhantomData })
}

unsafe extern "C" fn call<F: FnMut() -> bool>(_: usize, data: *mut c_void) -> bool {
    match catch_unwind(AssertUnwindSafe(|| unsafe { (&mut *data.cast::<F>())() })) {
        Ok(keep) => keep,
        Err(payload) => {
            let message = crate::panic_message(payload.as_ref());
            let _ = host::log(LOG_ERROR, &format!("Timer callback panicked; timer stopped: {message}"));
            false
        }
    }
}

unsafe extern "C" fn release<F>(data: *mut c_void) {
    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(data.cast::<F>())) })) {
        let message = crate::panic_message(payload.as_ref());
        let _ = host::log(LOG_ERROR, &format!("Timer cleanup panicked: {message}"));
    }
}
