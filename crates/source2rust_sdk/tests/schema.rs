use source2rust_abi::S2REventApi;
use std::sync::LazyLock as EventLazyLock;
static EVENT: EventLazyLock<S2REventApi> = EventLazyLock::new(S2REventApi::default);

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_void};

use source2rust_sdk::__abi::*;
use source2rust_sdk::{__host, ApiError, CCSPlayerController};

const CONTROLLER: i32 = 0x81230002_u32 as i32;
const PAWN: i32 = 0x92340045_u32 as i32;

thread_local! {
    static PAWN_HANDLE: Cell<i32> = const { Cell::new(PAWN) };
    static LIVE: Cell<bool> = const { Cell::new(true) };
    static COMPONENT: Cell<bool> = const { Cell::new(true) };
    static HEALTH: Cell<i32> = const { Cell::new(100) };
    static SCALE: Cell<f32> = const { Cell::new(1.0) };
    static DAMAGE: Cell<u8> = const { Cell::new(1) };
    static NOTIFICATIONS: Cell<usize> = const { Cell::new(0) };
    static PATH: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn controller(slot: i32) -> i32 {
    if slot == 1 { CONTROLLER } else { -1 }
}

unsafe fn object_path(object: *const S2RSchemaObject) -> i32 {
    let object = unsafe { &*object };
    let path = if object.path_length == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(object.path, object.path_length as usize) }
    };
    PATH.with(|value| {
        *value.borrow_mut() = path
            .iter()
            .map(|field| unsafe {
                (
                    CStr::from_ptr(field.class_name).to_str().unwrap().to_owned(),
                    CStr::from_ptr(field.field_name).to_str().unwrap().to_owned(),
                )
            })
            .collect();
    });
    object.entity_handle
}

unsafe extern "C" fn valid(object: *const S2RSchemaObject, _: *const c_char) -> bool {
    let handle = unsafe { object_path(object) };
    handle == CONTROLLER || (handle == PAWN && LIVE.get())
}

unsafe extern "C" fn get_handle(object: *const S2RSchemaObject, class: *const c_char, field: *const c_char, out: *mut i32) -> bool {
    assert_eq!(unsafe { object_path(object) }, CONTROLLER);
    assert_eq!(unsafe { CStr::from_ptr(class) }, c"CBasePlayerController");
    assert_eq!(unsafe { CStr::from_ptr(field) }, c"m_hPawn");
    unsafe { out.write(PAWN_HANDLE.get()) };
    true
}

unsafe extern "C" fn get_int(object: *const S2RSchemaObject, class: *const c_char, field: *const c_char, out: *mut i32) -> bool {
    let handle = unsafe { object_path(object) };
    assert_eq!(unsafe { CStr::from_ptr(class) }, c"CBaseEntity");
    assert_eq!(unsafe { CStr::from_ptr(field) }, c"m_iHealth");
    if handle != PAWN || !LIVE.get() {
        return false;
    }
    unsafe { out.write(HEALTH.get()) };
    true
}

unsafe extern "C" fn set_int(object: *const S2RSchemaObject, class: *const c_char, field: *const c_char, value: i32, change: bool) -> bool {
    let mut old = 0;
    if !unsafe { get_int(object, class, field, &mut old) } {
        return false;
    }
    HEALTH.set(value);
    assert!(change);
    NOTIFICATIONS.set(NOTIFICATIONS.get() + 1);
    true
}

unsafe extern "C" fn set_float(
    object: *const S2RSchemaObject,
    class: *const c_char,
    field: *const c_char,
    value: f32,
    change: bool,
) -> bool {
    assert_eq!(unsafe { object_path(object) }, PAWN);
    assert_eq!(unsafe { CStr::from_ptr(class) }, c"CGameSceneNode");
    assert_eq!(unsafe { CStr::from_ptr(field) }, c"m_flScale");
    PATH.with(|path| {
        assert_eq!(
            *path.borrow(),
            [
                ("CBaseEntity".to_owned(), "m_CBodyComponent".to_owned()),
                ("CBodyComponent".to_owned(), "m_pSceneNode".to_owned()),
            ]
        )
    });
    if !LIVE.get() || !COMPONENT.get() {
        return false;
    }
    SCALE.set(value);
    assert!(change);
    NOTIFICATIONS.set(NOTIFICATIONS.get() + 1);
    true
}

