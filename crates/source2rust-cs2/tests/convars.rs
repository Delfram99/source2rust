use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_void};
use std::rc::Rc;
use std::sync::LazyLock;

use source2rust_abi::*;
use source2rust_cs2::prelude::*;

type Change = (S2RConVarChangeCallback, *mut c_void, S2RConVarDrop);
type Query = (S2RConVarQueryCallback, *mut c_void, S2RConVarDrop);
type Batch = (i32, Vec<(String, String)>);

thread_local! {
    static CHANGE: RefCell<Option<Change>> = const { RefCell::new(None) };
    static QUERY: RefCell<Option<Query>> = const { RefCell::new(None) };
    static ACCEPT: Cell<bool> = const { Cell::new(true) };
    static ERRORS: Cell<u32> = const { Cell::new(0) };
    static PLAYER: Cell<i32> = const { Cell::new(65) };
    static BATCH: RefCell<Option<Batch>> = const { RefCell::new(None) };
}

unsafe extern "C" fn send_batch(slot: i32, names: *const *const c_char, values: *const *const c_char, count: u32) -> bool {
    let names = unsafe { std::slice::from_raw_parts(names, count as usize) };
    let values = unsafe { std::slice::from_raw_parts(values, count as usize) };
    let pairs = names
        .iter()
        .zip(values)
        .map(|(&name, &value)| unsafe {
            (
                CStr::from_ptr(name).to_str().unwrap().to_owned(),
                CStr::from_ptr(value).to_str().unwrap().to_owned(),
            )
        })
        .collect();
    BATCH.replace(Some((slot, pairs)));
    ACCEPT.get()
}

unsafe extern "C" fn hook(_: u64, call: S2RConVarChangeCallback, data: *mut c_void, release: S2RConVarDrop) -> usize {
    if !ACCEPT.get() {
        return 0;
    }
    CHANGE.replace(Some((call, data, release)));
    1
}

unsafe extern "C" fn unhook(_: usize) -> bool {
    if let Some((_, data, release)) = CHANGE.take() {
        unsafe { release(data) };
        true
    } else {
        false
    }
}

unsafe extern "C" fn query(_: i32, name: *const c_char, call: S2RConVarQueryCallback, data: *mut c_void, release: S2RConVarDrop) -> bool {
    assert_eq!(unsafe { CStr::from_ptr(name) }, c"cl_language");
    if !ACCEPT.get() {
        return false;
    }
    QUERY.replace(Some((call, data, release)));
    true
}

unsafe extern "C" fn find(_: *const c_char) -> u64 {
    1
}

unsafe extern "C" fn player(_: i32) -> i32 {
    PLAYER.get()
}

