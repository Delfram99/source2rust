use std::cell::{Cell, RefCell};
use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::LazyLock;

use source2rust_abi::*;
use source2rust_cs2::prelude::*;

thread_local! {
    static KEYS: RefCell<Vec<CString>> = const { RefCell::new(Vec::new()) };
    static HOOKS: RefCell<Vec<(i32, S2REventCallback)>> = const { RefCell::new(Vec::new()) };
    static FREED: Cell<usize> = const { Cell::new(0) };
    static SENT: Cell<usize> = const { Cell::new(0) };
    static SNAPSHOT: RefCell<String> = const { RefCell::new(String::new()) };
    static PLAYER_HANDLE: Cell<i32> = const { Cell::new(12345) };
    static PLAYER_FIELDS: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };
}

struct MockEvent {
    text: CString,
}

unsafe extern "C" fn intern(key: *const c_char) -> u32 {
    let key = unsafe { CStr::from_ptr(key) };
    KEYS.with_borrow_mut(|keys| {
        if let Some(index) = keys.iter().position(|existing| existing == key) {
            return index as u32;
        }
        keys.push(key.to_owned());
        (keys.len() - 1) as u32
    })
}

unsafe extern "C" fn get_string(event: *mut c_void, _: u32) -> *const c_char {
    unsafe { &*event.cast::<MockEvent>() }.text.as_ptr()
}

unsafe extern "C" fn set_string(event: *mut c_void, _: u32, value: *const c_char) -> bool {
    unsafe { &mut *event.cast::<MockEvent>() }.text = unsafe { CStr::from_ptr(value) }.to_owned();
    true
}

unsafe extern "C" fn get_bool(_: *mut c_void, _: u32) -> bool {
    false
}
unsafe extern "C" fn get_handle(_: *mut c_void, _: u32) -> i32 {
    -1
}

unsafe extern "C" fn create(_: *const c_char, _: bool) -> *mut c_void {
    Box::into_raw(Box::new(MockEvent { text: c"ak47".to_owned() })).cast()
}

unsafe extern "C" fn cancel(event: *mut c_void) -> bool {
    drop(unsafe { Box::from_raw(event.cast::<MockEvent>()) });
    FREED.set(FREED.get() + 1);
    true
}

unsafe extern "C" fn fire(event: *mut c_void, _: bool) -> bool {
    unsafe { cancel(event) };
    false
}

unsafe extern "C" fn fire_to_client(event: *mut c_void, slot: i32) -> bool {
    assert!(!event.is_null());
    assert_eq!(slot, 0);
    SENT.set(SENT.get() + 1);
    true
}

unsafe extern "C" fn hook(_: *const c_char, mode: i32, callback: S2REventCallback) -> bool {
    HOOKS.with_borrow_mut(|hooks| hooks.push((mode, callback)));
    true
}

unsafe extern "C" fn player_handle(slot: i32) -> i32 {
    if slot == 0 { PLAYER_HANDLE.get() } else { -1 }
}

unsafe extern "C" fn set_player_slot(_: *mut c_void, _: u32, slot: i32) -> bool {
    PLAYER_FIELDS.with_borrow_mut(|slots| slots.push(slot));
    true
}

static PLAYER: std::sync::LazyLock<S2RPlayerApi> = std::sync::LazyLock::new(|| S2RPlayerApi {
    get_controller_handle: Some(player_handle),
    change_team: None,
    ..Default::default()
});

static LISTENER: S2RListenerApi = S2RListenerApi {
    register_listener: None,
    unregister_listener: None,
    register_listener_with_priority: None,
};

static SCHEMA: LazyLock<S2RSchemaApi> = LazyLock::new(S2RSchemaApi::default);

