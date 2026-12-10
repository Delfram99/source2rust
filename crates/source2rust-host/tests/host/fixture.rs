use std::cell::Cell;
use std::ffi::{CStr, c_char, c_void};
use std::sync::{LazyLock, Mutex};

use source2rust_abi::{
    API_VERSION, RSCommandApi, RSConsoleApi, RSEventApi, RSHostApi, RSListenerApi, RSPlayerApi, RSSchemaApi, RSSchemaObject,
};

use super::{nav_tests, trace_tests};

// Host initialization also publishes schema metadata shared with background threads.
pub(super) static HOST_TEST: Mutex<()> = Mutex::new(());

thread_local! {
    pub(super) static INT: Cell<i32> = const { Cell::new(0) };
    pub(super) static FLOAT: Cell<f32> = const { Cell::new(0.0) };
    pub(super) static BOOL: Cell<u8> = const { Cell::new(0) };
    pub(super) static CHANGE: Cell<bool> = const { Cell::new(false) };
    pub(super) static CALLS: Cell<usize> = const { Cell::new(0) };
    pub(super) static FAIL: Cell<bool> = const { Cell::new(false) };
    pub(super) static MISSING_INTERFACE: Cell<&'static CStr> = const { Cell::new(c"RSPlayerApi") };
    pub(super) static ENGINE_TASK_MODE: Cell<u8> = const { Cell::new(0) };
    pub(super) static PAWN_HANDLE: Cell<Option<i32>> = const { Cell::new(None) };
    pub(super) static TELEPORT: Cell<[Option<[f32; 3]>; 3]> = const { Cell::new([None; 3]) };
}

unsafe extern "C" fn set_pawn(object: *const RSSchemaObject, pawn: *const RSSchemaObject) -> bool {
    PAWN_HANDLE.set(unsafe { pawn.as_ref() }.map(|pawn| pawn.entity_handle));
    unsafe { (*object).entity_handle == i32::MIN + 17 && !FAIL.get() }
}

unsafe extern "C" fn teleport(object: *const RSSchemaObject, position: *const f32, angles: *const f32, velocity: *const f32) -> bool {
    TELEPORT.set([position, angles, velocity].map(|value| unsafe { value.cast::<[f32; 3]>().as_ref() }.copied()));
    unsafe { (*object).entity_handle == i32::MIN + 17 && !FAIL.get() }
}

unsafe extern "C" fn total_data(slot: i32, flow: i32) -> u64 {
    (1 << 40) + (slot * 2 + flow) as u64
}

unsafe extern "C" fn switch_weapon(_: *const RSSchemaObject, _: *const RSSchemaObject) -> bool {
    false
}

