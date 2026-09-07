use std::cell::Cell;
use std::ffi::{CStr, c_char, c_void};

use source2rust_abi::{API_VERSION, S2RHostApi, S2RListenerApi, S2RSchemaApi};
use source2rust_host::{ApiError, clear_host, init_host, schema::*};

thread_local! {
    static INT: Cell<i32> = const { Cell::new(0) };
    static FLOAT: Cell<f32> = const { Cell::new(0.0) };
    static BOOL: Cell<u8> = const { Cell::new(0) };
    static CHANGE: Cell<bool> = const { Cell::new(false) };
    static CALLS: Cell<usize> = const { Cell::new(0) };
    static FAIL: Cell<bool> = const { Cell::new(false) };
}

unsafe fn check_arguments(handle: i32, class: *const c_char, field: *const c_char) {
    assert_eq!(handle, i32::MIN + 17);
    assert_eq!(unsafe { CStr::from_ptr(class) }, c"CBaseEntity");
    assert_eq!(unsafe { CStr::from_ptr(field) }, c"test_field");
    CALLS.set(CALLS.get() + 1);
}

macro_rules! callbacks {
    ($get:ident, $set:ident, $ty:ty, $state:ident) => {
        unsafe extern "C" fn $get(handle: i32, class: *const c_char, field: *const c_char, out: *mut $ty) -> bool {
            unsafe { check_arguments(handle, class, field) };
            if FAIL.get() {
                return false;
            }
            unsafe { out.write($state.get()) };
            true
        }
        unsafe extern "C" fn $set(handle: i32, class: *const c_char, field: *const c_char, value: $ty, change: bool) -> bool {
            unsafe { check_arguments(handle, class, field) };
            if FAIL.get() {
                return false;
            }
            $state.set(value);
            CHANGE.set(change);
            true
        }
    };
}

callbacks!(get_int, set_int, i32, INT);
callbacks!(get_float, set_float, f32, FLOAT);
callbacks!(get_bool, set_bool, u8, BOOL);

static SCHEMA: S2RSchemaApi = S2RSchemaApi {
    schema_get_int: Some(get_int),
    schema_get_float: Some(get_float),
    schema_get_bool: Some(get_bool),
    schema_set_int: Some(set_int),
    schema_set_float: Some(set_float),
    schema_set_bool: Some(set_bool),
};

static LISTENER: S2RListenerApi = S2RListenerApi {
    register_listener: None,
    unregister_listener: None,
    register_listener_with_priority: None,
};

unsafe extern "C" fn get_interface(name: *const c_char, version: i32) -> *const c_void {
    assert_eq!(version, API_VERSION as i32);
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"S2RSchemaApi" => (&raw const SCHEMA).cast(),
        b"S2RListenerApi" => (&raw const LISTENER).cast(),
        _ => core::ptr::null(),
    }
}

unsafe extern "C" fn no_interface(_: *const c_char, _: i32) -> *const c_void {
    core::ptr::null()
}

unsafe extern "C" fn no_log(_: u32, _: *const c_char) {}

fn host() -> S2RHostApi {
    S2RHostApi {
        version: API_VERSION as i32,
        get_interface,
        log: no_log,
    }
}

#[test]
fn lifecycle_and_thread_binding() {
    clear_host();
    assert_eq!(schema_get_int(0, "C", "f"), Err(ApiError::NotInitialized));
    for version in [-1, 0, API_VERSION as i32 + 1] {
        assert!(!unsafe { init_host(&S2RHostApi { version, ..host() }) });
    }
    assert!(!unsafe {
        init_host(&S2RHostApi {
            get_interface: no_interface,
            ..host()
        })
    });
    assert!(unsafe { init_host(&host()) });
    assert!(!unsafe { init_host(&host()) });
    std::thread::spawn(|| {
        assert_eq!(schema_get_int(0, "C", "f"), Err(ApiError::NotInitialized));
        assert_eq!(schema_set_bool(0, "C", "f", true, true), Err(ApiError::NotInitialized));
    })
    .join()
    .unwrap();
    clear_host();
    assert_eq!(schema_get_bool(0, "C", "f"), Err(ApiError::NotInitialized));
    assert!(unsafe { init_host(&host()) });
    clear_host();
}

