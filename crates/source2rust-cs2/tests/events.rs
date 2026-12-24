mod common;

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::LazyLock;

use source2rust_abi::*;
use source2rust_cs2::prelude::*;

thread_local! {
    static KEYS: RefCell<Vec<CString>> = const { RefCell::new(Vec::new()) };
    static HOOKS: RefCell<Vec<(i32, RSEventCallback)>> = const { RefCell::new(Vec::new()) };
    static FREED: Cell<usize> = const { Cell::new(0) };
    static SENT: Cell<usize> = const { Cell::new(0) };
    static READS: Cell<usize> = const { Cell::new(0) };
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
    READS.set(READS.get() + 1);
    unsafe { &*event.cast::<MockEvent>() }.text.as_ptr()
}

unsafe extern "C" fn set_string(event: *mut c_void, _: u32, value: *const c_char) -> bool {
    unsafe { &mut *event.cast::<MockEvent>() }.text = unsafe { CStr::from_ptr(value) }.to_owned();
    true
}

unsafe extern "C" fn get_bool(_: *mut c_void, _: u32) -> bool {
    READS.set(READS.get() + 1);
    false
}

unsafe extern "C" fn get_handle(_: *mut c_void, _: u32) -> i32 {
    READS.set(READS.get() + 1);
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

unsafe extern "C" fn hook(_: *const c_char, mode: i32, callback: RSEventCallback) -> bool {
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

static PLAYER: std::sync::LazyLock<RSPlayerApi> = std::sync::LazyLock::new(|| RSPlayerApi {
    get_controller_handle: Some(player_handle),
    change_team: None,
    ..Default::default()
});

static LISTENER: RSListenerApi = RSListenerApi {
    unregister_listener: None,
    register_listener_with_priority: None,
};

static SCHEMA: LazyLock<RSSchemaApi> = LazyLock::new(RSSchemaApi::default);

static EVENT: LazyLock<RSEventApi> = LazyLock::new(|| RSEventApi {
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
    ..RSEventApi::default()
});

static COMMAND: LazyLock<RSCommandApi> = LazyLock::new(RSCommandApi::default);

static CONSOLE: LazyLock<RSConsoleApi> = LazyLock::new(RSConsoleApi::default);

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    static CONVAR: LazyLock<source2rust_abi::RSConVarApi> = LazyLock::new(source2rust_abi::RSConVarApi::default);
    static TIMER: LazyLock<RSTimerApi> = LazyLock::new(RSTimerApi::default);
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"RSPlayerApi" => std::ptr::from_ref(&*PLAYER).cast(),
        b"RSListenerApi" => (&raw const LISTENER).cast(),
        b"RSSchemaApi" => std::ptr::from_ref(&*SCHEMA).cast(),
        b"RSEventApi" => std::ptr::from_ref(&*EVENT).cast(),
        b"RSCommandApi" => std::ptr::from_ref(&*COMMAND).cast(),
        b"RSConsoleApi" => std::ptr::from_ref(&*CONSOLE).cast(),
        b"RSTimerApi" => std::ptr::from_ref(&*TIMER).cast(),
        b"RSConVarApi" => std::ptr::from_ref(&*CONVAR).cast(),
        b"RSEntityApi" => {
            static ENTITY: LazyLock<source2rust_abi::RSEntityApi> = LazyLock::new(source2rust_abi::RSEntityApi::default);
            std::ptr::from_ref(&*ENTITY).cast()
        }
        b"RSTransmitApi" => {
            static TRANSMIT: std::sync::LazyLock<source2rust_abi::RSTransmitApi> =
                std::sync::LazyLock::new(source2rust_abi::RSTransmitApi::default);
            std::ptr::from_ref(&*TRANSMIT).cast()
        }
        b"RSKeyValuesApi" => {
            static KEYVALUES: std::sync::LazyLock<source2rust_abi::RSKeyValuesApi> =
                std::sync::LazyLock::new(source2rust_abi::RSKeyValuesApi::default);
            (&*KEYVALUES as *const source2rust_abi::RSKeyValuesApi).cast()
        }
        b"RSTranslationApi" => {
            static API: std::sync::LazyLock<source2rust_abi::RSTranslationApi> =
                std::sync::LazyLock::new(source2rust_abi::RSTranslationApi::default);
            (&*API as *const source2rust_abi::RSTranslationApi).cast()
        }
        b"RSNavMeshApi" => {
            static API: std::sync::LazyLock<source2rust_abi::RSNavMeshApi> =
                std::sync::LazyLock::new(source2rust_abi::RSNavMeshApi::default);
            std::ptr::from_ref(&*API).cast()
        }
        b"RSTraceApi" => {
            static TRACE: std::sync::LazyLock<source2rust_abi::RSTraceApi> = std::sync::LazyLock::new(source2rust_abi::RSTraceApi::default);
            (&*TRACE as *const source2rust_abi::RSTraceApi).cast()
        }
        b"RSCustomHudApi" => {
            static CUSTOM_HUD: std::sync::LazyLock<source2rust_abi::RSCustomHudApi> =
                std::sync::LazyLock::new(source2rust_abi::RSCustomHudApi::default);
            std::ptr::from_ref(&*CUSTOM_HUD).cast()
        }
        b"RSEngineApi" => {
            static ENGINE: std::sync::LazyLock<source2rust_abi::RSEngineApi> =
                std::sync::LazyLock::new(source2rust_abi::RSEngineApi::default);
            std::ptr::from_ref(&*ENGINE).cast()
        }
        b"RSUserMessageApi" => {
            static USER_MESSAGE: std::sync::LazyLock<source2rust_abi::RSUserMessageApi> =
                std::sync::LazyLock::new(source2rust_abi::RSUserMessageApi::default);
            std::ptr::from_ref(&*USER_MESSAGE).cast()
        }
        name => common::core_service(name),
    }
}