unsafe extern "C" fn log(level: u32, _: *const c_char) {
    if level == LOG_ERROR {
        ERRORS.set(ERRORS.get() + 1);
    }
}

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    static PLAYER_API: std::sync::LazyLock<S2RPlayerApi> = std::sync::LazyLock::new(|| S2RPlayerApi {
        get_controller_handle: Some(player),
        change_team: None,
        ..Default::default()
    });
    static LISTENER: S2RListenerApi = S2RListenerApi {
        register_listener: None,
        unregister_listener: None,
        register_listener_with_priority: None,
    };
    static SCHEMA: LazyLock<S2RSchemaApi> = LazyLock::new(S2RSchemaApi::default);
    static EVENT: LazyLock<S2REventApi> = LazyLock::new(S2REventApi::default);
    static COMMAND: LazyLock<S2RCommandApi> = LazyLock::new(S2RCommandApi::default);
    static CONSOLE: LazyLock<S2RConsoleApi> = LazyLock::new(S2RConsoleApi::default);
    static TIMER: LazyLock<S2RTimerApi> = LazyLock::new(S2RTimerApi::default);
    static CONVAR: LazyLock<S2RConVarApi> = LazyLock::new(|| S2RConVarApi {
        find_convar: Some(find),
        hook_convar_change: Some(hook),
        unhook_convar_change: Some(unhook),
        query_client_convar_value: Some(query),
        send_multiple_convar_values: Some(send_batch),
        ..S2RConVarApi::default()
    });
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"S2RPlayerApi" => std::ptr::from_ref(&*PLAYER_API).cast(),
        b"S2RListenerApi" => std::ptr::from_ref(&LISTENER).cast(),
        b"S2RSchemaApi" => std::ptr::from_ref(&*SCHEMA).cast(),
        b"S2REventApi" => std::ptr::from_ref(&*EVENT).cast(),
        b"S2RCommandApi" => std::ptr::from_ref(&*COMMAND).cast(),
        b"S2RConsoleApi" => std::ptr::from_ref(&*CONSOLE).cast(),
        b"S2RTimerApi" => std::ptr::from_ref(&*TIMER).cast(),
        b"S2RConVarApi" => std::ptr::from_ref(&*CONVAR).cast(),
        b"S2REntityApi" => {
            static ENTITY: LazyLock<source2rust_abi::S2REntityApi> = LazyLock::new(source2rust_abi::S2REntityApi::default);
            std::ptr::from_ref(&*ENTITY).cast()
        }
        b"S2RTransmitApi" => {
            static TRANSMIT: std::sync::LazyLock<source2rust_abi::S2RTransmitApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RTransmitApi::default);
            std::ptr::from_ref(&*TRANSMIT).cast()
        }
        b"S2RKeyValuesApi" => {
            static KEYVALUES: std::sync::LazyLock<source2rust_abi::S2RKeyValuesApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RKeyValuesApi::default);
            (&*KEYVALUES as *const source2rust_abi::S2RKeyValuesApi).cast()
        }
        b"S2RTranslationApi" => {
            static API: std::sync::LazyLock<source2rust_abi::S2RTranslationApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RTranslationApi::default);
            (&*API as *const source2rust_abi::S2RTranslationApi).cast()
        }
        b"S2RNavMeshApi" => {
            static API: std::sync::LazyLock<source2rust_abi::S2RNavMeshApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RNavMeshApi::default);
            std::ptr::from_ref(&*API).cast()
        }
        b"S2RTraceApi" => {
            static TRACE: std::sync::LazyLock<source2rust_abi::S2RTraceApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RTraceApi::default);
            (&*TRACE as *const source2rust_abi::S2RTraceApi).cast()
        }
        b"S2RCustomHudApi" => {
            static CUSTOM_HUD: std::sync::LazyLock<source2rust_abi::S2RCustomHudApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RCustomHudApi::default);
            std::ptr::from_ref(&*CUSTOM_HUD).cast()
        }
        b"S2REngineApi" => {
            static ENGINE: std::sync::LazyLock<source2rust_abi::S2REngineApi> =
                std::sync::LazyLock::new(source2rust_abi::S2REngineApi::default);
            std::ptr::from_ref(&*ENGINE).cast()
        }
        b"S2RUserMessageApi" => {
            static USER_MESSAGE: std::sync::LazyLock<source2rust_abi::S2RUserMessageApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RUserMessageApi::default);
            std::ptr::from_ref(&*USER_MESSAGE).cast()
        }
        _ => std::ptr::null(),
    }
}

fn initialize() {
    source2rust_host::clear_host();
    let host = S2RHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&host) });
    ACCEPT.set(true);
    ERRORS.set(0);
    PLAYER.set(65);
}

