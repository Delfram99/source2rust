use std::cell::RefCell;
use std::ffi::{CStr, c_char, c_void};
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, mpsc};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use source2rust_abi::*;
use source2rust_sdk::prelude::*;

static STOP: Mutex<Option<mpsc::Sender<()>>> = Mutex::new(None);
static STOP_RECEIVED: AtomicBool = AtomicBool::new(false);
static WORK_FINISHED: AtomicBool = AtomicBool::new(false);
static LOAD_SUCCEEDS: AtomicBool = AtomicBool::new(true);
static LOAD_HOT: AtomicBool = AtomicBool::new(false);
static UNLOAD_HOT: AtomicBool = AtomicBool::new(false);

type Queued = (RSEngineTaskFn, *mut c_void, RSEngineTaskFn);

thread_local! {
    static PHASE_TASKS: RefCell<[Vec<Queued>; 2]> = const { RefCell::new([Vec::new(), Vec::new()]) };
}

unsafe extern "C" fn frame_task(call: RSEngineTaskFn, data: *mut c_void, release: RSEngineTaskFn) -> bool {
    PHASE_TASKS.with_borrow_mut(|queues| queues[0].push((call, data, release)));
    true
}

unsafe extern "C" fn world_task(call: RSEngineTaskFn, data: *mut c_void, release: RSEngineTaskFn) -> bool {
    PHASE_TASKS.with_borrow_mut(|queues| queues[1].push((call, data, release)));
    true
}

fn check_game_thread_scheduling() {
    for world in [false, true] {
        let called = std::sync::Arc::new(AtomicBool::new(false));
        let seen = called.clone();
        let mut future = Box::pin(source2rust_runtime::tasks::on_game_thread(world, move || {
            seen.store(true, Ordering::SeqCst);
            42
        }));

        let mut cx = Context::from_waker(Waker::noop());
        assert_eq!(future.as_mut().poll(&mut cx), Poll::Pending);
        source2rust_runtime::tasks::dispatch(world);
        assert!(
            !called.load(Ordering::SeqCst),
            "A later runtime listener must not run next-phase work in this frame"
        );

        let queued = PHASE_TASKS.with_borrow_mut(|queues| std::mem::take(&mut queues[usize::from(world)]));
        assert_eq!(queued.len(), 1);
        for (call, data, release) in queued {
            unsafe {
                call(data);
                release(data);
            }
        }
        assert_eq!(future.as_mut().poll(&mut cx), Poll::Ready(42));
    }
}

plugin! {
    name: "Async lifecycle test",
    version: "1",
    author: "Source2Rust",
    description: "Exercises plugin task cleanup",

    fn on_load(hot_reload: bool) -> bool {
        LOAD_HOT.store(hot_reload, Ordering::SeqCst);
        let (sender, receiver) = mpsc::channel();
        *STOP.lock().unwrap() = Some(sender);
        tasks::run_blocking(move || {
            STOP_RECEIVED.store(receiver.recv_timeout(Duration::from_secs(2)).is_ok(), Ordering::SeqCst);
            WORK_FINISHED.store(true, Ordering::SeqCst);
        });
        LOAD_SUCCEEDS.load(Ordering::SeqCst)
    }

    fn on_unload(hot_reload: bool) {
        UNLOAD_HOT.store(hot_reload, Ordering::SeqCst);
        let _ = STOP.lock().unwrap().take().unwrap().send(());
        // Runtime cleanup must still run if the user's unload callback panics.
        panic!("test unload panic");
    }
}

unsafe extern "C" {
    fn rs_plugin_entry() -> *const RSPluginApi;
}

unsafe extern "C" fn register(_: i32, _: *const c_void, _: i32) -> bool {
    true
}

unsafe extern "C" fn log(_: u32, _: *const c_char) {}

unsafe extern "C" fn interface(name: *const c_char, version: i32) -> *const c_void {
    // The plugin must request its own SDK revision even when the host is newer.
    if version != API_VERSION as i32 {
        return std::ptr::null();
    }

    // SAFETY: The SDK supplies a NUL-terminated interface name for this call.
    let name = unsafe { CStr::from_ptr(name) }.to_bytes();
    if name == b"RSListenerApi" {
        static API: LazyLock<RSListenerApi> = LazyLock::new(|| RSListenerApi {
            register_listener_with_priority: Some(register),
            unregister_listener: None,
        });
        return std::ptr::from_ref(&*API).cast();
    }
    if name == b"RSEngineApi" {
        static API: LazyLock<RSEngineApi> = LazyLock::new(|| RSEngineApi {
            next_frame: Some(frame_task),
            next_world_update: Some(world_task),
            ..Default::default()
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
        RSPlayerApi,
        RSSchemaApi,
        RSEventApi,
        RSCommandApi,
        RSConsoleApi,
        RSLogApi,
        RSAdminApi,
        RSGameDataApi,
        RSInterfaceApi,
        RSNativeFunctionApi,
        RSTypedHookApi,
        RSTimerApi,
        RSConVarApi,
        RSEntityApi,
        RSTransmitApi,
        RSUserMessageApi,
        RSKeyValuesApi,
        RSCustomHudApi,
        RSTraceApi,
        RSNavMeshApi,
        RSTranslationApi,
    );
    std::ptr::null()
}

#[test]
fn unload_can_signal_blocking_work_and_joins_it_even_after_failed_load_or_panic() {
    let host = RSHostApi {
        version: API_VERSION as i32 + 1,
        get_interface: interface,
        log,
    };
    // SAFETY: The local plugin! entry exports a static lifecycle table.
    let api = unsafe { rs_plugin_entry().as_ref() }.expect("missing plugin API");
    assert_eq!(api.version, API_VERSION);
    assert_eq!(api.struct_size as usize, size_of::<RSPluginApi>());

    // Reuse the same library state, as Linux can do after dlclose.
    for (success, hot_reload) in [(true, false), (false, false), (true, true), (false, true)] {
        STOP_RECEIVED.store(false, Ordering::SeqCst);
        WORK_FINISHED.store(false, Ordering::SeqCst);
        LOAD_SUCCEEDS.store(success, Ordering::SeqCst);
        LOAD_HOT.store(!hot_reload, Ordering::SeqCst);
        UNLOAD_HOT.store(!hot_reload, Ordering::SeqCst);
        assert_eq!(unsafe { api.on_load.unwrap()(&host, hot_reload) }, success);
        assert_eq!(LOAD_HOT.load(Ordering::SeqCst), hot_reload);

        if success {
            check_game_thread_scheduling();
        }
        unsafe { api.on_unload.unwrap()(hot_reload) };
        assert_eq!(UNLOAD_HOT.load(Ordering::SeqCst), hot_reload);
        assert!(STOP_RECEIVED.load(Ordering::SeqCst));
        assert!(WORK_FINISHED.load(Ordering::SeqCst));
        assert!(source2rust_sdk::__host::is_initialized(), "Capture destructors still need the host");
        unsafe { api.on_finalize.unwrap()() };
        assert!(!source2rust_sdk::__host::is_initialized());
        assert_eq!(
            source2rust_sdk::__host::schema::schema_get_class_size("Example"),
            Err(source2rust_sdk::ApiError::NotInitialized)
        );
    }
}
