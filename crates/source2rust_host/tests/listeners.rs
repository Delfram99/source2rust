use std::cell::Cell;
use std::ffi::{CStr, c_char, c_void};

use source2rust_abi::{API_VERSION, LISTENER_ON_ENTITY_SPAWNED, S2RHostApi, S2RListenerApi, S2RSchemaApi};
use source2rust_host::{ApiError, clear_host, events::listeners::*, init_host};

thread_local! {
    static LAST_CALL: Cell<(i32, usize, i32)> = const { Cell::new((-1, 0, 0)) };
    static RETURN_VALUE: Cell<bool> = const { Cell::new(true) };
}

unsafe extern "C" fn register(id: i32, callback: *const c_void) -> bool {
    LAST_CALL.set((id, callback as usize, 0));
    RETURN_VALUE.get()
}

unsafe extern "C" fn unregister(id: i32, callback: *const c_void) -> bool {
    LAST_CALL.set((id, callback as usize, -1));
    RETURN_VALUE.get()
}

unsafe extern "C" fn register_with_priority(id: i32, callback: *const c_void, priority: i32) -> bool {
    LAST_CALL.set((id, callback as usize, priority));
    RETURN_VALUE.get()
}

static LISTENER: S2RListenerApi = S2RListenerApi {
    register_listener: Some(register),
    unregister_listener: Some(unregister),
    register_listener_with_priority: Some(register_with_priority),
};

static SCHEMA: S2RSchemaApi = S2RSchemaApi {
    schema_get_int: None,
    schema_get_float: None,
    schema_get_bool: None,
    schema_set_int: None,
    schema_set_float: None,
    schema_set_bool: None,
};

unsafe extern "C" fn get_interface(name: *const c_char, version: i32) -> *const c_void {
    assert_eq!(version, 1);
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"S2RSchemaApi" => (&raw const SCHEMA).cast(),
        b"S2RListenerApi" => (&raw const LISTENER).cast(),
        _ => std::ptr::null(),
    }
}

unsafe extern "C" fn no_log(_: u32, _: *const c_char) {}
unsafe extern "C" fn on_spawned(_: i32, _: *const c_char) {}

fn host() -> S2RHostApi {
    S2RHostApi {
        version: API_VERSION as i32,
        get_interface,
        log: no_log,
    }
}

#[test]
fn listener_calls_forward_arguments_and_results() {
    clear_host();
    let callback = on_spawned as *const c_void;
    let id = LISTENER_ON_ENTITY_SPAWNED;
    assert_eq!(unsafe { register_listener(id, callback) }, Err(ApiError::NotInitialized));
    assert!(unsafe { init_host(&host()) });

    for result in [true, false] {
        RETURN_VALUE.set(result);
        assert_eq!(unsafe { register_listener(id, callback) }, Ok(result));
        assert_eq!(LAST_CALL.get(), (id, callback as usize, 0));
        assert_eq!(unsafe { register_listener_with_priority(id, callback, 17) }, Ok(result));
        assert_eq!(LAST_CALL.get(), (id, callback as usize, 17));
        assert_eq!(unsafe { unregister_listener(id, callback) }, Ok(result));
        assert_eq!(LAST_CALL.get(), (id, callback as usize, -1));
    }

    clear_host();
    assert_eq!(unsafe { unregister_listener(id, callback) }, Err(ApiError::NotInitialized));
    assert_eq!(
        unsafe { register_listener_with_priority(id, callback, 0) },
        Err(ApiError::NotInitialized)
    );
}

#[test]
fn missing_listener_table_does_not_partially_initialize_host() {
    unsafe extern "C" fn missing(name: *const c_char, version: i32) -> *const c_void {
        if unsafe { CStr::from_ptr(name) } == c"S2RListenerApi" {
            std::ptr::null()
        } else {
            unsafe { get_interface(name, version) }
        }
    }

    clear_host();
    assert!(!unsafe {
        init_host(&S2RHostApi {
            get_interface: missing,
            ..host()
        })
    });
    assert_eq!(source2rust_host::schema::schema_get_int(0, "C", "f"), Err(ApiError::NotInitialized));
    assert!(unsafe { init_host(&host()) });
    clear_host();
}
