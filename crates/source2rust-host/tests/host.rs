use std::cell::Cell;
use std::ffi::{CStr, c_char, c_void};
use std::sync::{LazyLock, Mutex};

use source2rust_abi::{API_VERSION, S2RHostApi};

use source2rust_abi::S2RPlayerApi;

use source2rust_abi::S2RListenerApi;

use source2rust_abi::{S2RSchemaApi, S2RSchemaObject};

use source2rust_abi::S2REventApi;

use source2rust_abi::S2RCommandApi;

use source2rust_abi::S2RConsoleApi;
use source2rust_host::players::get_controller_handle;
use source2rust_host::{ApiError, clear_host, init_host, schema::*};

// Host initialization also publishes schema metadata shared with background threads.
static HOST_TEST: Mutex<()> = Mutex::new(());

thread_local! {
    static INT: Cell<i32> = const { Cell::new(0) };
    static FLOAT: Cell<f32> = const { Cell::new(0.0) };
    static BOOL: Cell<u8> = const { Cell::new(0) };
    static CHANGE: Cell<bool> = const { Cell::new(false) };
    static CALLS: Cell<usize> = const { Cell::new(0) };
    static FAIL: Cell<bool> = const { Cell::new(false) };
    static MISSING_INTERFACE: Cell<&'static CStr> = const { Cell::new(c"S2RPlayerApi") };
    static ENGINE_TASK_MODE: Cell<u8> = const { Cell::new(0) };
    static PAWN_HANDLE: Cell<Option<i32>> = const { Cell::new(None) };
    static TELEPORT: Cell<[Option<[f32; 3]>; 3]> = const { Cell::new([None; 3]) };
}

unsafe extern "C" fn set_pawn(object: *const S2RSchemaObject, pawn: *const S2RSchemaObject) -> bool {
    PAWN_HANDLE.set(unsafe { pawn.as_ref() }.map(|pawn| pawn.entity_handle));
    unsafe { (*object).entity_handle == i32::MIN + 17 && !FAIL.get() }
}

unsafe extern "C" fn teleport(object: *const S2RSchemaObject, position: *const f32, angles: *const f32, velocity: *const f32) -> bool {
    TELEPORT.set([position, angles, velocity].map(|value| unsafe { value.cast::<[f32; 3]>().as_ref() }.copied()));
    unsafe { (*object).entity_handle == i32::MIN + 17 && !FAIL.get() }
}

unsafe extern "C" fn total_data(slot: i32, flow: i32) -> u64 {
    (1 << 40) + (slot * 2 + flow) as u64
}

unsafe extern "C" fn switch_weapon(_: *const S2RSchemaObject, _: *const S2RSchemaObject) -> bool {
    false
}

unsafe extern "C" fn engine_task(
    call: source2rust_abi::S2REngineTaskFn,
    data: *mut c_void,
    release: source2rust_abi::S2REngineTaskFn,
) -> bool {
    match ENGINE_TASK_MODE.get() {
        0 => false,
        1 => {
            unsafe { release(data) };
            true
        }
        _ => {
            unsafe {
                call(data);
                release(data)
            };
            true
        }
    }
}

unsafe fn check_arguments(object: *const S2RSchemaObject, class: *const c_char, field: *const c_char) {
    let object = unsafe { &*object };
    assert_eq!(object.entity_handle, i32::MIN + 17);
    assert_eq!(object.path_length, 0);
    assert_eq!(unsafe { CStr::from_ptr(class) }, c"CBaseEntity");
    assert_eq!(unsafe { CStr::from_ptr(field) }, c"test_field");
    CALLS.set(CALLS.get() + 1);
}

