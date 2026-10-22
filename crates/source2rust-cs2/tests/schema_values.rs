use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_void};
use std::sync::LazyLock;

use source2rust_cs2::__abi::*;
use source2rust_cs2::__host::{self, schema::SchemaObject};
use source2rust_cs2::ApiError;
use source2rust_cs2::schema::{enums::MoveType_t, wrappers, *};

type Fields = HashMap<String, (S2RSchemaValueType, Vec<u8>)>;
thread_local! {
    static FIELDS: RefCell<Fields> = RefCell::new(HashMap::new());
    static TEXT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static STRING_READS: Cell<usize> = const { Cell::new(0) };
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
    STRING_READS.set(STRING_READS.get() + 1);
    if !LIVE.get() {
        return false;
    }
    TEXT.with_borrow(|text| {
        unsafe { length.write(text.len() as u32) };
        if !output.is_null() {
            if (capacity as usize) < text.len() {
                return false;
            }
            unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), output, text.len()) };
        }
        true
    })
}

unsafe extern "C" fn write_string(_: *const S2RSchemaObject, input: *const c_char, _: bool) -> bool {
    TEXT.set(unsafe { CStr::from_ptr(input) }.to_bytes().to_vec());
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

static PLAYER: std::sync::LazyLock<S2RPlayerApi> = std::sync::LazyLock::new(|| S2RPlayerApi {
    get_controller_handle: None,
    change_team: None,
    ..Default::default()
});

static LISTENER: S2RListenerApi = S2RListenerApi {
    register_listener: None,
    unregister_listener: None,
    register_listener_with_priority: None,
};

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

static EVENT: LazyLock<S2REventApi> = LazyLock::new(S2REventApi::default);

static COMMAND: LazyLock<S2RCommandApi> = LazyLock::new(S2RCommandApi::default);

static CONSOLE: LazyLock<S2RConsoleApi> = LazyLock::new(S2RConsoleApi::default);

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    static CONVAR: LazyLock<source2rust_abi::S2RConVarApi> = LazyLock::new(source2rust_abi::S2RConVarApi::default);
    static TIMER: LazyLock<S2RTimerApi> = LazyLock::new(S2RTimerApi::default);
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"S2RPlayerApi" => std::ptr::from_ref(&*PLAYER).cast(),
        b"S2RListenerApi" => (&raw const LISTENER).cast(),
        b"S2RSchemaApi" => std::ptr::from_ref(&*SCHEMA).cast(),
        b"S2REventApi" => std::ptr::from_ref(&*EVENT).cast(),
        b"S2RCommandApi" => std::ptr::from_ref(&*COMMAND).cast(),
        b"S2RConsoleApi" => std::ptr::from_ref(&*CONSOLE).cast(),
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
            static API: std::sync::LazyLock<source2rust_abi::S2RNavMeshApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RNavMeshApi::default);
            std::ptr::from_ref(&*API).cast()
        }
        b"S2RTraceApi" => {
            static TRACE: std::sync::LazyLock<source2rust_abi::S2RTraceApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RTraceApi::default);
            (&*TRACE as *const source2rust_abi::S2RTraceApi).cast()
        }
        b"S2RCustomHudApi" => {
            static CUSTOM_HUD: std::sync::LazyLock<source2rust_abi::S2RCustomHudApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RCustomHudApi::default);
            std::ptr::from_ref(&*CUSTOM_HUD).cast()
        }
        b"S2REngineApi" => {
            static ENGINE: std::sync::LazyLock<source2rust_abi::S2REngineApi> =
                std::sync::LazyLock::new(source2rust_abi::S2REngineApi::default);
            std::ptr::from_ref(&*ENGINE).cast()
        }
        b"S2RUserMessageApi" => {
            static USER_MESSAGE: std::sync::LazyLock<source2rust_abi::S2RUserMessageApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RUserMessageApi::default);
            std::ptr::from_ref(&*USER_MESSAGE).cast()
        }
        _ => std::ptr::null(),
    }
}
unsafe extern "C" fn log(_: u32, _: *const c_char) {}

#[test]
fn string_reads_retry_only_when_the_buffer_is_too_small() {
    let host = S2RHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { __host::init_host(&host) });
    let field = SchemaObject::from_entity(1).follow(c"Example", c"text");

    TEXT.set(vec![b'a'; 512]);
    assert_eq!(field.read_string().unwrap(), "a".repeat(512));
    assert_eq!(STRING_READS.get(), 1);

    TEXT.with_borrow_mut(|text| text.push(b'b'));
    STRING_READS.set(0);
    assert_eq!(field.read_string().unwrap(), format!("{}b", "a".repeat(512)));
    assert_eq!(STRING_READS.get(), 2);

    for prefix in ["Hello \u{1f30d} ".to_owned(), "\u{1f30d}".repeat(150)] {
        let mut bytes = prefix.as_bytes().to_vec();
        bytes.extend_from_slice(&[0xf0, 0x90, 0x80]);
        TEXT.set(bytes);
        assert_eq!(field.read_string().unwrap(), format!("{prefix}\u{fffd}"));
    }

    LIVE.set(false);
    STRING_READS.set(0);
    assert_eq!(field.read_string(), Err(ApiError::SchemaAccessFailed));
    assert_eq!(STRING_READS.get(), 1);
    __host::clear_host();
}

