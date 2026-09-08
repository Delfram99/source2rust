use source2rust_abi::S2REventApi;
use std::sync::LazyLock as EventLazyLock;
static EVENT: EventLazyLock<S2REventApi> = EventLazyLock::new(S2REventApi::default);

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_void};
use std::sync::LazyLock;

use source2rust_sdk::__abi::*;
use source2rust_sdk::__host::{self, schema::SchemaObject};
use source2rust_sdk::ApiError;
use source2rust_sdk::schema::{enums::MoveType_t, wrappers, *};

type Fields = HashMap<String, (S2RSchemaValueType, Vec<u8>)>;
thread_local! {
    static FIELDS: RefCell<Fields> = RefCell::new(HashMap::new());
    static TEXT: RefCell<String> = const { RefCell::new(String::new()) };
    static COUNT: Cell<u32> = const { Cell::new(3) };
    static LIVE: Cell<bool> = const { Cell::new(true) };
    static NOTICES: Cell<usize> = const { Cell::new(0) };
}

unsafe fn key(path: *const S2RSchemaObject) -> Option<String> {
    let path = unsafe { &*path };
    if !LIVE.get() || path.entity_handle != 1 {
        return None;
    }
    let mut key = String::new();
    for step in unsafe { std::slice::from_raw_parts(path.path, path.path_length as usize) } {
        if step.index >= 0 {
            if step.index as u32 >= COUNT.get() {
                return None;
            }
            assert!(step.class_name.is_null() && step.field_name.is_null());
            key.push_str(&format!("[{}]", step.index));
        } else {
            key.push_str(unsafe { CStr::from_ptr(step.class_name) }.to_str().unwrap());
            key.push_str("::");
            key.push_str(unsafe { CStr::from_ptr(step.field_name) }.to_str().unwrap());
        }
    }
    Some(key)
}

unsafe extern "C" fn read(path: *const S2RSchemaObject, kind: S2RSchemaValueType, output: *mut u8, size: u32) -> bool {
    let Some(key) = (unsafe { key(path) }) else { return false };
    FIELDS.with_borrow(|fields| {
        let Some((expected, bytes)) = fields.get(&key) else { return false };
        if kind != *expected || size as usize != bytes.len() {
            return false;
        }
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), output, bytes.len()) };
        true
    })
}

unsafe extern "C" fn write(path: *const S2RSchemaObject, kind: S2RSchemaValueType, input: *const u8, size: u32, change: bool) -> bool {
    let Some(key) = (unsafe { key(path) }) else { return false };
    let bytes = unsafe { std::slice::from_raw_parts(input, size as usize) }.to_vec();
    FIELDS.with_borrow_mut(|fields| fields.insert(key, (kind, bytes)));
    if change {
        NOTICES.set(NOTICES.get() + 1);
    }
    true
}

unsafe extern "C" fn read_string(_: *const S2RSchemaObject, output: *mut u8, capacity: u32, length: *mut u32) -> bool {
    TEXT.with_borrow(|text| {
        if !output.is_null() {
            assert!(capacity as usize >= text.len());
            unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), output, text.len()) };
        }
        unsafe { length.write(text.len() as u32) };
    });
    true
}

unsafe extern "C" fn write_string(_: *const S2RSchemaObject, input: *const c_char, _: bool) -> bool {
    TEXT.set(unsafe { CStr::from_ptr(input) }.to_str().unwrap().to_owned());
    true
}

unsafe extern "C" fn count(_: *const S2RSchemaObject, output: *mut u32) -> bool {
    unsafe { output.write(COUNT.get()) };
    LIVE.get()
}

unsafe extern "C" fn edit(_: *const S2RSchemaObject, action: S2RSchemaCollectionAction, index: u32, _: u32, _: bool) -> bool {
    assert_eq!(action, S2RSchemaCollectionAction::Resize);
    COUNT.set(index);
    true
}

unsafe extern "C" fn valid(_: *const S2RSchemaObject, _: *const c_char) -> bool {
    LIVE.get()
}

unsafe extern "C" fn state_changed(path: *const S2RSchemaObject) -> bool {
    if unsafe { key(path) }.is_none() {
        return false;
    }
    NOTICES.set(NOTICES.get() + 1);
    true
}
static SCHEMA: LazyLock<S2RSchemaApi> = LazyLock::new(|| S2RSchemaApi {
    schema_is_valid: Some(valid),
    schema_read: Some(read),
    schema_write: Some(write),
    schema_read_string: Some(read_string),
    schema_write_string: Some(write_string),
    schema_collection_count: Some(count),
    schema_collection_edit: Some(edit),
    schema_state_changed: Some(state_changed),
    ..S2RSchemaApi::default()
});
static PLAYER: S2RPlayerApi = S2RPlayerApi {
    get_player_controller_handle: None,
};
static LISTENER: S2RListenerApi = S2RListenerApi {
    register_listener: None,
    unregister_listener: None,
    register_listener_with_priority: None,
};

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"S2RPlayerApi" => (&raw const PLAYER).cast(),
        b"S2REventApi" => std::ptr::from_ref(&*EVENT).cast(),
        b"S2RListenerApi" => (&raw const LISTENER).cast(),
        b"S2RSchemaApi" => std::ptr::from_ref(&*SCHEMA).cast(),
        _ => std::ptr::null(),
    }
}
unsafe extern "C" fn log(_: u32, _: *const c_char) {}