unsafe extern "C" fn engine_task(
    call: source2rust_abi::RSEngineTaskFn,
    data: *mut c_void,
    release: source2rust_abi::RSEngineTaskFn,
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

unsafe fn check_arguments(object: *const RSSchemaObject, class: *const c_char, field: *const c_char) {
    let object = unsafe { &*object };
    assert_eq!(object.entity_handle, i32::MIN + 17);
    assert_eq!(object.path_length, 0);
    assert_eq!(unsafe { CStr::from_ptr(class) }, c"CBaseEntity");
    assert_eq!(unsafe { CStr::from_ptr(field) }, c"test_field");
    CALLS.set(CALLS.get() + 1);
}

macro_rules! callbacks {
    ($get:ident, $set:ident, $ty:ty, $state:ident) => {
        unsafe extern "C" fn $get(object: *const RSSchemaObject, class: *const c_char, field: *const c_char, out: *mut $ty) -> bool {
            unsafe { check_arguments(object, class, field) };
            if FAIL.get() {
                return false;
            }

            unsafe { out.write($state.get()) };
            true
        }
        unsafe extern "C" fn $set(
            object: *const RSSchemaObject,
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

static PLAYER: LazyLock<RSPlayerApi> = LazyLock::new(|| RSPlayerApi {
    get_controller_handle: None,
    change_team: None,
    set_pawn: Some(set_pawn),
    teleport: Some(teleport),
    get_total_data: Some(total_data),
    switch_weapon: Some(switch_weapon),
    ..Default::default()
});

static LISTENER: RSListenerApi = RSListenerApi {
    unregister_listener: None,
    register_listener_with_priority: None,
};

static SCHEMA: RSSchemaApi = RSSchemaApi {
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

static EVENT: LazyLock<RSEventApi> = LazyLock::new(RSEventApi::default);

static COMMAND: RSCommandApi = RSCommandApi {
    register_command: None,
    add_command_listener: None,
    remove_command_listener: None,
    client_command: None,
    fake_client_command: None,
    clear_plugin_commands: None,
    remove_command: None,
};

static CONSOLE: RSConsoleApi = RSConsoleApi {
    print_to_server: None,
    print_to_client: None,
    print_to_all_clients: None,
    print_center_html: None,
    print_center_html_all: None,
};

pub(super) unsafe extern "C" fn get_interface(name: *const c_char, version: i32) -> *const c_void {
    static CONVAR: LazyLock<source2rust_abi::RSConVarApi> = LazyLock::new(source2rust_abi::RSConVarApi::default);
    static TIMER: LazyLock<source2rust_abi::RSTimerApi> = LazyLock::new(source2rust_abi::RSTimerApi::default);
    assert_eq!(version, API_VERSION as i32);
    macro_rules! empty {
        ($ty:ident) => {{
            static TABLE: LazyLock<source2rust_abi::$ty> = LazyLock::new(source2rust_abi::$ty::default);
            std::ptr::from_ref(&*TABLE).cast()
        }};
    }
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"RSLogApi" => empty!(RSLogApi),
        b"RSAdminApi" => empty!(RSAdminApi),
        b"RSGameDataApi" => empty!(RSGameDataApi),
        b"RSInterfaceApi" => empty!(RSInterfaceApi),
        b"RSNativeFunctionApi" => empty!(RSNativeFunctionApi),
        b"RSTypedHookApi" => empty!(RSTypedHookApi),
        b"RSPlayerApi" => std::ptr::from_ref(&*PLAYER).cast(),
        b"RSListenerApi" => (&raw const LISTENER).cast(),
        b"RSSchemaApi" => (&raw const SCHEMA).cast(),
        b"RSEventApi" => std::ptr::from_ref(&*EVENT).cast(),
        b"RSCommandApi" => (&raw const COMMAND).cast(),
        b"RSConsoleApi" => (&raw const CONSOLE).cast(),
        b"RSTimerApi" => std::ptr::from_ref(&*TIMER).cast(),
        b"RSConVarApi" => std::ptr::from_ref(&*CONVAR).cast(),
        b"RSEntityApi" => {
            static ENTITY: LazyLock<source2rust_abi::RSEntityApi> = LazyLock::new(source2rust_abi::RSEntityApi::default);
            std::ptr::from_ref(&*ENTITY).cast()
        }
        b"RSTransmitApi" => {
            static TRANSMIT: LazyLock<source2rust_abi::RSTransmitApi> = LazyLock::new(source2rust_abi::RSTransmitApi::default);
            std::ptr::from_ref(&*TRANSMIT).cast()
        }
        b"RSKeyValuesApi" => {
            static KEYVALUES: LazyLock<source2rust_abi::RSKeyValuesApi> = LazyLock::new(source2rust_abi::RSKeyValuesApi::default);
            (&*KEYVALUES as *const source2rust_abi::RSKeyValuesApi).cast()
        }
        b"RSTranslationApi" => {
            static API: LazyLock<source2rust_abi::RSTranslationApi> = LazyLock::new(source2rust_abi::RSTranslationApi::default);
            (&*API as *const source2rust_abi::RSTranslationApi).cast()
        }
        b"RSNavMeshApi" => {
            static API: LazyLock<source2rust_abi::RSNavMeshApi> = LazyLock::new(|| source2rust_abi::RSNavMeshApi {
                get_all_nav_areas: Some(nav_tests::all),
                get_closest_nav_area: Some(nav_tests::closest),
                get_nav_area_data: Some(nav_tests::data),
            });
            std::ptr::from_ref(&*API).cast()
        }
        b"RSTraceApi" => {
            static TRACE: LazyLock<source2rust_abi::RSTraceApi> = LazyLock::new(|| source2rust_abi::RSTraceApi {
                trace_shape: Some(trace_tests::line),
                trace_end_shape: Some(trace_tests::line),
                trace_hull_shape: Some(trace_tests::hull),
                point_contents: Some(trace_tests::contents),
                check_area_overlapping_entity: Some(trace_tests::overlaps),
                get_entity_world_space_aabb: Some(trace_tests::bounds),
            });
            (&*TRACE as *const source2rust_abi::RSTraceApi).cast()
        }
        b"RSCustomHudApi" => {
            static CUSTOM_HUD: LazyLock<source2rust_abi::RSCustomHudApi> = LazyLock::new(source2rust_abi::RSCustomHudApi::default);
            std::ptr::from_ref(&*CUSTOM_HUD).cast()
        }
        b"RSEngineApi" => {
            static ENGINE: LazyLock<source2rust_abi::RSEngineApi> = LazyLock::new(|| source2rust_abi::RSEngineApi {
                next_frame: Some(engine_task),
                next_world_update: Some(engine_task),
                ..Default::default()
            });
            std::ptr::from_ref(&*ENGINE).cast()
        }
        b"RSUserMessageApi" => {
            static USER_MESSAGE: LazyLock<source2rust_abi::RSUserMessageApi> = LazyLock::new(source2rust_abi::RSUserMessageApi::default);
            std::ptr::from_ref(&*USER_MESSAGE).cast()
        }
        _ => core::ptr::null(),
    }
}

pub(super) unsafe extern "C" fn missing_interface(name: *const c_char, version: i32) -> *const c_void {
    if unsafe { CStr::from_ptr(name) } == MISSING_INTERFACE.get() {
        core::ptr::null()
    } else {
        unsafe { get_interface(name, version) }
    }
}

unsafe extern "C" fn no_log(_: u32, _: *const c_char) {}

pub(super) fn host() -> RSHostApi {
    RSHostApi {
        version: API_VERSION as i32,
        get_interface,
        log: no_log,
    }
}
