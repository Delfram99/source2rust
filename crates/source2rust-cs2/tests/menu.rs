mod common;

use source2rust_abi::*;
use source2rust_cs2::prelude::*;
use source2rust_cs2::schema::enums::InputBitMask_t;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ffi::{CStr, c_char, c_void};
use std::sync::LazyLock;

type Lease = (i32, unsafe extern "C" fn(i32, i32));
thread_local! {
    static TICK: Cell<i32> = const { Cell::new(0) };
    static GAME_RESTART: Cell<bool> = const { Cell::new(false) };
    static CONTROLLERS: Cell<[i32; 2]> = const { Cell::new([100, 101]) };
    static PAWNS: Cell<[i32; 2]> = const { Cell::new([200, 201]) };
    static BUTTONS: Cell<[u64; 2]> = const { Cell::new([0, 0]) };
    static LANGUAGE: Cell<&'static CStr> = const { Cell::new(c"en") };
    static MOVEMENT: RefCell<BTreeMap<i32, u8>> = RefCell::new(BTreeMap::from([(200, 2), (201, 7), (300, 2)]));
    static HOOKS: RefCell<Vec<(i32, *const c_void)>> = const { RefCell::new(Vec::new()) };
    static LEASES: RefCell<BTreeMap<i32, Lease>> = RefCell::default();
    static CALLS: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<(i32, usize)>> = const { RefCell::new(Vec::new()) };
    static TRANSLATIONS: Cell<usize> = const { Cell::new(0) };
    static ERRORS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn controller(slot: i32) -> i32 {
    CONTROLLERS.get().get(slot as usize).copied().unwrap_or(-1)
}

unsafe extern "C" fn pawn(slot: i32) -> i32 {
    PAWNS.get()[slot as usize]
}

unsafe extern "C" fn in_game(_: i32) -> bool {
    true
}

unsafe extern "C" fn fake(_: i32) -> bool {
    false
}

unsafe extern "C" fn language(_: i32) -> *const c_char {
    LANGUAGE.get().as_ptr()
}

unsafe extern "C" fn tick_count() -> i32 {
    TICK.get()
}

unsafe extern "C" fn game_rules() -> i32 {
    400
}

unsafe extern "C" fn game_restart(_: *const RSSchemaObject, _: *const c_char, field: *const c_char, out: *mut u8) -> bool {
    if unsafe { CStr::from_ptr(field) } != c"m_bGameRestart" {
        return false;
    }
    unsafe { out.write(u8::from(GAME_RESTART.get())) };
    true
}

unsafe extern "C" fn valid(object: *const RSSchemaObject, _: *const c_char) -> bool {
    MOVEMENT.with_borrow(|moves| moves.contains_key(&unsafe { &*object }.entity_handle))
}

unsafe extern "C" fn read(object: *const RSSchemaObject, _: RSSchemaValueType, output: *mut u8, size: u32) -> bool {
    let object = unsafe { &*object };
    let field = unsafe { &*object.path };
    let name = unsafe { CStr::from_ptr(field.field_name) }.to_bytes();
    match name {
        b"m_MoveType" => unsafe { output.write(MOVEMENT.with_borrow(|moves| moves[&object.entity_handle])) },
        b"m_iTeamNum" => unsafe { output.write(2) },
        b"m_pMovementServices" => {
            assert_eq!(size, 8);
            let slot = PAWNS.get().iter().position(|&pawn| pawn == object.entity_handle).unwrap();
            unsafe { std::ptr::copy_nonoverlapping(BUTTONS.get()[slot].to_ne_bytes().as_ptr(), output, 8) };
        }
        _ => panic!("unexpected field"),
    }
    true
}

unsafe extern "C" fn move_type(object: *const RSSchemaObject, value: i32) -> bool {
    MOVEMENT.with_borrow_mut(|moves| moves.insert(unsafe { &*object }.entity_handle, value as u8));
    true
}

unsafe extern "C" fn register(id: i32, callback: *const c_void, _: i32) -> bool {
    HOOKS.with_borrow_mut(|hooks| hooks.push((id, callback)));
    true
}

unsafe extern "C" fn unregister(id: i32, callback: *const c_void) -> bool {
    HOOKS.with_borrow_mut(|hooks| hooks.retain(|&entry| entry != (id, callback)));
    true
}

unsafe extern "C" fn acquire(slot: i32, controller: i32, close: unsafe extern "C" fn(i32, i32)) -> bool {
    LEASES.with_borrow_mut(|leases| leases.insert(slot, (controller, close)));
    true
}

unsafe extern "C" fn release(slot: i32, _: i32) {
    LEASES.with_borrow_mut(|leases| leases.remove(&slot));
}

unsafe extern "C" fn html(slot: i32, text: *const c_char, _: i32) {
    OUTPUT.with_borrow_mut(|output| output.push((slot, text as usize)));
}

unsafe extern "C" fn translate(_: *const c_char, _: *const c_char, _: *const c_char) -> *const c_char {
    TRANSLATIONS.set(TRANSLATIONS.get() + 1);
    c"W/S Space=Select Ctrl=Exit".as_ptr()
}

unsafe extern "C" fn log(_: u32, text: *const c_char) {
    ERRORS.with_borrow_mut(|errors| errors.push(unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned()));
}

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    macro_rules! api {
        ($kind:ident, $value:expr) => {{
            static API: LazyLock<$kind> = LazyLock::new(|| $value);
            (&*API as *const $kind).cast()
        }};
    }
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"RSPlayerApi" => api!(
            RSPlayerApi,
            RSPlayerApi {
                get_controller_handle: Some(controller),
                get_current_pawn_handle: Some(pawn),
                is_in_game: Some(in_game),
                is_fake_client: Some(fake),
                get_client_language: Some(language),
                ..Default::default()
            }
        ),
        b"RSListenerApi" => api!(
            RSListenerApi,
            RSListenerApi {
                register_listener_with_priority: Some(register),
                unregister_listener: Some(unregister)
            }
        ),
        b"RSSchemaApi" => api!(
            RSSchemaApi,
            RSSchemaApi {
                schema_read: Some(read),
                schema_get_bool: Some(game_restart),
                schema_is_valid: Some(valid),
                ..Default::default()
            }
        ),
        b"RSEntityApi" => api!(
            RSEntityApi,
            RSEntityApi {
                set_entity_move_type: Some(move_type),
                ..Default::default()
            }
        ),
        b"RSConsoleApi" => api!(
            RSConsoleApi,
            RSConsoleApi {
                print_center_html: Some(html),
                ..Default::default()
            }
        ),
        b"RSTranslationApi" => api!(
            RSTranslationApi,
            RSTranslationApi {
                find: Some(translate),
                find_for_player: None
            }
        ),
        b"RSMenuApi" => api!(
            RSMenuApi,
            RSMenuApi {
                acquire: Some(acquire),
                release: Some(release)
            }
        ),
        b"RSEventApi" => api!(RSEventApi, Default::default()),
        b"RSCommandApi" => api!(RSCommandApi, Default::default()),
        b"RSTimerApi" => api!(RSTimerApi, Default::default()),
        b"RSConVarApi" => api!(RSConVarApi, Default::default()),
        b"RSTransmitApi" => api!(RSTransmitApi, Default::default()),
        b"RSUserMessageApi" => api!(RSUserMessageApi, Default::default()),
        b"RSEngineApi" => api!(
            RSEngineApi,
            RSEngineApi {
                get_game_tick_count: Some(tick_count),
                get_game_rules: Some(game_rules),
                ..Default::default()
            }
        ),
        b"RSKeyValuesApi" => api!(RSKeyValuesApi, Default::default()),
        b"RSCustomHudApi" => api!(RSCustomHudApi, Default::default()),
        b"RSTraceApi" => api!(RSTraceApi, Default::default()),
        b"RSNavMeshApi" => api!(RSNavMeshApi, Default::default()),
        name => common::core_service(name),
    }
}

