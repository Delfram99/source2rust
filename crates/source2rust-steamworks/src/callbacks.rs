//! Game-thread bridge that keeps Rust handlers alive until Sys releases the registration.

use crate::{Error, Subscription};
use source2rust_runtime::panic_guard::catch_or_ignore;
use source2rust_sys::CallError;
use std::ffi::c_void;

type Notify<T> = unsafe extern "C" fn(*mut c_void, *const T, bool);
type Release = unsafe extern "C" fn(*mut c_void);

pub(super) fn subscribe<T, F: Fn(*const T, bool) + 'static>(
    handler: F,
    register: impl FnOnce(Notify<T>, *mut c_void, Release) -> Result<Option<Subscription>, CallError>,
) -> Result<Subscription, Error> {
    let data = Box::into_raw(Box::new(handler)).cast();
    let result = register(invoke::<T, F>, data, release::<F>)
        .map_err(Error::from)
        .and_then(|sub| sub.ok_or(Error::RegistrationRejected));
    if result.is_err() {
        // SAFETY: Sys takes ownership only on success. A rejected registration leaves the callback with us.
        unsafe { drop(Box::from_raw(data.cast::<F>())) };
    }
    result
}

unsafe extern "C" fn invoke<T, F: Fn(*const T, bool)>(data: *mut c_void, event: *const T, failed: bool) {
    catch_or_ignore("Steam callback", || {
        // SAFETY: the game-thread registry retains userdata throughout dispatch, even if the subscriber cancels itself.
        unsafe { (&*data.cast::<F>())(event, failed) }
    });
}

unsafe extern "C" fn release<F>(data: *mut c_void) {
    catch_or_ignore("Steam callback cleanup", || {
        // SAFETY: release is called exactly once for a successful registration.
        unsafe { drop(Box::from_raw(data.cast::<F>())) }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    #[test]
    fn rejected_registration_releases_captures() {
        let calls = Rc::new(Cell::new(0));
        for failure in [Ok(None), Err(CallError::NativeException)] {
            let captured = calls.clone();
            let result = subscribe(
                move |_: *const (), _| captured.set(captured.get() + 1),
                |notify, data, _| {
                    // Exercise synchronous dispatch before the registration call returns.
                    unsafe { notify(data, &(), false) };
                    failure
                },
            );
            assert!(result.is_err());
            assert_eq!(Rc::strong_count(&calls), 1);
        }
        assert_eq!(calls.get(), 2);
    }
}