static EVENT: LazyLock<S2REventApi> = LazyLock::new(|| S2REventApi {
    hook_event: Some(hook),
    event_intern_key: Some(intern),
    event_get_string_by_key: Some(get_string),
    event_set_string_by_key: Some(set_string),
    event_get_bool_by_key: Some(get_bool),
    event_get_player_controller_handle_by_key: Some(get_handle),
    event_get_player_pawn_handle_by_key: Some(get_handle),
    event_get_player_slot_by_key: Some(get_handle),
    event_set_player_slot_by_key: Some(set_player_slot),
    create_event: Some(create),
    fire_event: Some(fire),
    fire_event_to_client: Some(fire_to_client),
    cancel_event: Some(cancel),
    ..S2REventApi::default()
});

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

#[game_event_handler(PRE)]
fn weapon_fire(event: WeaponFireEvent, info: GameEventInfo<'_>) -> Action {
    assert!(event.userid.is_none());
    assert!(event.userid_pawn.is_none());
    info.event().set_string("weapon", "changed");
    assert_eq!(event.weapon, "ak47");
    SNAPSHOT.set(event.weapon);
    info.set_dont_broadcast(true);
    Action::Handled
}

#[test]
fn typed_callbacks_copy_strings_and_created_events_are_consumed_once() {
    let host = S2RHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&host) });
    source2rust_host::events::game_events::register_all().unwrap();
    let (mode, callback) = HOOKS.with_borrow(|hooks| hooks[0]);
    assert_eq!(mode, EVENT_HOOK_PRE);
    let mut context = S2REventContext { dont_broadcast: false };
    let pointer = unsafe { create(c"weapon_fire".as_ptr(), true) };
    assert_eq!(unsafe { callback(pointer, &mut context) }, Action::Handled as i32);
    assert!(context.dont_broadcast);
    assert_eq!(SNAPSHOT.take(), "ak47");
    unsafe { cancel(pointer) };

    register_event!(WeaponFireEvent, weapon_fire);
    register_event!(WeaponFireEvent, pOsT, weapon_fire);
    HOOKS.with_borrow(|hooks| assert_eq!(hooks[1..].iter().map(|(mode, _)| *mode).collect::<Vec<_>>(), [EVENT_HOOK_POST; 2]));

    let owned = WeaponFireEvent::create(true);
    let before = FREED.get();
    let player = CCSPlayerController::from_slot(0).unwrap();
    owned.event().fire_to_client(&player);
    owned.event().set_player("userid", Some(&player));
    owned.event().set_player("userid", None);
    PLAYER_FIELDS.with_borrow(|slots| assert_eq!(slots.as_slice(), &[0, -1]));
    PLAYER_HANDLE.set(54321);
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| owned.event().fire_to_client(&player))).is_err());
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| owned.event().set_player("userid", Some(&player)))).is_err());
    assert_eq!(SENT.get(), 1);
    assert_eq!(FREED.get(), before);
    assert!(!owned.fire(false));
    assert_eq!(FREED.get(), before + 1);
    drop(OwnedEvent::create("round_start", true));
    assert_eq!(FREED.get(), before + 2);
    OwnedEvent::create("round_start", true).cancel();
    assert_eq!(FREED.get(), before + 3);
    source2rust_host::clear_host();
}

#[test]
fn shared_event_contract_works_inside_a_game_sdk_plugin() {
    use source2rust_sdk::{Client, events::TypedGameEventInfo};

    struct SharedEvent;
    impl EventSpec for SharedEvent {
        type Player = Client;
        const NAME: &'static str = "shared_event";

        fn from_event(_: &source2rust_sdk::events::GameEvent<'_>) -> Self {
            Self
        }
    }
    fn event(_: SharedEvent, info: TypedGameEventInfo<'_, Client>) -> Action {
        info.set_dont_broadcast(true);
        Action::Handled
    }

    let host = S2RHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&host) });
    register_event!(SharedEvent, pre, event);
    let (_, callback) = HOOKS.with_borrow(|hooks| hooks[0]);
    let mut context = S2REventContext { dont_broadcast: false };
    let pointer = unsafe { create(c"shared_event".as_ptr(), true) };
    assert_eq!(unsafe { callback(pointer, &mut context) }, Action::Handled as i32);
    assert!(context.dont_broadcast);
    unsafe { cancel(pointer) };
    source2rust_host::clear_host();
}
