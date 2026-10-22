use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_void};
use std::sync::LazyLock;

use source2rust_cs2::__abi::*;
use source2rust_cs2::{__host, ApiError, CCSPlayerController, Damage, Sound};

const CONTROLLER: i32 = 0x81230002_u32 as i32;
const PAWN: i32 = 0x92340045_u32 as i32;
const WEAPON: i32 = 0x94350046_u32 as i32;

unsafe extern "C" fn accept_entity_input(
    object: *const S2RSchemaObject,
    input: *const c_char,
    activator: *const S2RSchemaObject,
    caller: *const S2RSchemaObject,
    value: *const c_char,
) -> bool {
    unsafe {
        assert_eq!(object_path(object), PAWN);
        assert_eq!(CStr::from_ptr(input), c"SetHealth");
        assert!(activator.is_null());
        assert_eq!(object_path(caller), CONTROLLER);
        assert_eq!(CStr::from_ptr(value), c"42");
    }
    NATIVE_ENTITY.with_borrow_mut(|state| state.calls += 1);
    LIVE.get()
}

unsafe extern "C" fn teleport_entity(
    object: *const S2RSchemaObject,
    position: *const f32,
    angles: *const f32,
    velocity: *const f32,
) -> bool {
    unsafe {
        assert_eq!(object_path(object), PAWN);
        assert!(position.is_null() && angles.is_null());
        assert_eq!(std::slice::from_raw_parts(velocity, 3), [1.0, 2.0, 3.0]);
    }
    NATIVE_ENTITY.with_borrow_mut(|state| state.calls += 1);
    LIVE.get()
}

#[test]
fn entity_inputs_keep_optional_objects_and_teleport_components_distinct() {
    let host = S2RHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { __host::init_host(&host) });
    let player = CCSPlayerController::from_slot(1).unwrap();
    let pawn = player.pawn();
    pawn.accept_input("SetHealth", None, Some(&player), "42");
    pawn.teleport(None, None, Some(&source2rust_cs2::schema::Vector { x: 1.0, y: 2.0, z: 3.0 }));
    assert_eq!(
        __host::entities::accept_entity_input(pawn.schema(), "SetHealth", None, Some(player.schema()), "42\0Kill"),
        Err(ApiError::InvalidString)
    );
    NATIVE_ENTITY.with_borrow(|state| assert_eq!(state.calls, 2));
    LIVE.set(false);
    assert_eq!(
        __host::entities::teleport_entity(pawn.schema(), None, None, Some(&[1.0, 2.0, 3.0])),
        Err(ApiError::EntityOperationFailed)
    );
    __host::clear_host();
}

#[derive(Default)]
struct NativeEntityState {
    gravity: f32,
    name: String,
    sound: Option<(String, i32, f32, f32)>,
    team: i32,
    calls: usize,
    collision_group: u8,
    collision_updates: usize,
    damage: Option<([i32; 4], S2RDamageParams)>,
}

unsafe extern "C" fn take_damage(
    object: *const S2RSchemaObject,
    inflictor: *const S2RSchemaObject,
    attacker: *const S2RSchemaObject,
    ability: *const S2RSchemaObject,
    params: *const S2RDamageParams,
) -> bool {
    let actors = [object, inflictor, attacker, ability].map(|actor| {
        if actor.is_null() {
            INVALID_ENTITY_HANDLE
        } else {
            unsafe { object_path(actor) }
        }
    });
    NATIVE_ENTITY.with_borrow_mut(|state| {
        state.calls += 1;
        state.damage = Some((actors, unsafe { *params }));
    });
    LIVE.get()
}

#[test]
fn damage_uses_one_call_with_typed_actors_and_optional_parameters() {
    use source2rust_cs2::schema::{
        Vector,
        enums::{DamageTypes_t, TakeDamageFlags_t},
        wrappers::CBaseEntity,
    };

    let host = S2RHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };
    assert!(unsafe { __host::init_host(&host) });
    let pawn = CCSPlayerController::from_slot(1).unwrap().pawn();
    let weapon = CBaseEntity::from_handle(WEAPON).unwrap();
    NATIVE_ENTITY.with_borrow_mut(|state| state.calls = 0);

    pawn.take_damage(&Damage::new(25.0));
    NATIVE_ENTITY.with_borrow(|state| {
        let (actors, params) = state.damage.unwrap();
        assert_eq!(state.calls, 1);
        assert_eq!(actors, [PAWN, -1, -1, -1]);
        assert_eq!(params.damage, 25.0);
        assert_eq!(params.damage_type, DamageTypes_t::DMG_GENERIC.0);
        assert_eq!(params.damage_flags, TakeDamageFlags_t::DFLAG_NONE.0);
        assert_eq!(params.force, [0.0; 3]);
        assert_eq!(params.position, [0.0; 3]);
    });

    let damage = Damage::new(12.5)
        .attacker(&pawn)
        .inflictor(&weapon)
        .ability(&weapon)
        .damage_type(DamageTypes_t::DMG_BLAST)
        .flags(TakeDamageFlags_t::DFLAG_IGNORE_ARMOR)
        .force(Vector::new(1.0, 2.0, 3.0))
        .position(Vector::new(4.0, 5.0, 6.0));
    pawn.take_damage(&damage);
    NATIVE_ENTITY.with_borrow(|state| {
        let (actors, params) = state.damage.unwrap();
        assert_eq!(state.calls, 2);
        assert_eq!(actors, [PAWN, WEAPON, PAWN, WEAPON]);
        assert_eq!(params.damage, 12.5);
        assert_eq!(params.damage_type, DamageTypes_t::DMG_BLAST.0);
        assert_eq!(params.damage_flags, TakeDamageFlags_t::DFLAG_IGNORE_ARMOR.0);
        assert_eq!(params.force, [1.0, 2.0, 3.0]);
        assert_eq!(params.position, [4.0, 5.0, 6.0]);
    });

    LIVE.set(false);
    assert_eq!(
        __host::entities::take_damage(pawn.schema(), None, None, None, &S2RDamageParams::default()),
        Err(ApiError::EntityOperationFailed),
    );
    assert!(std::panic::catch_unwind(|| pawn.take_damage(&damage)).is_err());
    __host::clear_host();
    assert_eq!(
        __host::entities::take_damage(pawn.schema(), None, None, None, &S2RDamageParams::default()),
        Err(ApiError::NotInitialized),
    );
}