unsafe extern "C" fn get_bool(object: *const S2RSchemaObject, class: *const c_char, field: *const c_char, out: *mut u8) -> bool {
    assert_eq!(unsafe { object_path(object) }, PAWN);
    assert_eq!(unsafe { CStr::from_ptr(class) }, c"CBaseEntity");
    assert_eq!(unsafe { CStr::from_ptr(field) }, c"m_bTakesDamage");
    if !LIVE.get() {
        return false;
    }
    unsafe { out.write(DAMAGE.get()) };
    true
}

unsafe extern "C" fn set_bool(object: *const S2RSchemaObject, class: *const c_char, field: *const c_char, value: u8, change: bool) -> bool {
    let mut old = 0;
    if !unsafe { get_bool(object, class, field, &mut old) } {
        return false;
    }
    DAMAGE.set(value);
    assert!(change);
    NOTIFICATIONS.set(NOTIFICATIONS.get() + 1);
    true
}

static PLAYER: S2RPlayerApi = S2RPlayerApi {
    get_player_controller_handle: Some(controller),
};
static LISTENER: S2RListenerApi = S2RListenerApi {
    register_listener: None,
    unregister_listener: None,
    register_listener_with_priority: None,
};
static SCHEMA: S2RSchemaApi = S2RSchemaApi {
    schema_get_int: Some(get_int),
    schema_set_int: Some(set_int),
    schema_get_float: None,
    schema_set_float: Some(set_float),
    schema_get_bool: Some(get_bool),
    schema_set_bool: Some(set_bool),
    schema_get_handle: Some(get_handle),
    schema_set_handle: None,
    schema_is_valid: Some(valid),
    schema_read: None,
    schema_write: None,
    schema_read_string: None,
    schema_write_string: None,
    schema_collection_count: None,
    schema_collection_edit: None,
    schema_state_changed: None,
    schema_get_offset: None,
    schema_get_class_size: None,
    schema_get_field_size: None,
    schema_class_exists: None,
    schema_has_field: None,
    schema_is_networked: None,
};

unsafe extern "C" fn interface(name: *const c_char, version: i32) -> *const c_void {
    assert_eq!(version, 1);
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"S2RPlayerApi" => (&raw const PLAYER).cast(),
        b"S2REventApi" => std::ptr::from_ref(&*EVENT).cast(),
        b"S2RListenerApi" => (&raw const LISTENER).cast(),
        b"S2RSchemaApi" => (&raw const SCHEMA).cast(),
        _ => std::ptr::null(),
    }
}
unsafe extern "C" fn log(_: u32, _: *const c_char) {}

#[test]
fn generated_player_fields_inheritance_and_component_paths() {
    let host = S2RHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { __host::init_host(&host) });
    let player = CCSPlayerController::from_slot(1).unwrap();
    let pawn = player.pawn();
    assert!(pawn.is_valid());
    assert_eq!(pawn.health(), Ok(100));
    pawn.set_health(0).unwrap();
    assert_eq!(pawn.health(), Ok(0));
    pawn.set_takes_damage(false).unwrap();
    assert_eq!(pawn.takes_damage(), Ok(false));
    player.pawn().c_body_component().scene_node().set_scale(0.1).unwrap();
    assert_eq!(SCALE.get(), 0.1);
    assert_eq!(NOTIFICATIONS.get(), 3);

    let node = pawn.c_body_component().scene_node();
    COMPONENT.set(false);
    assert_eq!(node.set_scale(2.0), Err(ApiError::SchemaAccessFailed));
    assert_eq!(SCALE.get(), 0.1);
    COMPONENT.set(true);
    node.set_scale(0.5).unwrap();

    PAWN_HANDLE.set(-1);
    assert!(!player.pawn().is_valid());
    assert_eq!(player.pawn().health(), Err(ApiError::SchemaAccessFailed));
    assert_eq!(pawn.health(), Ok(0));
    LIVE.set(false);
    assert!(!pawn.is_valid());
    assert_eq!(pawn.set_health(55), Err(ApiError::SchemaAccessFailed));
    assert_eq!(node.set_scale(3.0), Err(ApiError::SchemaAccessFailed));
    assert_eq!(HEALTH.get(), 0);
    assert_eq!(NOTIFICATIONS.get(), 4);
    __host::clear_host();
    assert_eq!(pawn.health(), Err(ApiError::NotInitialized));
}