struct Capture(Rc<Cell<u32>>);
impl Drop for Capture {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[test]
fn convar_batch_preserves_strings_and_rejects_embedded_nuls() {
    initialize();
    BATCH.take();
    let mut expected: Vec<_> = (0..1024).map(|i| (format!("batch_{i}"), i.to_string())).collect();
    expected[0].1.clear();
    expected[1023].1 = "value".repeat(2048);
    let pairs: Vec<_> = expected.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
    let player = CCSPlayerController::from_slot(0).unwrap();
    convars::send_multiple_values(&player, &pairs);
    assert_eq!(BATCH.take(), Some((0, expected)));

    use source2rust_host::convars::send_multiple_values;
    assert_eq!(send_multiple_values(0, &[]), Ok(()));
    assert_eq!(
        send_multiple_values(0, &[("valid", "1"), ("bad\0name", "2")]),
        Err(ApiError::InvalidString)
    );
    assert_eq!(send_multiple_values(0, &[("valid", "bad\0value")]), Err(ApiError::InvalidString));
    assert!(BATCH.take().is_none());

    ACCEPT.set(false);
    assert_eq!(send_multiple_values(0, &[("valid", "1")]), Err(ApiError::ConVarOperationFailed));
    BATCH.take();
    source2rust_host::clear_host();
}

#[test]
fn callback_failures_and_rejected_registrations_release_captures() {
    initialize();
    let drops = Rc::new(Cell::new(0));
    let capture = Capture(drops.clone());
    let convar = ConVar::find("example").unwrap();
    let hook = convar.on_change(move |_, old, new| {
        let _keep_alive = &capture;
        assert_eq!((old, new), ("1", "2"));
        panic!("callback failure");
    });
    let (callback, data, _) = CHANGE.with_borrow(|value| value.unwrap());
    unsafe { callback(1, c"1".as_ptr(), c"2".as_ptr(), data) };
    assert_eq!(ERRORS.get(), 1);
    assert_eq!(drops.get(), 0);
    assert!(hook.unhook());
    assert!(!hook.unhook());
    assert_eq!(drops.get(), 1);

    ACCEPT.set(false);
    let capture = Capture(drops.clone());
    assert!(
        source2rust_host::convars::hook_change(1, move |_, _, _| {
            let _keep_alive = &capture;
        })
        .is_err()
    );
    let capture = Capture(drops.clone());
    assert!(
        source2rust_host::convars::query_client_value(0, "cl_language", move |_, _, _, _| {
            let _keep_alive = &capture;
        })
        .is_err()
    );
    assert_eq!(drops.get(), 3);
    source2rust_host::clear_host();
}

#[test]
fn queries_do_not_return_a_replacement_player_and_release_on_cancellation() {
    initialize();
    let drops = Rc::new(Cell::new(0));
    let calls = Rc::new(Cell::new(0));
    let player = CCSPlayerController::from_slot(0).unwrap();
    let capture = Capture(drops.clone());
    let count = calls.clone();
    convars::query_client_value(&player, "cl_language", move |player, status, name, value| {
        let _keep_alive = &capture;
        assert!(player.is_none());
        assert_eq!(status, QueryCvarStatus::ValueIntact);
        assert_eq!((name, value), ("cl_language", "english"));
        count.set(count.get() + 1);
    });
    PLAYER.set(129);
    let (callback, data, release) = QUERY.take().unwrap();
    unsafe {
        callback(0, 0, c"cl_language".as_ptr(), c"english".as_ptr(), data);
        release(data);
    }
    assert_eq!(calls.get(), 1);
    assert_eq!(drops.get(), 1);

    let player = CCSPlayerController::from_slot(0).unwrap();
    let capture = Capture(drops.clone());
    convars::query_client_value(&player, "cl_language", move |player, status, _, _| {
        let _keep_alive = &capture;
        assert!(player.is_none());
        assert_eq!(status, QueryCvarStatus::Cancelled);
    });
    let (callback, data, release) = QUERY.take().unwrap();
    unsafe {
        callback(0, -1, c"cl_language".as_ptr(), c"".as_ptr(), data);
        release(data);
    }
    assert_eq!(drops.get(), 2);

    let capture = Capture(drops.clone());
    convars::query_client_value(&player, "cl_language", move |_, _, _, _| {
        let _keep_alive = &capture;
        panic!("unloaded plugin called");
    });
    let (_, data, release) = QUERY.take().unwrap();
    unsafe { release(data) };
    assert_eq!(drops.get(), 3);
    assert_eq!(ERRORS.get(), 0);
    source2rust_host::clear_host();
}