thread_local! {
    static PAWN_HANDLE: Cell<i32> = const { Cell::new(PAWN) };
    static LIVE: Cell<bool> = const { Cell::new(true) };
    static HEALTH: Cell<i32> = const { Cell::new(100) };
    static SCALE: Cell<f32> = const { Cell::new(1.0) };
    static DAMAGE: Cell<u8> = const { Cell::new(1) };
    static NOTIFICATIONS: Cell<usize> = const { Cell::new(0) };
    static PATH: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    static CALLBACK: Cell<Option<unsafe extern "C" fn(bool, bool, bool)>> = const { Cell::new(None) };
    static COMPLETED: Cell<bool> = const { Cell::new(false) };
    static ERRORS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static MODEL: RefCell<String> = const { RefCell::new(String::new()) };
    static HAS_SKELETON: Cell<bool> = const { Cell::new(true) };
    static HAS_VDATA: Cell<bool> = const { Cell::new(true) };
    static HAS_DERIVED_SERVICES: Cell<bool> = const { Cell::new(true) };
    static NATIVE_ENTITY: RefCell<NativeEntityState> = RefCell::new(NativeEntityState::default());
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
                if field.index == SCHEMA_PATH_SKELETON_INSTANCE {
                    assert!(field.class_name.is_null() && field.field_name.is_null());
                    return ("CGameSceneNode".to_owned(), "GetSkeletonInstance".to_owned());
                }
                if field.index == SCHEMA_PATH_VDATA {
                    assert!(field.class_name.is_null() && field.field_name.is_null());
                    return ("CBaseEntity".to_owned(), "GetVData".to_owned());
                }
                (
                    CStr::from_ptr(field.class_name).to_str().unwrap().to_owned(),
                    CStr::from_ptr(field.field_name).to_str().unwrap().to_owned(),
                )
            })
            .collect();
    });
    object.entity_handle
}

unsafe extern "C" fn valid(object: *const S2RSchemaObject, class: *const c_char) -> bool {
    let handle = unsafe { object_path(object) };
    if unsafe { CStr::from_ptr(class) } == c"CSkeletonInstance" && !HAS_SKELETON.get() {
        return false;
    }
    if unsafe { CStr::from_ptr(class) } == c"CCSPlayer_WeaponServices" {
        return LIVE.get()
            && HAS_DERIVED_SERVICES.get()
            && PATH.with_borrow(|path| path.last().is_some_and(|(_, field)| field == "m_pWeaponServices"));
    }
    if unsafe { CStr::from_ptr(class) } == c"CCSWeaponBaseVData" {
        return LIVE.get() && HAS_VDATA.get() && PATH.with_borrow(|path| path.last().is_some_and(|(_, field)| field == "GetVData"));
    }
    handle == CONTROLLER || ((handle == CONTROLLER + 1 || handle == PAWN || handle == WEAPON) && LIVE.get())
}

unsafe extern "C" fn set_collision_group(object: *const S2RSchemaObject, group: u8) -> bool {
    if unsafe { object_path(object) } != PAWN || !LIVE.get() {
        return false;
    }
    NATIVE_ENTITY.with_borrow_mut(|state| {
        state.collision_group = group;
        state.collision_updates += 1;
    });
    true
}

unsafe extern "C" fn collision_rules_changed(object: *const S2RSchemaObject) -> bool {
    if unsafe { object_path(object) } != PAWN || !LIVE.get() {
        return false;
    }
    NATIVE_ENTITY.with_borrow_mut(|state| state.collision_updates += 1);
    true
}

