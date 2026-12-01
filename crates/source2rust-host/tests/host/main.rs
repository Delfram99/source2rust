mod fixture;
mod native_access_tests;
mod nav_tests;
mod trace_tests;

use std::cell::Cell;
use std::ffi::{CStr, c_char, c_void};

use source2rust_abi::{API_VERSION, RSHostApi};
use source2rust_host::players::get_controller_handle;
use source2rust_host::schema::{
    SchemaObject, schema_class_exists, schema_get_bool, schema_get_class_size, schema_get_field_size, schema_get_float, schema_get_int,
    schema_get_offset, schema_has_field, schema_is_networked, schema_set_bool, schema_set_float, schema_set_int,
};
use source2rust_host::{ApiError, clear_host, init_host};

use fixture::{
    BOOL, CALLS, CHANGE, ENGINE_TASK_MODE, FAIL, FLOAT, HOST_TEST, INT, MISSING_INTERFACE, PAWN_HANDLE, TELEPORT, get_interface, host,
    missing_interface,
};

#[test]
fn optional_host_interfaces_obey_thread_and_host_lifetimes() {
    use source2rust_host::query_host_interface;

    let _host = HOST_TEST.lock().unwrap();

    clear_host();
    assert_eq!(query_host_interface(c"missing"), Err(ApiError::NotInitialized));
    assert!(unsafe { init_host(&host()) });

    assert_eq!(query_host_interface(c"missing"), Ok(None));
    let name = CStr::from_bytes_with_nul(source2rust_abi::IFACE_ENGINE).unwrap();
    assert!(query_host_interface(name).unwrap().is_some());

    std::thread::spawn(|| assert_eq!(query_host_interface(c"missing"), Err(ApiError::NotInitialized)))
        .join()
        .unwrap();

    clear_host();
    assert_eq!(query_host_interface(name), Err(ApiError::NotInitialized));
}

#[test]
fn typed_hooks_are_optional_on_existing_hosts() {
    use source2rust_host::{
        native_functions::{HookMode, HookResult},
        typed_hooks::{self, HookTarget},
    };

    let _host = HOST_TEST.lock().unwrap();
    clear_host();
    assert!(unsafe { init_host(&host()) });

    assert_eq!(
        typed_hooks::hook(0, HookTarget::All, HookMode::Pre, |_| HookResult::Continue).err(),
        Some(source2rust_host::ApiError::FunctionNotAvailable)
    );

    clear_host();
    assert_eq!(
        typed_hooks::hook(0, HookTarget::All, HookMode::Pre, |_| HookResult::Continue).err(),
        Some(source2rust_host::ApiError::NotInitialized)
    );
}