unsafe extern "C" fn log(_: u32, _: *const c_char) {}

#[game_event_handler(PRE)]
fn weapon_fire<'a>(event: WeaponFireEvent, info: GameEventInfo<'a>) -> Action {
    assert!(event.userid.is_none());
    assert!(event.userid_pawn.is_none());
    info.event().set_string("weapon", "changed");
    assert_eq!(event.weapon, "ak47");
    SNAPSHOT.set(event.weapon);
    info.set_dont_broadcast(true);
    Action::Handled
}

#[game_event_handler(WeaponFireEvent)]
fn weapon_only(event: GameEvent<'_>) {
    SNAPSHOT.set(event.get_string("weapon"));
}

#[test]
fn typed_callbacks_copy_strings_and_created_events_are_consumed_once() {
    let host = RSHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&host) });
    source2rust_host::events::game_events::register_all().unwrap();
    let hooks = HOOKS.take();
    let callback = |mode| hooks.iter().find(|hook| hook.0 == mode).unwrap().1;
    let mut context = RSEventContext { dont_broadcast: false };
    let pointer = unsafe { create(c"weapon_fire".as_ptr(), true) };
    assert_eq!(unsafe { callback(EVENT_HOOK_PRE)(pointer, &mut context) }, Action::Handled as i32);
    assert!(context.dont_broadcast);
    assert_eq!(SNAPSHOT.take(), "ak47");
    assert_eq!(READS.take(), 5);

    assert_eq!(unsafe { callback(EVENT_HOOK_POST)(pointer, &mut context) }, Action::Continue as i32);
    assert_eq!(SNAPSHOT.take(), "changed");
    assert_eq!(READS.take(), 1);
    unsafe { cancel(pointer) };

    register_event!(WeaponFireEvent, weapon_fire);
    register_event!(WeaponFireEvent, pOsT, weapon_fire);
    assert_eq!(HOOKS.take().iter().map(|(mode, _)| *mode).collect::<Vec<_>>(), [EVENT_HOOK_POST; 2]);

    fn snapshot_only(event: WeaponFireEvent) {
        SNAPSHOT.set(event.weapon);
    }
    register_event!(WeaponFireEvent, snapshot_only);
    let (_, callback) = HOOKS.take()[0];
    let pointer = unsafe { create(c"weapon_fire".as_ptr(), true) };
    assert_eq!(unsafe { callback(pointer, &mut context) }, Action::Continue as i32);
    assert_eq!(SNAPSHOT.take(), "ak47");
    assert_eq!(READS.take(), 5);

    fn suppress<'a>(_event: GameEvent<'a>, info: GameEventInfo<'a>) -> Action {
        info.set_dont_broadcast(true);
        Action::Stop
    }
    register_event!(WeaponFireEvent, pre, suppress);
    let (mode, callback) = HOOKS.take()[0];
    assert_eq!(mode, EVENT_HOOK_PRE);
    context.dont_broadcast = false;
    assert_eq!(unsafe { callback(pointer, &mut context) }, Action::Stop as i32);
    assert!(context.dont_broadcast);
    assert_eq!(READS.take(), 0);
    unsafe { cancel(pointer) };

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

    let host = RSHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&host) });
    register_event!(SharedEvent, pre, event);
    let (_, callback) = HOOKS.with_borrow(|hooks| hooks[0]);
    let mut context = RSEventContext { dont_broadcast: false };
    let pointer = unsafe { create(c"shared_event".as_ptr(), true) };
    assert_eq!(unsafe { callback(pointer, &mut context) }, Action::Handled as i32);
    assert!(context.dont_broadcast);
    unsafe { cancel(pointer) };
    source2rust_host::clear_host();
}