unsafe extern "C" fn read_model(object: *const S2RSchemaObject, output: *mut u8, capacity: u32, length: *mut u32) -> bool {
    assert_eq!(unsafe { object_path(object) }, PAWN);
    PATH.with_borrow(|path| {
        let expected = [
            ("CBaseEntity", "m_CBodyComponent"),
            ("CBodyComponent", "m_pSceneNode"),
            ("CGameSceneNode", "GetSkeletonInstance"),
            ("CSkeletonInstance", "m_modelState"),
            ("CModelState", "m_ModelName"),
        ];
        assert!(path.iter().map(|(class, field)| (class.as_str(), field.as_str())).eq(expected));
    });
    if !LIVE.get() || !HAS_SKELETON.get() {
        return false;
    }
    MODEL.with_borrow(|model| {
        unsafe { length.write(model.len() as u32) };
        if capacity < model.len() as u32 {
            return false;
        }
        unsafe { std::ptr::copy_nonoverlapping(model.as_ptr(), output, model.len()) };
        true
    })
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
    if !LIVE.get() {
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

static PLAYER: std::sync::LazyLock<S2RPlayerApi> = std::sync::LazyLock::new(|| S2RPlayerApi {
    get_controller_handle: Some(controller),
    change_team: Some(change_team),
    get_voice_flags: Some(get_voice_flags),
    set_voice_flags: Some(set_voice_flags),
    get_listen_override: Some(get_listen_override),
    set_listen_override: Some(set_listen_override),
    ..Default::default()
});

thread_local! {
    static VOICE_FLAGS: Cell<u8> = const { Cell::new(VOICE_NORMAL) };
    static LISTEN_OVERRIDE: Cell<u8> = const { Cell::new(LISTEN_DEFAULT) };
    static VOICE_CALLS: Cell<u32> = const { Cell::new(0) };
}

unsafe extern "C" fn get_voice_flags(object: *const S2RSchemaObject, out: *mut u8) -> bool {
    assert_eq!(unsafe { object_path(object) }, CONTROLLER);
    VOICE_CALLS.set(VOICE_CALLS.get() + 1);
    if !LIVE.get() {
        return false;
    }
    unsafe { out.write(VOICE_FLAGS.get()) };
    true
}

unsafe extern "C" fn set_voice_flags(object: *const S2RSchemaObject, flags: u8) -> bool {
    assert_eq!(unsafe { object_path(object) }, CONTROLLER);
    VOICE_CALLS.set(VOICE_CALLS.get() + 1);
    if !LIVE.get() {
        return false;
    }
    VOICE_FLAGS.set(flags);
    true
}

unsafe extern "C" fn get_listen_override(receiver: *const S2RSchemaObject, sender: *const S2RSchemaObject, out: *mut u8) -> bool {
    assert_eq!(unsafe { object_path(receiver) }, CONTROLLER);
    assert_eq!(unsafe { object_path(sender) }, CONTROLLER + 1);
    VOICE_CALLS.set(VOICE_CALLS.get() + 1);
    if !LIVE.get() {
        return false;
    }
    unsafe { out.write(LISTEN_OVERRIDE.get()) };
    true
}

unsafe extern "C" fn set_listen_override(receiver: *const S2RSchemaObject, sender: *const S2RSchemaObject, value: u8) -> bool {
    assert_eq!(unsafe { object_path(receiver) }, CONTROLLER);
    assert_eq!(unsafe { object_path(sender) }, CONTROLLER + 1);
    VOICE_CALLS.set(VOICE_CALLS.get() + 1);
    if !LIVE.get() {
        return false;
    }
    LISTEN_OVERRIDE.set(value);
    true
}

#[test]
fn voice_settings_preserve_flags_direction_and_native_failures() {
    use source2rust_cs2::players::{ListenOverride, VoiceFlags};
    use source2rust_cs2::schema::wrappers;
    let host = S2RHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { __host::init_host(&host) });
    let receiver = CCSPlayerController::from_slot(1).unwrap();
    let sender = wrappers::CCSPlayerController::from_handle(CONTROLLER + 1).unwrap();

    assert_eq!(receiver.voice_flags(), VoiceFlags::NORMAL);
    receiver.set_voice_flags(VoiceFlags::ALL | VoiceFlags::LISTEN_TEAM);
    assert_eq!(receiver.voice_flags(), VoiceFlags::ALL | VoiceFlags::LISTEN_TEAM);
    assert_eq!(VOICE_FLAGS.get(), VOICE_ALL | VOICE_LISTEN_TEAM);
    receiver.set_voice_flags(VoiceFlags::NORMAL);
    assert_eq!(VOICE_FLAGS.get(), 0);
    for value in [ListenOverride::Hear, ListenOverride::Mute, ListenOverride::Default] {
        receiver.set_listen_override(&sender, value);
        assert_eq!(receiver.get_listen_override(&sender), value);
    }
    assert_eq!(VOICE_CALLS.get(), 10); // Each operation makes exactly one native call.

    LIVE.set(false);
    assert_eq!(__host::players::get_voice_flags(receiver.schema()), Err(ApiError::InvalidPlayer));
    assert_eq!(
        __host::players::set_voice_flags(receiver.schema(), VOICE_MUTED),
        Err(ApiError::EntityOperationFailed)
    );
    assert_eq!(
        __host::players::get_listen_override(receiver.schema(), sender.schema()),
        Err(ApiError::InvalidPlayer)
    );
    assert_eq!(
        __host::players::set_listen_override(receiver.schema(), sender.schema(), LISTEN_HEAR),
        Err(ApiError::EntityOperationFailed)
    );
    __host::clear_host();
}

unsafe extern "C" fn set_model(object: *const S2RSchemaObject, model: *const c_char) -> bool {
    if unsafe { object_path(object) } != PAWN || !LIVE.get() {
        return false;
    }
    PATH.with_borrow(|path| assert!(path.is_empty()));
    MODEL.set(unsafe { CStr::from_ptr(model) }.to_str().unwrap().to_owned());
    true
}

unsafe fn live_entity(object: *const S2RSchemaObject) -> Option<i32> {
    let handle = unsafe { object_path(object) };
    (LIVE.get() && matches!(handle, CONTROLLER | PAWN)).then_some(handle)
}

unsafe extern "C" fn set_gravity(object: *const S2RSchemaObject, scale: f32) -> bool {
    if unsafe { live_entity(object) }.is_none() {
        return false;
    }
    NATIVE_ENTITY.with_borrow_mut(|state| {
        state.gravity = scale;
        state.calls += 1;
    });
    true
}

unsafe extern "C" fn set_entity_name(object: *const S2RSchemaObject, name: *const c_char) -> bool {
    if unsafe { live_entity(object) }.is_none() {
        return false;
    }
    NATIVE_ENTITY.with_borrow_mut(|state| {
        state.name = unsafe { CStr::from_ptr(name) }.to_str().unwrap().to_owned();
        state.calls += 1;
    });
    true
}

unsafe extern "C" fn emit_sound_params(object: *const S2RSchemaObject, sound: *const c_char, pitch: i32, volume: f32, delay: f32) -> bool {
    if unsafe { live_entity(object) }.is_none() {
        return false;
    }
    NATIVE_ENTITY.with_borrow_mut(|state| {
        state.sound = Some((unsafe { CStr::from_ptr(sound) }.to_str().unwrap().to_owned(), pitch, volume, delay));
        state.calls += 1;
    });
    true
}

unsafe extern "C" fn change_team(object: *const S2RSchemaObject, team: i32) -> bool {
    if unsafe { live_entity(object) } != Some(CONTROLLER) {
        return false;
    }
    NATIVE_ENTITY.with_borrow_mut(|state| {
        state.team = team;
        state.calls += 1;
    });
    true
}

unsafe extern "C" fn is_player_pawn(object: *const S2RSchemaObject, out_value: *mut u8) -> bool {
    let Some(handle) = (unsafe { live_entity(object) }) else {
        return false;
    };
    unsafe { out_value.write(u8::from(handle == PAWN)) };
    true
}

unsafe extern "C" fn is_player_controller(object: *const S2RSchemaObject, out_value: *mut u8) -> bool {
    let Some(handle) = (unsafe { live_entity(object) }) else {
        return false;
    };
    unsafe { out_value.write(u8::from(handle == CONTROLLER)) };
    true
}

static LISTENER: S2RListenerApi = S2RListenerApi {
    register_listener: None,
    unregister_listener: None,
    register_listener_with_priority: Some(register_listener),
};

static SCHEMA: LazyLock<S2RSchemaApi> = LazyLock::new(|| S2RSchemaApi {
    schema_get_int: Some(get_int),
    schema_set_int: Some(set_int),
    schema_set_float: Some(set_float),
    schema_get_bool: Some(get_bool),
    schema_set_bool: Some(set_bool),
    schema_get_handle: Some(get_handle),
    schema_is_valid: Some(valid),
    schema_read_string: Some(read_model),
    ..S2RSchemaApi::default()
});

static EVENT: LazyLock<S2REventApi> = LazyLock::new(S2REventApi::default);

static COMMAND: LazyLock<S2RCommandApi> = LazyLock::new(S2RCommandApi::default);

static CONSOLE: LazyLock<S2RConsoleApi> = LazyLock::new(S2RConsoleApi::default);

unsafe extern "C" fn interface(name: *const c_char, version: i32) -> *const c_void {
    static CONVAR: LazyLock<source2rust_abi::S2RConVarApi> = LazyLock::new(source2rust_abi::S2RConVarApi::default);
    static TIMER: LazyLock<S2RTimerApi> = LazyLock::new(S2RTimerApi::default);
    assert_eq!(version, 1);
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
            static ENTITY: LazyLock<S2REntityApi> = LazyLock::new(|| S2REntityApi {
                take_damage: Some(take_damage),
                set_model: Some(set_model),
                set_gravity: Some(set_gravity),
                set_entity_name: Some(set_entity_name),
                is_entity_player_pawn: Some(is_player_pawn),
                is_entity_player_controller: Some(is_player_controller),
                set_collision_group: Some(set_collision_group),
                collision_rules_changed: Some(collision_rules_changed),
                accept_entity_input: Some(accept_entity_input),
                queue_entity_input: Some(interaction_tests::queue_input),
                set_entity_owner: Some(interaction_tests::set_owner),
                passes_trigger_filters: Some(interaction_tests::passes_filters),
                start_touch_entity: Some(interaction_tests::touch::<0>),
                touch_entity: Some(interaction_tests::touch::<1>),
                end_touch_entity: Some(interaction_tests::touch::<2>),
                teleport_entity: Some(teleport_entity),
                ..Default::default()
            });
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
                std::sync::LazyLock::new(|| source2rust_abi::S2RCustomHudApi {
                    create: Some(custom_hud_test::create),
                    set_has_class: Some(custom_hud_test::set_class),
                    set_dialog_variable_string: Some(custom_hud_test::set_variable),
                    set_input_capture_enabled: Some(custom_hud_test::set_capture),
                    is_input_capture_enabled: Some(custom_hud_test::get_capture),
                });
            std::ptr::from_ref(&*CUSTOM_HUD).cast()
        }
        b"S2REngineApi" => {
            static ENGINE: std::sync::LazyLock<source2rust_abi::S2REngineApi> =
                std::sync::LazyLock::new(|| source2rust_abi::S2REngineApi {
                    emit_sound: Some(emit_sound_params),
                    dispatch_particle: Some(interaction_tests::particle),
                    ..Default::default()
                });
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
mod interaction_tests {
    use super::*;

    thread_local! {
        static TOUCH_CALLS: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    pub(super) unsafe extern "C" fn touch<const PHASE: u8>(object: *const S2RSchemaObject, other: *const S2RSchemaObject) -> bool {
        assert_eq!(unsafe { object_path(object) }, PAWN);
        assert_eq!(unsafe { object_path(other) }, CONTROLLER);
        if !LIVE.get() {
            return false;
        }
        TOUCH_CALLS.with_borrow_mut(|calls| calls.push(PHASE));
        true
    }

    #[test]
    fn touch_methods_dispatch_each_phase_once_and_preserve_operand_order() {
        let host = S2RHostApi {
            version: 1,
            get_interface: interface,
            log,
        };
        assert!(unsafe { __host::init_host(&host) });
        LIVE.set(true);
        TOUCH_CALLS.with_borrow_mut(Vec::clear);
        let player = CCSPlayerController::from_slot(1).unwrap();
        let pawn = player.pawn();

        pawn.start_touch(&player);
        pawn.touch(&player);
        pawn.end_touch(&player);
        TOUCH_CALLS.with_borrow(|calls| assert_eq!(*calls, [0, 1, 2]));

        LIVE.set(false);
        assert_eq!(
            __host::entities::start_touch_entity(pawn.schema(), player.schema()),
            Err(ApiError::EntityOperationFailed)
        );
        assert_eq!(
            __host::entities::end_touch_entity(pawn.schema(), player.schema()),
            Err(ApiError::EntityOperationFailed)
        );
        TOUCH_CALLS.with_borrow(|calls| assert_eq!(*calls, [0, 1, 2]));
        __host::clear_host();
    }

    pub(super) unsafe extern "C" fn queue_input(
        object: *const S2RSchemaObject,
        input: *const c_char,
        activator: *const S2RSchemaObject,
        caller: *const S2RSchemaObject,
        value: *const c_char,
        delay: f32,
    ) -> bool {
        assert_eq!(delay, 0.25);
        unsafe { accept_entity_input(object, input, activator, caller, value) }
    }

    pub(super) unsafe extern "C" fn set_owner(object: *const S2RSchemaObject, owner: *const S2RSchemaObject) -> bool {
        assert_eq!(unsafe { object_path(object) }, PAWN);
        if !owner.is_null() {
            assert_eq!(unsafe { object_path(owner) }, CONTROLLER);
        }
        NATIVE_ENTITY.with_borrow_mut(|state| state.calls += 1);
        LIVE.get()
    }

    pub(super) unsafe extern "C" fn passes_filters(
        object: *const S2RSchemaObject,
        other: *const S2RSchemaObject,
        out_value: *mut u8,
    ) -> bool {
        assert_eq!(unsafe { object_path(object) }, WEAPON);
        assert_eq!(unsafe { object_path(other) }, PAWN);
        if !LIVE.get() {
            return false;
        }
        unsafe { out_value.write(0) };
        true
    }

    pub(super) unsafe extern "C" fn particle(
        object: *const S2RSchemaObject,
        name: *const c_char,
        attachment: i32,
        point: i8,
        attachment_name: *const c_char,
        recipients: u64,
    ) -> bool {
        assert_eq!(unsafe { object_path(object) }, PAWN);
        assert_eq!(unsafe { CStr::from_ptr(name) }, c"particles/example.vpcf");
        assert_eq!(unsafe { CStr::from_ptr(attachment_name) }, c"muzzle");
        assert_eq!((attachment, point, recipients), (5, 0, 1u64 << 63));
        NATIVE_ENTITY.with_borrow_mut(|state| state.calls += 1);
        LIVE.get()
    }

    #[test]
    fn nullable_owner_queued_input_and_filter_rejection_cross_the_abi() {
        let host = S2RHostApi {
            version: 1,
            get_interface: interface,
            log,
        };
        assert!(unsafe { __host::init_host(&host) });
        LIVE.set(true);
        NATIVE_ENTITY.set(NativeEntityState::default());
        let player = CCSPlayerController::from_slot(1).unwrap();
        let pawn = player.pawn();
        pawn.queue_input("SetHealth", None, Some(&player), "42", 0.25);
        pawn.set_owner(Some(&player));
        pawn.set_owner(None);
        source2rust_cs2::Particle::new("particles/example.vpcf")
            .attachment_name("muzzle")
            .recipients(1u64 << 63)
            .emit(&pawn);
        NATIVE_ENTITY.with_borrow(|state| assert_eq!(state.calls, 4));

        let trigger = __host::schema::SchemaObject::from_entity(WEAPON);
        assert_eq!(__host::entities::passes_trigger_filters(&trigger, pawn.schema()), Ok(false));
        LIVE.set(false);
        assert_eq!(
            __host::entities::passes_trigger_filters(&trigger, pawn.schema()),
            Err(ApiError::EntityOperationFailed)
        );
        assert_eq!(
            __host::entities::set_entity_owner(pawn.schema(), None),
            Err(ApiError::EntityOperationFailed)
        );
        __host::clear_host();
    }
}

mod custom_hud_test {
    use super::*;

    thread_local! {
        static CAPTURE: Cell<[bool; 2]> = const { Cell::new([false; 2]) };
        static TARGETS: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };
        static SUCCESS: Cell<bool> = const { Cell::new(true) };
    }

    pub(super) unsafe extern "C" fn create(layout: *const c_char, target: *const c_char) -> i32 {
        assert_eq!(unsafe { CStr::from_ptr(layout) }, c"example");
        assert_eq!(unsafe { CStr::from_ptr(target) }, c"");
        WEAPON
    }

    unsafe fn target(object: *const S2RSchemaObject, player: *const S2RSchemaObject) -> usize {
        assert_eq!(unsafe { (*object).entity_handle }, WEAPON);
        let handle = unsafe { player.as_ref() }.map_or(-1, |player| player.entity_handle);
        assert!(handle == -1 || handle == CONTROLLER);
        TARGETS.with_borrow_mut(|targets| targets.push(handle));
        usize::from(!player.is_null())
    }

    pub(super) unsafe extern "C" fn set_class(
        object: *const S2RSchemaObject,
        player: *const S2RSchemaObject,
        panel: *const c_char,
        class: *const c_char,
        enabled: bool,
    ) -> bool {
        unsafe { target(object, player) };
        assert_eq!(unsafe { CStr::from_ptr(panel) }, c"Root");
        assert_eq!(unsafe { CStr::from_ptr(class) }, c"visible");
        assert!(enabled);
        SUCCESS.get()
    }

    pub(super) unsafe extern "C" fn set_variable(
        object: *const S2RSchemaObject,
        player: *const S2RSchemaObject,
        panel: *const c_char,
        variable: *const c_char,
        value: *const c_char,
    ) -> bool {
        unsafe { target(object, player) };
        assert_eq!(unsafe { CStr::from_ptr(panel) }, c"Root");
        assert_eq!(unsafe { CStr::from_ptr(variable) }, c"title");
        assert_eq!(unsafe { CStr::from_ptr(value) }, c"Welcome");
        SUCCESS.get()
    }

    pub(super) unsafe extern "C" fn set_capture(object: *const S2RSchemaObject, player: *const S2RSchemaObject, enabled: bool) -> bool {
        let index = unsafe { target(object, player) };
        let mut states = CAPTURE.get();
        states[index] = enabled;
        CAPTURE.set(states);
        SUCCESS.get()
    }

    pub(super) unsafe extern "C" fn get_capture(object: *const S2RSchemaObject, player: *const S2RSchemaObject, output: *mut u8) -> bool {
        let index = unsafe { target(object, player) };
        if SUCCESS.get() {
            unsafe { output.write(u8::from(CAPTURE.get()[index])) };
            true
        } else {
            false
        }
    }

    #[test]
    fn global_and_player_hud_state_and_read_failures_stay_distinct() {
        let host = S2RHostApi {
            version: 1,
            get_interface: interface,
            log,
        };
        assert!(unsafe { __host::init_host(&host) });
        let hud = source2rust_cs2::custom_hud::create("example", None).unwrap();
        let player = CCSPlayerController::from_slot(1).unwrap();
        hud.set_has_class("Root", "visible", true);
        hud.set_has_class_for_player(&player, "Root", "visible", true);
        hud.set_dialog_variable_string("Root", "title", "Welcome");
        hud.set_dialog_variable_string_for_player(&player, "Root", "title", "Welcome");
        TARGETS.with_borrow(|targets| assert_eq!(targets, &[-1, CONTROLLER, -1, CONTROLLER]));

        hud.set_input_capture_enabled(false);
        hud.set_input_capture_enabled_for_player(&player, true);
        assert!(!hud.is_input_capture_enabled());
        assert!(hud.is_input_capture_enabled_for_player(&player));
        SUCCESS.set(false);
        assert_eq!(
            __host::custom_hud::is_input_capture_enabled(hud.schema(), None),
            Err(ApiError::CustomHudOperationFailed)
        );
        assert!(std::panic::catch_unwind(|| hud.is_input_capture_enabled()).is_err());
        __host::clear_host();
    }
}

unsafe extern "C" fn log(level: u32, message: *const c_char) {
    if level == LOG_ERROR {
        ERRORS.with_borrow_mut(|errors| errors.push(unsafe { CStr::from_ptr(message) }.to_string_lossy().into_owned()));
    }
}

unsafe extern "C" fn register_listener(id: i32, callback: *const c_void, _: i32) -> bool {
    assert_eq!(id, LISTENER_ON_GAME_FRAME);
    CALLBACK.set(Some(unsafe {
        std::mem::transmute::<*const c_void, unsafe extern "C" fn(bool, bool, bool)>(callback)
    }));
    true
}

fn schema_callback(read: bool, _: bool, _: bool) {
    let player = CCSPlayerController::from_slot(1).unwrap();
    let pawn = player.pawn();
    if read {
        let _ = pawn.health();
    } else {
        pawn.set_health(42);
    }
    COMPLETED.set(true);
}

#[test]
fn native_entity_operations_preserve_arguments_and_distinguish_false_from_failure() {
    let host = S2RHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { __host::init_host(&host) });
    let player = CCSPlayerController::from_slot(1).unwrap();
    let pawn = player.pawn();
    assert!(player.is_player_controller());
    assert!(!player.is_player_pawn());
    assert!(pawn.is_player_pawn());
    assert!(!pawn.is_player_controller());

    pawn.set_gravity(0.5);
    pawn.set_entity_name("named_entity");
    Sound::new("Player.Jump").pitch(95).volume(0.75).delay(0.25).emit(&pawn);
    player.change_team(3);
    NATIVE_ENTITY.with_borrow(|state| {
        assert_eq!(state.gravity, 0.5);
        assert_eq!(state.name, "named_entity");
        assert_eq!(
            state
                .sound
                .as_ref()
                .map(|(name, pitch, volume, delay)| (name.as_str(), *pitch, *volume, *delay)),
            Some(("Player.Jump", 95, 0.75, 0.25))
        );
        assert_eq!(state.team, 3);
        assert_eq!(state.calls, 4);
    });
    pawn.set_entity_name("");
    NATIVE_ENTITY.with_borrow(|state| assert!(state.name.is_empty()));
    assert_eq!(
        __host::entities::set_entity_name(pawn.schema(), "invalid\0name"),
        Err(ApiError::InvalidString)
    );
    assert_eq!(
        __host::engine::emit_sound(pawn.schema(), "", 100, 1.0, 0.0),
        Err(ApiError::InvalidString)
    );

    LIVE.set(false);
    assert_eq!(
        __host::entities::is_player_pawn(pawn.schema()),
        Err(ApiError::EntityOperationFailed)
    );
    assert_eq!(
        __host::entities::is_player_controller(player.schema()),
        Err(ApiError::EntityOperationFailed)
    );
    assert_eq!(
        __host::entities::set_gravity(pawn.schema(), 1.0),
        Err(ApiError::EntityOperationFailed)
    );
    assert_eq!(
        __host::players::change_team(player.schema(), 2),
        Err(ApiError::EntityOperationFailed)
    );
    NATIVE_ENTITY.with_borrow(|state| assert_eq!(state.calls, 5));
    assert_eq!(NOTIFICATIONS.get(), 0);
    __host::clear_host();
}

#[test]
fn derived_components_vdata_and_collision_operations() {
    use source2rust_cs2::schema::wrappers::{CCSPlayer_WeaponServices, CCSWeaponBase, CCSWeaponBaseVData};

    let host = S2RHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { __host::init_host(&host) });
    let pawn = CCSPlayerController::from_slot(1).unwrap().pawn();
    let services = pawn.weapon_services();
    let derived = services.cast::<CCSPlayer_WeaponServices>().unwrap();
    HAS_DERIVED_SERVICES.set(false);
    assert!(services.cast::<CCSPlayer_WeaponServices>().is_none());
    assert!(!derived.is_valid());
    HAS_DERIVED_SERVICES.set(true);
    assert!(derived.is_valid());

    assert!(pawn.cast::<CCSWeaponBaseVData>().is_none());
    let weapon = CCSWeaponBase::from_handle(WEAPON).unwrap();
    let data = weapon.v_data().unwrap();
    HAS_VDATA.set(false);
    assert!(weapon.v_data().is_none());
    assert!(!data.is_valid());

    pawn.set_collision_group(5);
    pawn.collision_rules_changed();
    NATIVE_ENTITY.with_borrow(|state| {
        assert_eq!(state.collision_group, 5);
        assert_eq!(state.collision_updates, 2);
    });
    LIVE.set(false);
    assert_eq!(
        __host::entities::set_collision_group(pawn.schema(), 8),
        Err(ApiError::EntityOperationFailed)
    );
    NATIVE_ENTITY.with_borrow(|state| assert_eq!(state.collision_updates, 2));
    __host::clear_host();
}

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
    assert_eq!(pawn.health(), 100);
    pawn.set_health(0);
    assert_eq!(pawn.try_health(), Ok(0));
    pawn.try_set_takes_damage(false).unwrap();
    assert!(!pawn.takes_damage());
    player.pawn().c_body_component().scene_node().set_scale(0.1);
    assert_eq!(SCALE.get(), 0.1);
    assert_eq!(NOTIFICATIONS.get(), 3);

    player.pawn().set_model("models/player/example.vmdl");
    MODEL.with_borrow(|model| assert_eq!(model, "models/player/example.vmdl"));
    let scene = pawn.c_body_component().scene_node();
    let skeleton = scene.get_skeleton_instance().unwrap();
    assert_eq!(skeleton.model_state().model_name(), "models/player/example.vmdl");
    MODEL.set("models/player/replacement.vmdl".to_owned());
    assert_eq!(skeleton.model_state().model_name(), "models/player/replacement.vmdl");
    HAS_SKELETON.set(false);
    assert!(scene.get_skeleton_instance().is_none());
    assert_eq!(skeleton.model_state().try_model_name(), Err(ApiError::SchemaAccessFailed));
    HAS_SKELETON.set(true);
    MODEL.set("models/player/example.vmdl".to_owned());
    assert_eq!(
        __host::entities::set_model(pawn.schema(), "bad\0model"),
        Err(ApiError::InvalidString)
    );

    PAWN_HANDLE.set(-1);
    assert!(!player.pawn().is_valid());
    assert_eq!(player.pawn().try_health(), Err(ApiError::SchemaAccessFailed));
    assert_eq!(pawn.health(), 0);
    LIVE.set(false);
    assert!(!pawn.is_valid());
    assert!(std::panic::catch_unwind(|| pawn.set_model("models/player/replacement.vmdl")).is_err());
    MODEL.with_borrow(|model| assert_eq!(model, "models/player/example.vmdl"));
    assert_eq!(pawn.try_set_health(55), Err(ApiError::SchemaAccessFailed));
    assert_eq!(HEALTH.get(), 0);
    assert_eq!(NOTIFICATIONS.get(), 3);

    PAWN_HANDLE.set(PAWN);
    source2rust_cs2::register_listener!(OnGameFrame, schema_callback);
    let callback = CALLBACK.get().unwrap();
    for read in [true, false] {
        unsafe { callback(read, false, false) };
        assert!(!COMPLETED.get());
    }
    assert_eq!(HEALTH.get(), 0);
    ERRORS.with_borrow(|errors| {
        assert_eq!(errors.len(), 2);
        assert!(
            errors
                .iter()
                .all(|error| error.contains("CBaseEntity::m_iHealth") && error.contains("native schema access failed"))
        );
    });
    LIVE.set(true);
    unsafe { callback(false, false, false) };
    assert!(COMPLETED.get());
    assert_eq!(pawn.health(), 42);

    __host::clear_host();
    assert_eq!(pawn.try_health(), Err(ApiError::NotInitialized));
}