#[test]
fn engine_closures_release_on_rejection_cancellation_and_panic() {
    struct Captured(std::rc::Rc<Cell<usize>>);

    impl Drop for Captured {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    let _host = HOST_TEST.lock().unwrap();
    clear_host();
    assert!(unsafe { init_host(&host()) });

    let dropped = std::rc::Rc::new(Cell::new(0));
    for mode in 0..=2 {
        ENGINE_TASK_MODE.set(mode);
        let value = Captured(dropped.clone());
        let callback = move || {
            let _value = value;
            assert_eq!(mode, 2);
            panic!("callback panic must stay inside the host trampoline");
        };

        let result = if mode == 1 {
            source2rust_host::engine::next_world_update(callback)
        } else {
            source2rust_host::engine::next_frame(callback)
        };
        assert_eq!(result, if mode == 0 { Err(ApiError::EngineOperationFailed) } else { Ok(()) });
        assert_eq!(dropped.get(), mode as usize + 1);
    }

    clear_host();
}

#[test]
fn player_calls_preserve_optional_arguments_and_wide_counters() {
    use source2rust_host::players;

    let _host = HOST_TEST.lock().unwrap();
    clear_host();
    assert!(unsafe { init_host(&host()) });

    let controller = SchemaObject::from_entity(i32::MIN + 17);
    let pawn = SchemaObject::from_entity(i32::MIN + 18);
    players::set_pawn(&controller, Some(&pawn)).unwrap();
    assert_eq!(PAWN_HANDLE.get(), Some(i32::MIN + 18));
    players::set_pawn(&controller, None).unwrap();
    assert_eq!(PAWN_HANDLE.get(), None);

    let position = [128.0, -64.0, 32.0];
    let velocity = [0.0; 3];
    players::teleport(&controller, Some(&position), None, Some(&velocity)).unwrap();
    assert_eq!(TELEPORT.get(), [Some(position), None, Some(velocity)]);
    players::teleport(&controller, None, Some(&position), None).unwrap();
    assert_eq!(TELEPORT.get(), [None, Some(position), None]);
    assert_eq!(players::get_total_data(5, 1), Ok((1 << 40) + 11));
    assert_eq!(players::switch_weapon(&controller, &pawn), Ok(false));

    FAIL.set(true);
    assert_eq!(players::set_pawn(&controller, Some(&pawn)), Err(ApiError::EntityOperationFailed));
    assert_eq!(
        players::teleport(&controller, None, None, None),
        Err(ApiError::EntityOperationFailed)
    );
    FAIL.set(false);

    clear_host();
}

#[test]
fn game_extensions_are_optional_for_shared_plugins() {
    unsafe extern "C" fn shared_interfaces(name: *const c_char, version: i32) -> *const c_void {
        match unsafe { CStr::from_ptr(name) }.to_bytes() {
            b"RSCustomHudApi" | b"RSTraceApi" | b"RSNavMeshApi" | b"RSMenuApi" => core::ptr::null(),
            _ => unsafe { get_interface(name, version) },
        }
    }

    let _host = HOST_TEST.lock().unwrap();
    clear_host();
    assert!(unsafe {
        init_host(&RSHostApi {
            get_interface: shared_interfaces,
            ..host()
        })
    });
    assert_eq!(schema_get_offset("Example", "zero"), Ok(0));
    assert_eq!(
        source2rust_host::custom_hud::create("layout", None),
        Err(ApiError::FunctionNotAvailable)
    );
    assert_eq!(source2rust_host::nav_mesh::get_all_nav_areas(), Err(ApiError::FunctionNotAvailable));
    assert!(matches!(
        source2rust_host::trace::trace_shape([0.0; 3], [0.0; 3], None, Default::default()),
        Err(ApiError::FunctionNotAvailable)
    ));

    clear_host();
}

#[test]
fn lifecycle_and_thread_binding() {
    let _host = HOST_TEST.lock().unwrap();
    clear_host();
    let epoch = source2rust_host::host_epoch();
    assert_eq!(schema_get_int(0, "C", "f"), Err(ApiError::NotInitialized));

    for version in [-1, 0, API_VERSION as i32 + 1] {
        assert!(!unsafe { init_host(&RSHostApi { version, ..host() }) });
    }

    for name in [
        c"RSPlayerApi",
        c"RSListenerApi",
        c"RSSchemaApi",
        c"RSEventApi",
        c"RSCommandApi",
        c"RSConsoleApi",
        c"RSTimerApi",
        c"RSConVarApi",
        c"RSEntityApi",
        c"RSTransmitApi",
        c"RSUserMessageApi",
        c"RSEngineApi",
        c"RSKeyValuesApi",
        c"RSTranslationApi",
    ] {
        MISSING_INTERFACE.set(name);
        assert!(!unsafe {
            init_host(&RSHostApi {
                get_interface: missing_interface,
                ..host()
            })
        });
        assert_eq!(get_controller_handle(0), Err(ApiError::NotInitialized));
        assert_eq!(schema_get_int(0, "C", "f"), Err(ApiError::NotInitialized));
    }

    assert!(unsafe { init_host(&host()) });

    assert_eq!(get_controller_handle(0), Err(ApiError::FunctionNotAvailable));
    assert_eq!(
        source2rust_host::entities::spawn_entity_by_classname("info_target", None),
        Err(ApiError::FunctionNotAvailable)
    );
    assert!(!unsafe { init_host(&host()) });

    std::thread::spawn(|| {
        assert_eq!(get_controller_handle(0), Err(ApiError::NotInitialized));
        assert_eq!(schema_get_int(0, "C", "f"), Err(ApiError::NotInitialized));
        assert_eq!(schema_set_bool(0, "C", "f", true, true), Err(ApiError::NotInitialized));
    })
    .join()
    .unwrap();
    assert_eq!(source2rust_host::host_epoch(), epoch);

    clear_host();
    assert_ne!(source2rust_host::host_epoch(), epoch);
    assert_eq!(schema_get_bool(0, "C", "f"), Err(ApiError::NotInitialized));
    assert!(unsafe { init_host(&host()) });

    assert_ne!(source2rust_host::host_epoch(), epoch);

    clear_host();
}

#[test]
fn scalar_access_preserves_values_and_reports_failures() {
    let _host = HOST_TEST.lock().unwrap();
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
    INT.set(0);
    FLOAT.set(0.0);
    BOOL.set(0);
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
    for result in [
        schema_set_int(handle, "CBaseEntity", "test_field", 42, true),
        schema_set_float(handle, "CBaseEntity", "test_field", 1.5, true),
        schema_set_bool(handle, "CBaseEntity", "test_field", true, true),
    ] {
        assert_eq!(result, Err(ApiError::SchemaAccessFailed));
    }

    assert_eq!((INT.get(), FLOAT.get(), BOOL.get()), (0, 0.0, 0));
    FAIL.set(false);

    clear_host();
}

#[test]
fn metadata_distinguishes_missing_fields_zero_offsets_and_query_failures() {
    let _host = HOST_TEST.lock().unwrap();
    clear_host();
    assert!(unsafe { init_host(&host()) });

    assert_eq!(schema_class_exists("Example"), Ok(true));
    assert_eq!(schema_class_exists("Missing"), Ok(false));
    assert_eq!(schema_get_class_size("Example"), Ok(131072));
    assert_eq!(schema_get_class_size("Missing"), Err(ApiError::SchemaAccessFailed));

    assert_eq!(schema_get_offset("Example", "zero"), Ok(0));
    assert_eq!(schema_get_offset("Example", "wide"), Ok(70000));
    assert_eq!(schema_get_field_size("Example", "zero"), Ok(8));
    assert_eq!(schema_has_field("Example", "zero"), Ok(true));
    assert_eq!(schema_has_field("Example", "missing"), Ok(false));
    assert_eq!(schema_has_field("Missing", "zero"), Ok(false));
    assert_eq!(schema_get_offset("Example", "missing"), Err(ApiError::SchemaAccessFailed));
    assert_eq!(schema_get_field_size("Example", "missing"), Err(ApiError::SchemaAccessFailed));

    assert_eq!(schema_is_networked("Example", "zero"), Ok(false));
    assert_eq!(schema_is_networked("Example", "wide"), Ok(true));
    assert_eq!(schema_is_networked("Example", "missing"), Err(ApiError::SchemaAccessFailed));

    assert_eq!(schema_class_exists(""), Err(ApiError::InvalidString));
    assert_eq!(schema_has_field("Example", "bad\0field"), Err(ApiError::InvalidString));

    FAIL.set(true);
    assert_eq!(schema_class_exists("Example"), Err(ApiError::SchemaAccessFailed));
    assert_eq!(schema_has_field("Example", "zero"), Err(ApiError::SchemaAccessFailed));
    assert_eq!(schema_is_networked("Example", "zero"), Err(ApiError::SchemaAccessFailed));
    FAIL.set(false);

    clear_host();
    assert_eq!(schema_get_class_size("Example"), Err(ApiError::NotInitialized));
}
