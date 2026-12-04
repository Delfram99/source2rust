use core::ptr::NonNull;
use source2rust_host::host_epoch;

use super::*;

thread_local! {
    static RESOLUTIONS: Cell<usize> = const { Cell::new(0) };
    static CANCEL_CALLS: Cell<usize> = const { Cell::new(0) };
    static CANCEL_FAILS: Cell<bool> = const { Cell::new(false) };
}

unsafe extern "C" fn function() {}

unsafe extern "C" fn resolve(key: *const u8) -> Option<Function> {
    RESOLUTIONS.set(RESOLUTIONS.get() + 1);
    // SAFETY: The resolver receives a pointer to a live operation key.
    (unsafe { *key } == 0).then_some(function)
}

unsafe extern "C" fn status(_: *const core::ffi::c_char, key: *const u8) -> u32 {
    // SAFETY: The diagnostics callback receives the same live key as the resolver.
    unsafe { u32::from(*key) }
}

unsafe extern "C" fn cancel(_: u64, removed: *mut bool) -> bool {
    CANCEL_CALLS.set(CANCEL_CALLS.get() + 1);

    if CANCEL_FAILS.get() {
        return false;
    }

    // SAFETY: Subscription supplies a writable bool for the duration of cancellation.
    unsafe { *removed = true };

    true
}

fn sdk() -> Sdk {
    static API: Api = Api { resolve };
    static DIAGNOSTICS: Diagnostics = Diagnostics { status };

    Sdk {
        epoch: host_epoch(),
        api: NonNull::from(&API),
        diagnostics: NonNull::from(&DIAGNOSTICS),
        functions: Rc::default(),
    }
}

#[test]
fn cache_is_lazy_and_caches_missing_operations() {
    RESOLUTIONS.set(0);
    let sdk = sdk();

    assert!(sdk.functions.get().is_none());

    let shared = sdk.clone();
    sdk.resolve(0, &[0; 32], "found", "found").unwrap();
    shared.resolve(0, &[0; 32], "found", "found").unwrap();

    for (index, reason) in [
        (1, UnavailableReason::MissingOperation),
        (2, UnavailableReason::IncompatibleAbi),
        (3, UnavailableReason::MissingService),
    ] {
        let key = [index as u8; 32];
        for _ in 0..2 {
            assert_eq!(
                sdk.resolve(index, &key, "missing", "missing").unwrap_err(),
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

    sdk.resolve(CACHE_PAGE, &[0; 32], "another page", "another page").unwrap();
    assert_eq!(pages.iter().filter(|page| page.get().is_some()).count(), 2);
    assert_eq!(RESOLUTIONS.get(), 5);
}

#[test]
fn check_rejects_an_unknown_path_before_native_lookup() {
    RESOLUTIONS.set(0);
    let sdk = sdk();

    assert!(generated::OPERATIONS.windows(2).all(|pair| pair[0].0 < pair[1].0));
    // SAFETY: This test SDK uses static interfaces on the calling thread.
    assert!(matches!(
        unsafe { sdk.check("not_an_sdk_operation") },
        Err(CallError::Unavailable {
            reason: UnavailableReason::MissingOperation,
            ..
        })
    ));
    assert_eq!(RESOLUTIONS.get(), 0);
}

#[test]
fn invalid_search_paths_are_rejected_before_native_lookup() {
    use source2rust_host::ApiError;
    use std::path::Path;

    RESOLUTIONS.set(0);
    let sdk = sdk();
    let paths = sdk.search_paths(c"GAME");

    for path in [Path::new(""), Path::new("some\0path")] {
        for result in [
            paths.contains(path).map(|_| ()),
            paths.add(path, filesystem::Position::Tail, filesystem::Priority::Default),
            paths.remove(path).map(|_| ()),
        ] {
            assert!(matches!(result, Err(NativeAccessError::Host(ApiError::InvalidString))));
        }
    }

    assert_eq!(RESOLUTIONS.get(), 0);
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
    assert!(matches!(Sdk::connect(), Err(ConnectError::HostUnavailable)));
}

#[test]
fn steam_services_reject_an_expired_sdk_before_native_lookup() {
    let mut old = sdk();
    old.epoch = host_epoch().wrapping_sub(1);
    RESOLUTIONS.set(0);
    assert!(matches!(
        old.steam_game_server().logged_on(),
        Err(steamworks::Error::ServiceUnavailable)
    ));
    let item = std::num::NonZeroU64::MIN;
    assert!(matches!(
        old.workshop().is_installed(item),
        Err(steamworks::Error::ServiceUnavailable)
    ));
    assert_eq!(RESOLUTIONS.get(), 0);
}

#[test]
fn expired_search_paths_do_not_touch_the_native_filesystem() {
    let mut old = sdk();
    old.epoch = host_epoch().wrapping_sub(1);
    let paths = old.search_paths(c"GAME");
    let path = std::path::Path::new("example.vpk");
    RESOLUTIONS.set(0);
    for result in [
        paths.contains(path).map(|_| ()),
        paths.add(path, filesystem::Position::Head, filesystem::Priority::Vpk),
        paths.remove(path).map(|_| ()),
    ] {
        assert!(matches!(
            result,
            Err(NativeAccessError::Host(source2rust_host::ApiError::NotInitialized))
        ));
    }
    assert_eq!(RESOLUTIONS.get(), 0);
}

#[test]
fn inline_values_keep_their_contents_after_a_move() {
    let sdk = sdk();

    // SAFETY: The initializer writes one i32 and retains no pointer to it.
    let value = unsafe {
        Value::<i32>::construct(&sdk, |output| {
            output.write(42);
            Ok(())
        })
    }
    .unwrap();
    let moved = [value];

    // SAFETY: Each access is sequential and the array keeps the initialized storage alive.
    unsafe {
        assert_eq!(*moved[0].as_ptr(), 42);
        *AsNativeMut::as_mut_ptr(&moved[0]) = 91;
        assert_eq!(*AsNative::as_ptr(&moved[0]), 91);
        assert_eq!(*moved[0].as_const().as_ptr(), 91);
    }
}