#[test]
fn trace_result_keeps_shape_body_and_surface_distinct() {
    use source2rust_cs2::trace::{RayType, TraceResult};
    let result = TraceResult::from(source2rust_abi::S2RTraceResult {
        fraction: 0.25,
        entity_handle: -1,
        hit_offset: 3.0,
        triangle_index: 19,
        bone: 7,
        ray_type: 2,
        start_solid: true,
        exact_hit_point: true,
        body: std::ptr::without_provenance(0x1000),
        shape: std::ptr::without_provenance(0x2000),
        surface: std::ptr::without_provenance(0x3000),
        hitbox_ptr: std::ptr::without_provenance(0x4000),
        ..Default::default()
    });
    assert!(result.did_hit());
    assert!(result.is_all_solid());
    assert!(result.has_exact_hit_point());
    assert!(result.hit_entity().is_none());
    assert_eq!(result.ray_type, RayType::HULL);
    assert_eq!(result.hit_offset, 3.0);
    assert_eq!(result.triangle_index, 19);
    assert_eq!(result.hitbox_bone_index, 7);
    assert_eq!(result.body().addr(), 0x1000);
    assert_eq!(result.shape().addr(), 0x2000);
    assert_eq!(result.surface().addr(), 0x3000);
    assert_eq!(result.hitbox().addr(), 0x4000);
}