macro_rules! callbacks {
    ($get:ident, $set:ident, $ty:ty, $state:ident) => {
        unsafe extern "C" fn $get(object: *const S2RSchemaObject, class: *const c_char, field: *const c_char, out: *mut $ty) -> bool {
            unsafe { check_arguments(object, class, field) };
            if FAIL.get() {
                return false;
            }
            unsafe { out.write($state.get()) };
            true
        }
        unsafe extern "C" fn $set(
            object: *const S2RSchemaObject,
            class: *const c_char,
            field: *const c_char,
            value: $ty,
            change: bool,
        ) -> bool {
            unsafe { check_arguments(object, class, field) };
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

unsafe fn metadata_field(class: *const c_char, field: *const c_char) -> Option<i32> {
    if FAIL.get() || unsafe { CStr::from_ptr(class) } != c"Example" {
        return None;
    }
    match unsafe { CStr::from_ptr(field) }.to_bytes() {
        b"zero" => Some(0),
        b"wide" => Some(70000),
        _ => None,
    }
}

unsafe extern "C" fn get_offset(class: *const c_char, field: *const c_char, output: *mut i32) -> bool {
    let Some(offset) = (unsafe { metadata_field(class, field) }) else {
        return false;
    };
    unsafe { output.write(offset) };
    true
}

unsafe extern "C" fn get_field_size(class: *const c_char, field: *const c_char, output: *mut i32) -> bool {
    if unsafe { metadata_field(class, field) }.is_none() {
        return false;
    }
    unsafe { output.write(8) };
    true
}

unsafe extern "C" fn class_exists(class: *const c_char, output: *mut u8) -> bool {
    if FAIL.get() {
        return false;
    }
    unsafe { output.write(u8::from(CStr::from_ptr(class) == c"Example")) };
    true
}

unsafe extern "C" fn get_class_size(class: *const c_char, output: *mut i32) -> bool {
    if FAIL.get() || unsafe { CStr::from_ptr(class) } != c"Example" {
        return false;
    }
    unsafe { output.write(131072) };
    true
}

unsafe extern "C" fn has_field(class: *const c_char, field: *const c_char, output: *mut u8) -> bool {
    if FAIL.get() {
        return false;
    }
    unsafe { output.write(u8::from(metadata_field(class, field).is_some())) };
    true
}

unsafe extern "C" fn is_networked(class: *const c_char, field: *const c_char, output: *mut u8) -> bool {
    let Some(offset) = (unsafe { metadata_field(class, field) }) else {
        return false;
    };
    unsafe { output.write(u8::from(offset != 0)) };
    true
}

static PLAYER: std::sync::LazyLock<S2RPlayerApi> = std::sync::LazyLock::new(|| S2RPlayerApi {
    get_controller_handle: None,
    change_team: None,
    set_pawn: Some(set_pawn),
    teleport: Some(teleport),
    get_total_data: Some(total_data),
    switch_weapon: Some(switch_weapon),
    ..Default::default()
});

static LISTENER: S2RListenerApi = S2RListenerApi {
    unregister_listener: None,
    register_listener_with_priority: None,
};

static SCHEMA: S2RSchemaApi = S2RSchemaApi {
    schema_get_int: Some(get_int),
    schema_get_float: Some(get_float),
    schema_get_bool: Some(get_bool),
    schema_set_int: Some(set_int),
    schema_set_float: Some(set_float),
    schema_set_bool: Some(set_bool),
    schema_get_handle: None,
    schema_set_handle: None,
    schema_is_valid: None,
    schema_read: None,
    schema_write: None,
    schema_read_string: None,
    schema_write_string: None,
    schema_collection_count: None,
    schema_collection_edit: None,
    schema_state_changed: None,
    schema_get_offset: Some(get_offset),
    schema_get_class_size: Some(get_class_size),
    schema_get_field_size: Some(get_field_size),
    schema_class_exists: Some(class_exists),
    schema_has_field: Some(has_field),
    schema_is_networked: Some(is_networked),
};

static EVENT: LazyLock<S2REventApi> = LazyLock::new(S2REventApi::default);

static COMMAND: S2RCommandApi = S2RCommandApi {
    register_command: None,
    add_command_listener: None,
    remove_command_listener: None,
    client_command: None,
    fake_client_command: None,
    clear_plugin_commands: None,
    remove_command: None,
};

static CONSOLE: S2RConsoleApi = S2RConsoleApi {
    print_to_server: None,
    print_to_client: None,
    print_to_all_clients: None,
    print_center_html: None,
    print_center_html_all: None,
    enable_html_hud_fix: None,
};

unsafe extern "C" fn get_interface(name: *const c_char, version: i32) -> *const c_void {
    static CONVAR: LazyLock<source2rust_abi::S2RConVarApi> = LazyLock::new(source2rust_abi::S2RConVarApi::default);
    static TIMER: LazyLock<source2rust_abi::S2RTimerApi> = LazyLock::new(source2rust_abi::S2RTimerApi::default);
    assert_eq!(version, API_VERSION as i32);
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"S2RPlayerApi" => std::ptr::from_ref(&*PLAYER).cast(),
        b"S2RListenerApi" => (&raw const LISTENER).cast(),
        b"S2RSchemaApi" => (&raw const SCHEMA).cast(),
        b"S2REventApi" => std::ptr::from_ref(&*EVENT).cast(),
        b"S2RCommandApi" => (&raw const COMMAND).cast(),
        b"S2RConsoleApi" => (&raw const CONSOLE).cast(),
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
            static API: std::sync::LazyLock<source2rust_abi::S2RNavMeshApi> = std::sync::LazyLock::new(|| source2rust_abi::S2RNavMeshApi {
                get_all_nav_areas: Some(nav_tests::all),
                get_closest_nav_area: Some(nav_tests::closest),
                get_nav_area_data: Some(nav_tests::data),
            });
            std::ptr::from_ref(&*API).cast()
        }
        b"S2RTraceApi" => {
            static TRACE: std::sync::LazyLock<source2rust_abi::S2RTraceApi> = std::sync::LazyLock::new(|| source2rust_abi::S2RTraceApi {
                trace_shape: Some(trace_tests::line),
                trace_end_shape: Some(trace_tests::line),
                trace_hull_shape: Some(trace_tests::hull),
                point_contents: Some(trace_tests::contents),
                check_area_overlapping_entity: Some(trace_tests::overlaps),
                get_entity_world_space_aabb: Some(trace_tests::bounds),
            });
            (&*TRACE as *const source2rust_abi::S2RTraceApi).cast()
        }
        b"S2RCustomHudApi" => {
            static CUSTOM_HUD: std::sync::LazyLock<source2rust_abi::S2RCustomHudApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RCustomHudApi::default);
            std::ptr::from_ref(&*CUSTOM_HUD).cast()
        }
        b"S2REngineApi" => {
            static ENGINE: std::sync::LazyLock<source2rust_abi::S2REngineApi> =
                std::sync::LazyLock::new(|| source2rust_abi::S2REngineApi {
                    next_frame: Some(engine_task),
                    next_world_update: Some(engine_task),
                    ..Default::default()
                });
            std::ptr::from_ref(&*ENGINE).cast()
        }
        b"S2RUserMessageApi" => {
            static USER_MESSAGE: std::sync::LazyLock<source2rust_abi::S2RUserMessageApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RUserMessageApi::default);
            std::ptr::from_ref(&*USER_MESSAGE).cast()
        }
        _ => core::ptr::null(),
    }
}