fn frame() {
    TICK.set(TICK.get() + 1);
    let callback = HOOKS.with_borrow(|hooks| hooks.iter().find(|&&(id, _)| id == LISTENER_ON_GAME_FRAME).map(|&(_, call)| call));
    if let Some(callback) = callback {
        let callback: unsafe extern "C" fn(bool, bool, bool) = unsafe { std::mem::transmute(callback) };
        unsafe { callback(true, false, false) };
    }
}

fn menu() -> Menu {
    Menu::new("Menu")
        .item("Item", |player, _| {
            CALLS.with_borrow_mut(|calls| calls.push(player.slot()));
            menu::close(&player);
        })
        .build()
}

#[test]
fn cached_display_callbacks_and_cleanup_preserve_player_and_pawn_identity() {
    let host = RSHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };
    // SAFETY: All interface tables and callbacks are static test fixtures.
    assert!(unsafe { source2rust_host::init_host(&host) });
    let first = CCSPlayerController::from_slot(0).unwrap();
    let second = CCSPlayerController::from_slot(1).unwrap();
    menu::open(&first, menu());
    menu::open(&second, menu());
    assert_eq!(HOOKS.with_borrow(Vec::len), 3);
    MOVEMENT.with_borrow(|moves| {
        assert_eq!(moves[&200], 0);
        assert_eq!(moves[&201], 0);
    });
    let pointers = OUTPUT.take();
    assert_eq!(pointers.len(), 2);
    frame();
    assert_eq!(OUTPUT.take(), [pointers[1]]);
    frame();
    assert_eq!(OUTPUT.take(), [pointers[0]]);
    GAME_RESTART.set(true);
    for _ in 3..16 {
        frame();
    }
    assert!(OUTPUT.take().is_empty());
    frame();
    assert_eq!(OUTPUT.take(), [pointers[0]]);
    frame();
    assert_eq!(OUTPUT.take(), [pointers[1]]);
    assert_eq!(TRANSLATIONS.get(), 2, "unchanged menus must not be formatted again");
    BUTTONS.set([2, 2]);
    frame();
    assert_eq!(
        CALLS.with_borrow(|calls| calls.clone()),
        [0, 1],
        "both players must be processed in one frame"
    );
    assert!(HOOKS.with_borrow(|hooks| hooks.is_empty()));
    MOVEMENT.with_borrow(|moves| {
        assert_eq!(moves[&200], 2);
        assert_eq!(moves[&201], 7);
    });

    menu::open(&first, menu());
    menu::open(&first, menu());
    OUTPUT.take();
    PAWNS.set([300, 201]);
    frame();
    assert_eq!(OUTPUT.take().len(), 1, "a new pawn must refresh the menu immediately");
    MOVEMENT.with_borrow(|moves| {
        assert_eq!(moves[&200], 2);
        assert_eq!(moves[&300], 0);
    });
    menu::close(&first);
    assert_eq!(MOVEMENT.with_borrow(|moves| moves[&300]), 2);

    menu::open(&first, Menu::new("Navigate").item("A", |_, _| {}).item("B", |_, _| {}).build());
    OUTPUT.take();
    BUTTONS.set([InputBitMask_t::IN_BACK.0, 0]);
    frame();
    assert_eq!(OUTPUT.take().len(), 1, "cursor movement must redraw immediately");
    LANGUAGE.set(c"ru");
    frame();
    assert_eq!(OUTPUT.take().len(), 1, "language changes must redraw immediately");
    frame();
    assert!(OUTPUT.take().is_empty());
    menu::close(&first);

    menu::open(
        &first,
        Menu::new("Failure").item("Panic", |_, _| panic!("selection failure")).build(),
    );
    BUTTONS.set([0, 0]);
    frame();
    BUTTONS.set([2, 0]);
    frame();
    assert!(!menu::is_open(&first));
    assert_eq!(MOVEMENT.with_borrow(|moves| moves[&300]), 2);
    ERRORS.with_borrow_mut(|errors| {
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("selection failure"));
        errors.clear();
    });

    menu::open(
        &first,
        Menu::new("Replace")
            .item("Open another menu", |player, _| {
                menu::open(&player, menu());
                panic!("failure after replacement");
            })
            .build(),
    );
    BUTTONS.set([0, 0]);
    frame();
    BUTTONS.set([2, 0]);
    frame();
    assert!(menu::is_open(&first), "an old callback failure must not close its replacement");
    assert_eq!(MOVEMENT.with_borrow(|moves| moves[&300]), 0);
    assert_eq!(HOOKS.with_borrow(Vec::len), 3);
    assert_eq!(LEASES.with_borrow(BTreeMap::len), 1);
    menu::close(&first);
    assert_eq!(MOVEMENT.with_borrow(|moves| moves[&300]), 2);
    assert!(HOOKS.with_borrow(Vec::is_empty));
    assert!(LEASES.with_borrow(BTreeMap::is_empty));
    ERRORS.with_borrow_mut(|errors| {
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("failure after replacement"));
        errors.clear();
    });

    menu::open(&first, menu());
    CONTROLLERS.set([999, 101]);
    frame();
    assert!(!menu::is_open(&first));
    assert_eq!(MOVEMENT.with_borrow(|moves| moves[&300]), 2);
    CONTROLLERS.set([100, 101]);
    menu::open(&first, menu());
    let callback = HOOKS.with_borrow(|hooks| hooks.iter().find(|&&(id, _)| id == LISTENER_ON_MAP_END).unwrap().1);
    let callback: unsafe extern "C" fn() = unsafe { std::mem::transmute(callback) };
    unsafe { callback() };
    assert!(!menu::is_open(&first));
    assert_eq!(MOVEMENT.with_borrow(|moves| moves[&300]), 2);
    menu::open(&first, menu());
    let callback = HOOKS.with_borrow(|hooks| hooks.iter().find(|&&(id, _)| id == LISTENER_ON_CLIENT_DISCONNECT).unwrap().1);
    let callback: unsafe extern "C" fn(i32, i32) = unsafe { std::mem::transmute(callback) };
    unsafe { callback(0, 0) };
    assert!(!menu::is_open(&first));
    assert_eq!(MOVEMENT.with_borrow(|moves| moves[&300]), 2);
    let on_close = |player: CCSPlayerController| {
        menu::close_all();
        menu::open(&player, menu());
    };
    menu::open(&first, Menu::new("Close").on_close(on_close).build());
    menu::open(&second, menu());
    menu::close_all();
    assert!(!menu::is_open(&first), "nested cleanup must not allow menus to reopen");
    assert!(!menu::is_open(&second));
    MOVEMENT.with_borrow(|moves| {
        assert_eq!(moves[&300], 2);
        assert_eq!(moves[&201], 7);
    });
    menu::open(&first, Menu::new("Close").on_close(on_close).build());
    menu::shutdown();
    assert!(!menu::is_open(&first), "unload callbacks cannot reopen menus");
    menu::close_all();
    menu::open(&first, menu());
    assert!(!menu::is_open(&first), "cleanup after shutdown must not enable menus again");
    assert!(HOOKS.with_borrow(|hooks| hooks.is_empty()));
    assert!(LEASES.with_borrow(|leases| leases.is_empty()));
    assert!(ERRORS.with_borrow(|errors| errors.is_empty()));
    source2rust_host::clear_host();

    // A failed reload may restore the previous library in the same process.
    // SAFETY: The same static test host is still available.
    assert!(unsafe { source2rust_host::init_host(&host) });
    let restored = CCSPlayerController::from_slot(0).unwrap();
    menu::open(&restored, menu());
    assert!(menu::is_open(&restored));
    menu::shutdown();
    assert!(HOOKS.with_borrow(Vec::is_empty));
    assert!(LEASES.with_borrow(BTreeMap::is_empty));
    assert_eq!(MOVEMENT.with_borrow(|moves| moves[&300]), 2);
    source2rust_host::clear_host();
}