#[test]
fn scalar_roundtrips_and_network_flag() {
    clear_host();
    assert!(unsafe { init_host(&host()) });
    let handle = i32::MIN + 17;
    for change in [false, true] {
        for value in [i32::MIN, -1, 0, i32::MAX] {
            schema_set_int(handle, "CBaseEntity", "test_field", value, change).unwrap();
            assert_eq!(schema_get_int(handle, "CBaseEntity", "test_field"), Ok(value));
            assert_eq!(CHANGE.get(), change);
        }
        for bits in [0, 0x80000000, 0x42f68000, 0x7f800000, 0x7fc01234] {
            schema_set_float(handle, "CBaseEntity", "test_field", f32::from_bits(bits), change).unwrap();
            assert_eq!(schema_get_float(handle, "CBaseEntity", "test_field").unwrap().to_bits(), bits);
            assert_eq!(CHANGE.get(), change);
        }
        for value in [false, true] {
            schema_set_bool(handle, "CBaseEntity", "test_field", value, change).unwrap();
            assert_eq!(schema_get_bool(handle, "CBaseEntity", "test_field"), Ok(value));
            assert_eq!(BOOL.get(), u8::from(value));
            assert_eq!(CHANGE.get(), change);
        }
    }
    BOOL.set(255);
    assert_eq!(schema_get_bool(handle, "CBaseEntity", "test_field"), Ok(true));
    let calls = CALLS.get();
    for (class, field) in [("", "f"), ("C", ""), ("C\0bad", "f"), ("C", "f\0bad")] {
        assert_eq!(schema_get_int(handle, class, field), Err(ApiError::InvalidString));
        assert_eq!(schema_set_int(handle, class, field, 42, true), Err(ApiError::InvalidString));
    }
    assert_eq!(CALLS.get(), calls);
    clear_host();
}

#[test]
fn native_failures_are_distinct_from_zero_and_false() {
    clear_host();
    assert!(unsafe { init_host(&host()) });
    let handle = i32::MIN + 17;
    schema_set_int(handle, "CBaseEntity", "test_field", 0, false).unwrap();
    schema_set_float(handle, "CBaseEntity", "test_field", 0.0, false).unwrap();
    schema_set_bool(handle, "CBaseEntity", "test_field", false, false).unwrap();

    assert_eq!(schema_get_int(handle, "CBaseEntity", "test_field"), Ok(0));
    assert_eq!(schema_get_float(handle, "CBaseEntity", "test_field"), Ok(0.0));
    assert_eq!(schema_get_bool(handle, "CBaseEntity", "test_field"), Ok(false));

    FAIL.set(true);
    assert_eq!(
        schema_get_int(handle, "CBaseEntity", "test_field"),
        Err(ApiError::SchemaAccessFailed)
    );
    assert_eq!(
        schema_get_float(handle, "CBaseEntity", "test_field"),
        Err(ApiError::SchemaAccessFailed)
    );
    assert_eq!(
        schema_get_bool(handle, "CBaseEntity", "test_field"),
        Err(ApiError::SchemaAccessFailed)
    );
    assert_eq!(
        schema_set_int(handle, "CBaseEntity", "test_field", 42, true),
        Err(ApiError::SchemaAccessFailed)
    );
    assert_eq!(
        schema_set_float(handle, "CBaseEntity", "test_field", 1.5, true),
        Err(ApiError::SchemaAccessFailed)
    );
    assert_eq!(
        schema_set_bool(handle, "CBaseEntity", "test_field", true, true),
        Err(ApiError::SchemaAccessFailed)
    );
    FAIL.set(false);

    assert_eq!(schema_get_int(handle, "CBaseEntity", "test_field"), Ok(0));
    assert_eq!(schema_get_float(handle, "CBaseEntity", "test_field"), Ok(0.0));
    assert_eq!(schema_get_bool(handle, "CBaseEntity", "test_field"), Ok(false));
    assert!(!CHANGE.get());
    clear_host();
}

#[test]
fn missing_callback_is_reported() {
    static MISSING: S2RSchemaApi = S2RSchemaApi {
        schema_set_int: None,
        ..SCHEMA
    };
    unsafe extern "C" fn incomplete(name: *const c_char, version: i32) -> *const c_void {
        if unsafe { CStr::from_ptr(name) } == c"S2RSchemaApi" {
            (&raw const MISSING).cast()
        } else {
            unsafe { get_interface(name, version) }
        }
    }
    clear_host();
    assert!(unsafe {
        init_host(&S2RHostApi {
            get_interface: incomplete,
            ..host()
        })
    });
    assert_eq!(schema_set_int(0, "C", "f", 1, false), Err(ApiError::FunctionNotAvailable));
    assert_eq!(
        unsafe { source2rust_host::events::listeners::register_listener(0, core::ptr::null()) },
        Err(ApiError::FunctionNotAvailable)
    );
    clear_host();
}