unsafe extern "C" fn missing_interface(name: *const c_char, version: i32) -> *const c_void {
    if unsafe { CStr::from_ptr(name) } == MISSING_INTERFACE.get() {
        core::ptr::null()
    } else {
        unsafe { get_interface(name, version) }
    }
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
fn optional_host_interfaces_obey_thread_and_host_lifetimes() {
    let _host = HOST_TEST.lock().unwrap();
    use source2rust_host::query_host_interface;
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

mod native_access_tests {
    use super::*;
    use source2rust_abi::{S2RCreateInterfaceFn, S2REngineApi, S2RNativeFunctionApi, S2RNativeType};
    use source2rust_host::{
        engine::{Factory, InterfaceMatch},
        native_functions::{NativeFunction, VirtualScope},
    };

    thread_local! {
        static MINIMUM: Cell<i32> = const { Cell::new(0) };
        static TARGET: Cell<(usize, usize, usize)> = const { Cell::new((0, 0, 0)) };
        static CLOSED: Cell<usize> = const { Cell::new(0) };
    }

    unsafe extern "C" fn create_interface(name: *const c_char, status: *mut i32) -> *mut c_void {
        assert_eq!(unsafe { CStr::from_ptr(name) }, c"Example007");
        if !status.is_null() {
            unsafe { *status = 0 };
        }
        std::ptr::NonNull::<u8>::dangling().as_ptr().cast()
    }

    unsafe extern "C" fn factory(module: *const c_char, synthetic: bool) -> Option<S2RCreateInterfaceFn> {
        assert_eq!(unsafe { CStr::from_ptr(module) }, c"engine");
        assert!(synthetic);
        Some(create_interface)
    }

    unsafe extern "C" fn matching(factory: S2RCreateInterfaceFn, name: *const c_char, minimum: i32) -> *mut c_void {
        MINIMUM.set(minimum);
        unsafe { factory(name, std::ptr::null_mut()) }
    }

    unsafe extern "C" fn virtual_function(
        vtable: *mut *mut c_void,
        index: usize,
        instance: *mut c_void,
        arguments: *const S2RNativeType,
        count: usize,
        result: S2RNativeType,
    ) -> u64 {
        assert_eq!(
            unsafe { std::slice::from_raw_parts(arguments, count) },
            &[S2RNativeType::Pointer, S2RNativeType::Float32]
        );
        assert_eq!(result, S2RNativeType::Int32);
        TARGET.set((vtable as usize, index, instance as usize));
        42
    }

    unsafe extern "C" fn close(handle: u64) {
        assert_eq!(handle, 42);
        CLOSED.set(CLOSED.get() + 1);
    }

    unsafe extern "C" fn interfaces(name: *const c_char, version: i32) -> *const c_void {
        match unsafe { CStr::from_ptr(name) }.to_bytes() {
            b"S2REngineApi" => {
                static API: LazyLock<S2REngineApi> = LazyLock::new(|| S2REngineApi {
                    get_factory: Some(factory),
                    match_interface: Some(matching),
                    ..Default::default()
                });
                std::ptr::from_ref(&*API).cast()
            }
            b"S2RNativeFunctionApi" => {
                static API: LazyLock<S2RNativeFunctionApi> = LazyLock::new(|| S2RNativeFunctionApi {
                    create_virtual: Some(virtual_function),
                    close: Some(close),
                    ..Default::default()
                });
                std::ptr::from_ref(&*API).cast()
            }
            _ => unsafe { get_interface(name, version) },
        }
    }

    #[test]
    fn factories_preserve_match_modes_and_host_lifetime() {
        let _host = HOST_TEST.lock().unwrap();
        clear_host();
        assert!(unsafe {
            init_host(&S2RHostApi {
                get_interface: interfaces,
                ..host()
            })
        });
        let factory = Factory::engine().unwrap();
        for (mode, minimum) in [
            (InterfaceMatch::Current, -1),
            (InterfaceMatch::Any, 0),
            (InterfaceMatch::AtLeast(7), 7),
        ] {
            assert!(unsafe { factory.query(c"Example007", mode) }.unwrap().is_some());
            assert_eq!(MINIMUM.get(), minimum);
        }
        MINIMUM.set(123);
        assert!(unsafe { factory.query(c"Example007", InterfaceMatch::Exact) }.unwrap().is_some());
        assert_eq!(MINIMUM.get(), 123);
        assert!(unsafe { factory.query(c"Example007", InterfaceMatch::AtLeast(1000)) }.is_err());
        assert!(unsafe { factory.query(c"", InterfaceMatch::Any) }.is_err());
        std::thread::spawn(|| assert!(matches!(Factory::engine(), Err(ApiError::NotInitialized))))
            .join()
            .unwrap();
        clear_host();
        assert!(matches!(
            unsafe { factory.query(c"Example007", InterfaceMatch::Exact) },
            Err(ApiError::NotInitialized)
        ));
    }

    #[test]
    fn virtual_targets_preserve_scope_and_shared_handle_lifetime() {
        let _host = HOST_TEST.lock().unwrap();
        clear_host();
        assert!(unsafe {
            init_host(&S2RHostApi {
                get_interface: interfaces,
                ..host()
            })
        });
        type Method = NativeFunction<(*mut c_void, f32), i32>;
        let mut table = [std::ptr::null_mut::<c_void>(); 3];
        let mut object = table.as_mut_ptr();
        let pointer = (&raw mut object).cast();
        let function = unsafe { Method::from_virtual(pointer, 2, VirtualScope::Instance) }.unwrap();
        assert_eq!(TARGET.get(), (table.as_ptr() as usize, 2, pointer as usize));
        let copy = function.clone();
        drop(function);
        assert_eq!(CLOSED.get(), 0);
        drop(copy);
        assert_eq!(CLOSED.get(), 1);
        drop(unsafe { Method::from_virtual(pointer, 2, VirtualScope::Vtable) }.unwrap());
        assert_eq!(TARGET.get(), (table.as_ptr() as usize, 2, 0));
        drop(unsafe { Method::from_vtable(table.as_ptr(), 2) }.unwrap());
        assert_eq!(TARGET.get(), (table.as_ptr() as usize, 2, 0));
        assert_eq!(CLOSED.get(), 3);
        assert!(unsafe { Method::from_virtual(std::ptr::null_mut(), 0, VirtualScope::Instance) }.is_err());
        clear_host();
    }
}

#[test]
fn typed_hooks_are_optional_on_existing_hosts() {
    let _host = HOST_TEST.lock().unwrap();
    use source2rust_host::{
        native_functions::{HookMode, HookResult},
        typed_hooks::{self, HookTarget},
    };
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
    let _host = HOST_TEST.lock().unwrap();
    struct Captured(std::rc::Rc<Cell<usize>>);
    impl Drop for Captured {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }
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
    let _host = HOST_TEST.lock().unwrap();
    use source2rust_host::players;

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
    let _host = HOST_TEST.lock().unwrap();
    unsafe extern "C" fn shared_interfaces(name: *const c_char, version: i32) -> *const c_void {
        match unsafe { CStr::from_ptr(name) }.to_bytes() {
            b"S2RCustomHudApi" | b"S2RTraceApi" | b"S2RNavMeshApi" | b"S2RMenuApi" => core::ptr::null(),
            _ => unsafe { get_interface(name, version) },
        }
    }

    clear_host();
    assert!(unsafe {
        init_host(&S2RHostApi {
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
        assert!(!unsafe { init_host(&S2RHostApi { version, ..host() }) });
    }
    for name in [
        c"S2RPlayerApi",
        c"S2RListenerApi",
        c"S2RSchemaApi",
        c"S2REventApi",
        c"S2RCommandApi",
        c"S2RConsoleApi",
        c"S2RTimerApi",
        c"S2RConVarApi",
        c"S2REntityApi",
        c"S2RTransmitApi",
        c"S2RUserMessageApi",
        c"S2REngineApi",
        c"S2RKeyValuesApi",
    ] {
        MISSING_INTERFACE.set(name);
        assert!(!unsafe {
            init_host(&S2RHostApi {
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

mod trace_tests {
    use super::*;
    use source2rust_abi::{S2RTraceOptions, S2RTraceResult};

    pub(super) unsafe extern "C" fn contents(position: *const f32, mask: u64, result: *mut u64) -> bool {
        if FAIL.get() {
            return false;
        }
        assert_eq!(unsafe { *position.cast::<[f32; 3]>() }, [10.0, 20.0, 30.0]);
        unsafe { result.write(mask & (1 << 39)) };
        true
    }

    pub(super) unsafe extern "C" fn overlaps(
        area: *const source2rust_abi::S2RNavArea,
        entity: *const source2rust_abi::S2RSchemaObject,
        extrude: bool,
        result: *mut u8,
    ) -> bool {
        assert!(!area.is_null());
        assert_eq!(unsafe { (*entity).entity_handle }, i32::MIN + 17);
        unsafe { result.write(u8::from(extrude)) };
        true
    }

    pub(super) unsafe extern "C" fn bounds(entity: *const source2rust_abi::S2RSchemaObject, mins: *mut f32, maxs: *mut f32) -> bool {
        assert_eq!(unsafe { (*entity).entity_handle }, i32::MIN + 17);
        unsafe {
            mins.cast::<[f32; 3]>().write([-16.0, -16.0, 10.0]);
            maxs.cast::<[f32; 3]>().write([16.0, 16.0, 82.0]);
        }
        true
    }

    pub(super) unsafe extern "C" fn line(
        start: *const f32,
        end: *const f32,
        options: *const S2RTraceOptions,
        result: *mut S2RTraceResult,
    ) -> bool {
        if FAIL.get() {
            return false;
        }
        let options = unsafe { &*options };
        assert_eq!(options.interacts_with, (1 << 39) | 1);
        assert_eq!(options.interacts_as, 1 << 32);
        assert_eq!(options.interacts_exclude, 1 << 39);
        assert!(options.ignore.is_null());
        unsafe {
            result.write(S2RTraceResult {
                start: *start.cast(),
                end: *end.cast(),
                fraction: 1.0,
                entity_handle: -1,
                ..Default::default()
            })
        };
        true
    }

    pub(super) unsafe extern "C" fn hull(
        start: *const f32,
        end: *const f32,
        mins: *const f32,
        maxs: *const f32,
        options: *const S2RTraceOptions,
        result: *mut S2RTraceResult,
    ) -> bool {
        let options = unsafe { &*options };
        let ignore = unsafe { &*options.ignore };
        assert_eq!(ignore.entity_handle, i32::MIN + 17);
        assert_eq!(ignore.path_length, 0);
        assert_eq!(unsafe { *mins.cast::<[f32; 3]>() }, [-16.0, -12.0, 0.0]);
        assert_eq!(unsafe { *maxs.cast::<[f32; 3]>() }, [16.0, 12.0, 72.0]);
        unsafe {
            result.write(S2RTraceResult {
                start: *start.cast(),
                end: *end.cast(),
                fraction: 0.0,
                entity_handle: i32::MIN + 42,
                start_solid: true,
                ..Default::default()
            })
        };
        true
    }

    #[test]
    fn traces_preserve_misses_solid_starts_bounds_and_handle_bits() {
        let _host = HOST_TEST.lock().unwrap();
        use source2rust_host::trace;
        clear_host();
        assert!(unsafe { init_host(&host()) });
        let start = [10.0, 20.0, 30.0];
        let end = [40.0, 50.0, 60.0];
        let miss = trace::trace_end_shape(
            start,
            end,
            None,
            trace::TraceOptions {
                interacts_as: 1 << 32,
                interacts_with: (1 << 39) | 1,
                interacts_exclude: 1 << 39,
            },
        )
        .unwrap();
        assert_eq!(miss.start, start);
        assert_eq!(miss.end, end);
        assert_eq!(miss.fraction, 1.0);
        assert_eq!(miss.entity_handle, -1);
        let ignore = SchemaObject::from_entity(i32::MIN + 17);
        let hit = trace::trace_hull_shape(
            start,
            end,
            [[-16.0, -12.0, 0.0], [16.0, 12.0, 72.0]],
            Some(&ignore),
            trace::TraceOptions::default(),
        )
        .unwrap();
        assert!(hit.start_solid);
        assert_eq!(hit.fraction, 0.0);
        assert_eq!(hit.entity_handle, i32::MIN + 42);
        assert_eq!(trace::point_contents(start, (1 << 39) | 1).unwrap(), 1 << 39);
        assert_eq!(trace::point_contents(start, 0).unwrap(), 0);
        assert_eq!(
            trace::get_entity_world_space_aabb(&ignore).unwrap(),
            [[-16.0, -16.0, 10.0], [16.0, 16.0, 82.0]]
        );
        let direction = trace::trace_shape(
            start,
            end,
            None,
            trace::TraceOptions {
                interacts_as: 1 << 32,
                interacts_with: (1 << 39) | 1,
                interacts_exclude: 1 << 39,
            },
        )
        .unwrap();
        assert_eq!(direction.end, end);
        FAIL.set(true);
        assert_eq!(trace::point_contents(start, 0), Err(ApiError::TraceFailed));
        assert!(matches!(
            trace::trace_end_shape(start, end, None, trace::TraceOptions::default()),
            Err(ApiError::TraceFailed)
        ));
        FAIL.set(false);
        clear_host();
    }
}

mod nav_tests {
    use super::*;
    use source2rust_abi::{S2RNavArea, S2RNavAreaData};
    use source2rust_host::{nav_mesh, trace};
    const AREA: S2RNavArea = S2RNavArea {
        generation: 7,
        index: 1,
        id: 42,
    };

    pub(super) unsafe extern "C" fn all(areas: *mut S2RNavArea, capacity: u32, count: *mut u32) -> bool {
        if areas.is_null() {
            unsafe { count.write(3) };
            return true;
        }
        assert_eq!(capacity, 3);
        unsafe {
            areas.write(AREA);
            areas.add(1).write(S2RNavArea { index: 3, id: 56, ..AREA });
            count.write(2);
        }
        true
    }
    pub(super) unsafe extern "C" fn closest(position: *const f32, maximum: f32, area: *mut S2RNavArea, distance: *mut f32) -> bool {
        assert_eq!(unsafe { *position.cast::<[f32; 3]>() }, [0.0; 3]);
        let found = maximum <= 0.0 || maximum >= 3.0;
        unsafe {
            area.write(if found { AREA } else { S2RNavArea::default() });
            distance.write(if found { 3.0 } else { f32::MAX });
        }
        true
    }
    pub(super) unsafe extern "C" fn data(area: *const S2RNavArea, result: *mut S2RNavAreaData) -> bool {
        if FAIL.get() || unsafe { (*area).generation } != 7 {
            return false;
        }
        unsafe {
            result.write(S2RNavAreaData {
                id: (*area).id,
                center: [1.0, 2.0, 3.0],
                ..Default::default()
            });
        }
        true
    }
    #[test]
    fn nav_areas_handle_absence_compacted_lists_and_expired_maps() {
        let _host = HOST_TEST.lock().unwrap();
        clear_host();
        FAIL.set(false);
        assert!(unsafe { init_host(&host()) });
        let all = nav_mesh::get_all_nav_areas().unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[1].data().unwrap().id, 56);
        assert!(nav_mesh::get_closest_nav_area([0.0; 3], 2.0).unwrap().is_none());
        let (area, distance) = nav_mesh::get_closest_nav_area([0.0; 3], -1.0).unwrap().unwrap();
        assert_eq!(distance, 3.0);
        assert_eq!(area.data().unwrap().center, [1.0, 2.0, 3.0]);
        let entity = SchemaObject::from_entity(i32::MIN + 17);
        assert!(!trace::check_area_overlapping_entity(&area, &entity, false).unwrap());
        assert!(trace::check_area_overlapping_entity(&area, &entity, true).unwrap());
        FAIL.set(true);
        assert!(!area.is_valid());
        assert!(matches!(area.data(), Err(ApiError::NavAreaUnavailable)));
        FAIL.set(false);
        clear_host();
    }
}
