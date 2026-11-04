#![doc = include_str!("../README.md")]

const DIAGNOSTICS_INTERFACE: &core::ffi::CStr = c"S2RSdkDiagnostics001";
include!("client.rs");

#[cfg(test)]
mod tests {
    use super::*;
    use core::ptr::NonNull;

    thread_local! {
        static RESOLUTIONS: Cell<usize> = const { Cell::new(0) };
        static CANCEL_CALLS: Cell<usize> = const { Cell::new(0) };
        static CANCEL_FAILS: Cell<bool> = const { Cell::new(false) };
    }

    unsafe extern "C" fn function() {}
    unsafe extern "C" fn resolve(key: *const u8) -> Option<Function> {
        RESOLUTIONS.set(RESOLUTIONS.get() + 1);
        (unsafe { *key } == 0).then_some(function)
    }
    unsafe extern "C" fn status(_: *const core::ffi::c_char, key: *const u8) -> u32 {
        unsafe { u32::from(*key) }
    }
    unsafe extern "C" fn cancel(_: u64, removed: *mut bool) -> bool {
        CANCEL_CALLS.set(CANCEL_CALLS.get() + 1);
        if CANCEL_FAILS.get() {
            return false;
        }
        unsafe {
            *removed = true;
        }
        true
    }
    fn sdk() -> Sdk {
        static API: Api = Api { resolve };
        static DIAGNOSTICS: Diagnostics = Diagnostics { status };
        Sdk {
            epoch: host_epoch(),
            api: NonNull::from(&API),
            diagnostics: NonNull::from(&DIAGNOSTICS),
            functions: OnceCell::new(),
            _thread: PhantomData,
        }
    }

    #[test]
    fn cache_is_lazy_and_caches_missing_operations() {
        RESOLUTIONS.set(0);
        let sdk = sdk();
        assert!(sdk.functions.get().is_none());
        sdk.resolve(0, &[0; 32], "found").unwrap();
        sdk.resolve(0, &[0; 32], "found").unwrap();
        for (index, reason) in [
            (1, UnavailableReason::MissingOperation),
            (2, UnavailableReason::IncompatibleAbi),
            (3, UnavailableReason::MissingService),
        ] {
            let key = [index as u8; 32];
            for _ in 0..2 {
                assert_eq!(
                    sdk.resolve(index, &key, "missing").unwrap_err(),
                    CallError::Unavailable {
                        operation: "missing",
                        reason
                    }
                );
            }
        }
        assert_eq!(RESOLUTIONS.get(), 4);
        let pages = sdk.functions.get().unwrap();
        assert_eq!(pages.iter().filter(|page| page.get().is_some()).count(), 1);
        sdk.resolve(CACHE_PAGE, &[0; 32], "another page").unwrap();
        assert_eq!(pages.iter().filter(|page| page.get().is_some()).count(), 2);
        assert!(generated::OPERATIONS.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert!(matches!(
            unsafe { sdk.check("not_an_sdk_operation") },
            Err(CallError::Unavailable {
                reason: UnavailableReason::MissingOperation,
                ..
            })
        ));
        assert_eq!(RESOLUTIONS.get(), 5);
    }

    #[test]
    fn explicit_cancellation_retries_and_drop_is_idempotent() {
        CANCEL_CALLS.set(0);
        CANCEL_FAILS.set(true);
        assert!(Subscription::new(&sdk(), 0, cancel).is_none());
        let mut subscription = Subscription::new(&sdk(), 42, cancel).unwrap();
        assert_eq!(subscription.unsubscribe(), Err(CallError::NativeException));
        assert_eq!(subscription.token(), 42);
        CANCEL_FAILS.set(false);
        assert_eq!(subscription.unsubscribe(), Ok(true));
        assert_eq!(subscription.token(), 0);
        assert_eq!(subscription.unsubscribe(), Ok(false));
        drop(subscription);
        assert_eq!(CANCEL_CALLS.get(), 2);
        drop(Subscription::new(&sdk(), 43, cancel).unwrap());
        assert_eq!(CANCEL_CALLS.get(), 3);
    }

    #[test]
    fn expired_registration_never_calls_its_provider() {
        CANCEL_CALLS.set(0);
        let mut old = sdk();
        old.epoch = host_epoch().wrapping_sub(1);
        let mut handle = Subscription::new(&old, 42, cancel).unwrap();
        assert_eq!(handle.unsubscribe(), Ok(false));
        assert_eq!(handle.token(), 0);
        drop(Subscription::new(&old, 43, cancel));
        assert_eq!(CANCEL_CALLS.get(), 0);
    }
    #[test]
    fn connection_requires_initialized_host() {
        assert!(matches!(super::Sdk::connect(), Err(super::ConnectError::HostUnavailable)));
    }
}