fn roundtrip<T: SchemaWrite + PartialEq + std::fmt::Debug>(value: T) {
    let field = SchemaObject::from_entity(1).follow(c"Example", c"field");
    value.write_schema(&field).unwrap();
    assert_eq!(T::read_schema(field).unwrap(), value);
}

#[test]
fn generated_values_preserve_widths_strings_and_collection_paths() {
    let host = S2RHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { __host::init_host(&host) });
    roundtrip(i8::MIN);
    roundtrip(u8::MAX);
    roundtrip(i16::MIN);
    roundtrip(u16::MAX);
    roundtrip(i32::MIN);
    roundtrip(u32::MAX);
    roundtrip(i64::MIN);
    roundtrip(u64::MAX);
    roundtrip(f32::MAX);
    roundtrip(f64::MAX);
    roundtrip(false);
    roundtrip(MoveType_t(255));
    roundtrip(Vector { x: 1.5, y: -2.0, z: 3.0 });
    roundtrip(Color {
        r: 255,
        g: 0,
        b: 127,
        a: 255,
    });
    roundtrip(Transform {
        position: Vector { x: 1.0, y: 2.0, z: 3.0 },
        orientation: Quaternion {
            x: 4.0,
            y: 5.0,
            z: 6.0,
            w: 7.0,
        },
    });
    roundtrip(Matrix3x4([[1.0; 4], [2.0; 4], [3.0; 4]]));

    let entity = wrappers::CBaseEntity::from_handle(1).unwrap();
    entity.set_move_type(MoveType_t::MOVETYPE_NOCLIP).unwrap();
    assert_eq!(entity.move_type().unwrap(), MoveType_t::MOVETYPE_NOCLIP);
    entity.set_team_num(255).unwrap();
    assert_eq!(entity.team_num(), Ok(255));

    const TEAM: SchemaField<u8> = SchemaField::new(c"CBaseEntity", c"m_iTeamNum");
    let notices = NOTICES.get();
    TEAM.set(entity.schema(), &2, false).unwrap();
    assert_eq!(TEAM.get(entity.schema()), Ok(2));
    assert_eq!(entity.team_num(), Ok(2));
    assert_eq!(NOTICES.get(), notices);
    TEAM.state_changed(entity.schema()).unwrap();
    assert_eq!(NOTICES.get(), notices + 1);

    let controller = wrappers::CBasePlayerController::from_handle(1).unwrap();
    controller.set_player_name("Player").unwrap();
    assert_eq!(controller.player_name().unwrap(), "Player");
    assert_eq!(controller.set_player_name("bad\0name"), Err(ApiError::InvalidString));

    let weapon = wrappers::CBasePlayerWeapon::from_handle(1).unwrap();
    let ammo = weapon.reserve_ammo();
    ammo.set(2, 300).unwrap();
    assert_eq!(ammo.get(2), Ok(300));
    assert_eq!(ammo.get(3), Err(ApiError::SchemaAccessFailed));
    assert_eq!(ammo.set(3, 900), Err(ApiError::SchemaAccessFailed));
    let notices = NOTICES.get();
    ammo.set_with_state(2, 100, false).unwrap();
    assert_eq!(ammo.get(2), Ok(100));
    assert_eq!(NOTICES.get(), notices);
    ammo.state_changed().unwrap();
    assert_eq!(NOTICES.get(), notices + 1);
    let vector = SchemaVector::<u64>::read_schema(SchemaObject::from_entity(1).follow(c"Example", c"vector")).unwrap();
    vector.set(2, u64::MAX).unwrap();
    vector.resize(1000).unwrap();
    assert_eq!(vector.get(2), Ok(u64::MAX));
    vector.clear().unwrap();
    assert_eq!(vector.get(2), Err(ApiError::SchemaAccessFailed));
    LIVE.set(false);
    let notices = NOTICES.get();
    assert_eq!(entity.set_team_num(0), Err(ApiError::SchemaAccessFailed));
    assert_eq!(TEAM.state_changed(entity.schema()), Err(ApiError::SchemaAccessFailed));
    assert_eq!(NOTICES.get(), notices);
    __host::clear_host();
    assert_eq!(entity.team_num(), Err(ApiError::NotInitialized));
}
