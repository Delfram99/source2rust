use std::ffi::{CStr, c_char, c_void};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, mpsc};
use std::time::Duration;

use source2rust_abi::*;
use source2rust_sdk::prelude::*;

static STOP: Mutex<Option<mpsc::Sender<()>>> = Mutex::new(None);
static STOP_RECEIVED: AtomicBool = AtomicBool::new(false);
static WORK_FINISHED: AtomicBool = AtomicBool::new(false);
static LOAD_SUCCEEDS: AtomicBool = AtomicBool::new(true);

plugin! {
    name: "Async lifecycle test",
    version: "1",
    author: "Source2Rust",
    description: "Exercises plugin task cleanup",

    fn on_load() -> bool {
        let (sender, receiver) = mpsc::channel();
        *STOP.lock().unwrap() = Some(sender);
        tasks::run_blocking(move || {
            STOP_RECEIVED.store(receiver.recv_timeout(Duration::from_secs(2)).is_ok(), Ordering::SeqCst);
            WORK_FINISHED.store(true, Ordering::SeqCst);
        });
        LOAD_SUCCEEDS.load(Ordering::SeqCst)
    }

    fn on_unload() {
        let _ = STOP.lock().unwrap().take().unwrap().send(());
        // Runtime cleanup must still run if the user's unload callback panics.
        panic!("test unload panic");
    }
}

unsafe extern "C" {
    fn s2r_get_plugin_api(version: u32) -> *const S2RPluginApi;
}

unsafe extern "C" fn register(_: i32, _: *const c_void, _: i32) -> bool {
    true
}

unsafe extern "C" fn log(_: u32, _: *const c_char) {}

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    let name = unsafe { CStr::from_ptr(name) }.to_bytes();
    if name == b"S2RListenerApi" {
        static API: LazyLock<S2RListenerApi> = LazyLock::new(|| S2RListenerApi {
            register_listener_with_priority: Some(register),
            register_listener: None,
            unregister_listener: None,
        });
        return std::ptr::from_ref(&*API).cast();
    }
    macro_rules! interfaces {
        ($($api:ident),* $(,)?) => {$(
            if name == stringify!($api).as_bytes() {
                static API: LazyLock<$api> = LazyLock::new($api::default);
                return std::ptr::from_ref(&*API).cast();
            }
        )*};
    }
    interfaces!(
        S2RPlayerApi,
        S2RSchemaApi,
        S2REventApi,
        S2RCommandApi,
        S2RConsoleApi,
        S2RTimerApi,
        S2RConVarApi,
        S2REntityApi,
        S2RTransmitApi,
        S2RUserMessageApi,
        S2REngineApi,
        S2RKeyValuesApi,
        S2RCustomHudApi,
        S2RTraceApi,
        S2RNavMeshApi,
        S2RTranslationApi,
    );
    std::ptr::null()
}

#[test]
fn unload_can_signal_blocking_work_and_joins_it_even_after_failed_load_or_panic() {
    let host = S2RHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };
    let api = unsafe { &*s2r_get_plugin_api(API_VERSION) };
    // Reuse the same library state, as Linux can do after dlclose, without clearing its host tables.
    for success in [true, false] {
        STOP_RECEIVED.store(false, Ordering::SeqCst);
        WORK_FINISHED.store(false, Ordering::SeqCst);
        LOAD_SUCCEEDS.store(success, Ordering::SeqCst);
        assert_eq!(unsafe { api.on_load.unwrap()(&host) }, success);
        unsafe { api.on_unload.unwrap()() };
        assert!(STOP_RECEIVED.load(Ordering::SeqCst));
        assert!(WORK_FINISHED.load(Ordering::SeqCst));
    }
    source2rust_sdk::__host::clear_host();
}