#[test]
fn long_paths_preserve_fields_indices_and_the_parent_path() {
    let host = S2RHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { __host::init_host(&host) });
    let parent = SchemaObject::from_entity(1)
        .follow(c"Entity", c"body")
        .follow(c"Body", c"node")
        .follow(c"Node", c"children")
        .element(2)
        .unwrap();
    let field = parent.follow(c"Node", c"scale");
    field
        .write_value(S2RSchemaValueType::Float32, &0.5f32.to_ne_bytes(), false)
        .unwrap();
    FIELDS.with_borrow(|fields| {
        assert_eq!(fields["Entity::bodyBody::nodeNode::children[2]Node::scale"].1, 0.5f32.to_ne_bytes());
    });
    assert_eq!(field.read_value::<4>(S2RSchemaValueType::Float32), Ok(0.5f32.to_ne_bytes()));
    parent.write_value(S2RSchemaValueType::UInt8, &[7], false).unwrap();
    FIELDS.with_borrow(|fields| assert_eq!(fields["Entity::bodyBody::nodeNode::children[2]"].1, [7]));
    __host::clear_host();
}

#[test]
fn generated_values_preserve_widths_strings_and_collection_paths() {
    let host = S2RHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { __host::init_host(&host) });
    let entity = wrappers::CBaseEntity::from_handle(1).unwrap();
    entity.set_move_type(MoveType_t::MOVETYPE_NOCLIP);
    assert_eq!(entity.move_type(), MoveType_t::MOVETYPE_NOCLIP);
    FIELDS.with_borrow(|fields| assert_eq!(fields["CBaseEntity::m_MoveType"], (S2RSchemaValueType::Enum8, vec![7])));
    entity.try_set_team_num(255).unwrap();
    assert_eq!(entity.team_num(), 255);

    const TEAM: SchemaField<u8> = SchemaField::new(c"CBaseEntity", c"m_iTeamNum");
    let notices = NOTICES.get();
    TEAM.set(entity.schema(), &2, false);
    assert_eq!(TEAM.try_get(entity.schema()), Ok(2));
    assert_eq!(NOTICES.get(), notices);
    TEAM.state_changed(entity.schema());
    assert_eq!(NOTICES.get(), notices + 1);

    let controller = wrappers::CBasePlayerController::from_handle(1).unwrap();
    controller.set_player_name("Player");
    assert_eq!(controller.player_name(), "Player");
    assert_eq!(controller.try_set_player_name("bad\0name"), Err(ApiError::InvalidString));

    let weapon = wrappers::CBasePlayerWeapon::from_handle(1).unwrap();
    let ammo = weapon.reserve_ammo();
    ammo.try_set(0, 10).unwrap();
    ammo.set(1, 20);
    ammo.set(2, 300);
    assert_eq!(ammo.iter().collect::<Vec<_>>(), [10, 20, 300]);
    assert_eq!(ammo.try_get(3), Err(ApiError::SchemaAccessFailed));
    assert_eq!(ammo.try_set(3, 900), Err(ApiError::SchemaAccessFailed));
    let notices = NOTICES.get();
    ammo.set_with_state(2, 100, false);
    assert_eq!(ammo.get(2), 100);
    assert_eq!(NOTICES.get(), notices);
    ammo.state_changed();
    assert_eq!(NOTICES.get(), notices + 1);
    let vector = SchemaVector::<u64>::read_schema(SchemaObject::from_entity(1).follow(c"Example", c"vector")).unwrap();
    vector.set(2, u64::MAX);
    FIELDS.with_borrow(|fields| assert_eq!(fields["Example::vector[2]"], (S2RSchemaValueType::UInt64, vec![0xff; 8])));
    vector.try_resize(4).unwrap();
    assert_eq!(vector.len(), 4);
    assert_eq!(vector.get(2), u64::MAX);
    vector.clear();
    assert!(vector.is_empty());
    assert_eq!(vector.try_get(2), Err(ApiError::SchemaAccessFailed));
    LIVE.set(false);
    let notices = NOTICES.get();
    assert_eq!(entity.try_set_team_num(0), Err(ApiError::SchemaAccessFailed));
    assert_eq!(TEAM.try_state_changed(entity.schema()), Err(ApiError::SchemaAccessFailed));
    assert_eq!(vector.try_len(), Err(ApiError::SchemaAccessFailed));
    assert_eq!(NOTICES.get(), notices);
    __host::clear_host();
}
