mod common;

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_void};
use std::rc::Rc;
use std::sync::LazyLock;

use source2rust_abi::*;
use source2rust_cs2::prelude::*;

type Change = (RSConVarChangeCallback, *mut c_void, RSConVarDrop);
type Query = (RSConVarQueryCallback, *mut c_void, RSConVarDrop);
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

unsafe extern "C" fn hook(_: u64, call: RSConVarChangeCallback, data: *mut c_void, release: RSConVarDrop) -> usize {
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

unsafe extern "C" fn query(_: i32, name: *const c_char, call: RSConVarQueryCallback, data: *mut c_void, release: RSConVarDrop) -> bool {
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
    static PLAYER_API: std::sync::LazyLock<RSPlayerApi> = std::sync::LazyLock::new(|| RSPlayerApi {
        get_controller_handle: Some(player),
        change_team: None,
        ..Default::default()
    });
    static LISTENER: RSListenerApi = RSListenerApi {
        unregister_listener: None,
        register_listener_with_priority: None,
    };
    static SCHEMA: LazyLock<RSSchemaApi> = LazyLock::new(RSSchemaApi::default);
    static EVENT: LazyLock<RSEventApi> = LazyLock::new(RSEventApi::default);
    static COMMAND: LazyLock<RSCommandApi> = LazyLock::new(RSCommandApi::default);
    static CONSOLE: LazyLock<RSConsoleApi> = LazyLock::new(RSConsoleApi::default);
    static TIMER: LazyLock<RSTimerApi> = LazyLock::new(RSTimerApi::default);
    static CONVAR: LazyLock<RSConVarApi> = LazyLock::new(|| RSConVarApi {
        find_convar: Some(find),
        hook_convar_change: Some(hook),
        unhook_convar_change: Some(unhook),
        query_client_convar_value: Some(query),
        send_multiple_convar_values: Some(send_batch),
        ..RSConVarApi::default()
    });
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"RSPlayerApi" => std::ptr::from_ref(&*PLAYER_API).cast(),
        b"RSListenerApi" => std::ptr::from_ref(&LISTENER).cast(),
        b"RSSchemaApi" => std::ptr::from_ref(&*SCHEMA).cast(),
        b"RSEventApi" => std::ptr::from_ref(&*EVENT).cast(),
        b"RSCommandApi" => std::ptr::from_ref(&*COMMAND).cast(),
        b"RSConsoleApi" => std::ptr::from_ref(&*CONSOLE).cast(),
        b"RSTimerApi" => std::ptr::from_ref(&*TIMER).cast(),
        b"RSConVarApi" => std::ptr::from_ref(&*CONVAR).cast(),
        b"RSEntityApi" => {
            static ENTITY: LazyLock<source2rust_abi::RSEntityApi> = LazyLock::new(source2rust_abi::RSEntityApi::default);
            std::ptr::from_ref(&*ENTITY).cast()
        }
        b"RSTransmitApi" => {
            static TRANSMIT: std::sync::LazyLock<source2rust_abi::RSTransmitApi> =
                std::sync::LazyLock::new(source2rust_abi::RSTransmitApi::default);
            std::ptr::from_ref(&*TRANSMIT).cast()
        }
        b"RSKeyValuesApi" => {
            static KEYVALUES: std::sync::LazyLock<source2rust_abi::RSKeyValuesApi> =
                std::sync::LazyLock::new(source2rust_abi::RSKeyValuesApi::default);
            (&*KEYVALUES as *const source2rust_abi::RSKeyValuesApi).cast()
        }
        b"RSTranslationApi" => {
            static API: std::sync::LazyLock<source2rust_abi::RSTranslationApi> =
                std::sync::LazyLock::new(source2rust_abi::RSTranslationApi::default);
            (&*API as *const source2rust_abi::RSTranslationApi).cast()
        }
        b"RSNavMeshApi" => {
            static API: std::sync::LazyLock<source2rust_abi::RSNavMeshApi> =
                std::sync::LazyLock::new(source2rust_abi::RSNavMeshApi::default);
            std::ptr::from_ref(&*API).cast()
        }
        b"RSTraceApi" => {
            static TRACE: std::sync::LazyLock<source2rust_abi::RSTraceApi> = std::sync::LazyLock::new(source2rust_abi::RSTraceApi::default);
            (&*TRACE as *const source2rust_abi::RSTraceApi).cast()
        }
        b"RSCustomHudApi" => {
            static CUSTOM_HUD: std::sync::LazyLock<source2rust_abi::RSCustomHudApi> =
                std::sync::LazyLock::new(source2rust_abi::RSCustomHudApi::default);
            std::ptr::from_ref(&*CUSTOM_HUD).cast()
        }
        b"RSEngineApi" => {
            static ENGINE: std::sync::LazyLock<source2rust_abi::RSEngineApi> =
                std::sync::LazyLock::new(source2rust_abi::RSEngineApi::default);
            std::ptr::from_ref(&*ENGINE).cast()
        }
        b"RSUserMessageApi" => {
            static USER_MESSAGE: std::sync::LazyLock<source2rust_abi::RSUserMessageApi> =
                std::sync::LazyLock::new(source2rust_abi::RSUserMessageApi::default);
            std::ptr::from_ref(&*USER_MESSAGE).cast()
        }
        name => common::core_service(name),
    }
}

fn initialize() {
    source2rust_host::clear_host();
    let host = RSHostApi {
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
