mod common;

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_void};
use std::sync::LazyLock;

use source2rust_abi::*;
use source2rust_cs2::commands::targeting::process_target_string;
use source2rust_cs2::prelude::*;

#[derive(Clone)]
struct Player {
    name: &'static str,
    userid: i32,
    steam: u64,
    controller: i32,
    connected: bool,
    in_game: bool,
    bot: bool,
    hltv: bool,
    team: u8,
    life: Option<u8>,
    immune: bool,
}

#[derive(Default, Clone, Copy)]
struct Reads {
    max_players: usize,
    name: usize,
    userid: usize,
    steam: usize,
    team: usize,
    life: usize,
    aim: usize,
    immunity: usize,
}

thread_local! {
    static PLAYERS: RefCell<Vec<Player>> = const { RefCell::new(Vec::new()) };
    static READS: RefCell<Reads> = RefCell::new(Reads::default());
    static AIM: RefCell<i32> = const { RefCell::new(-1) };
    static OUTPUT: RefCell<Vec<(i32, i32, String)>> = const { RefCell::new(Vec::new()) };
    static TRANSLATIONS: RefCell<Vec<(i32, String)>> = const { RefCell::new(Vec::new()) };
    static ACTIVITY: Cell<i32> = const { Cell::new(13) };
    static DISCONNECT_ON_CONFIRMATION: Cell<bool> = const { Cell::new(false) };
}

fn player<T>(slot: i32, read: impl FnOnce(&Player) -> T) -> T {
    PLAYERS.with_borrow(|players| read(&players[slot as usize]))
}

unsafe extern "C" fn controller(slot: i32) -> i32 {
    PLAYERS.with_borrow(|players| players.get(slot as usize).map_or(-1, |player| player.controller))
}

unsafe extern "C" fn pawn(slot: i32) -> i32 {
    player(slot, |player| player.life.map_or(-1, |_| 1001 + slot))
}

unsafe extern "C" fn connected(slot: i32) -> bool {
    player(slot, |player| player.connected)
}

unsafe extern "C" fn in_game(slot: i32) -> bool {
    player(slot, |player| player.in_game)
}

unsafe extern "C" fn bot(slot: i32) -> bool {
    player(slot, |player| player.bot)
}

unsafe extern "C" fn userid(slot: i32) -> i32 {
    READS.with_borrow_mut(|reads| reads.userid += 1);
    player(slot, |player| player.userid)
}

unsafe extern "C" fn steam(slot: i32) -> u64 {
    READS.with_borrow_mut(|reads| reads.steam += 1);
    player(slot, |player| player.steam)
}

unsafe extern "C" fn max_players() -> i32 {
    READS.with_borrow_mut(|reads| reads.max_players += 1);
    PLAYERS.with_borrow(|players| players.len() as i32)
}

unsafe extern "C" fn can_target(source: i32, target: i32) -> bool {
    READS.with_borrow_mut(|reads| reads.immunity += 1);
    // The admin core owns the policy; exercise both allowed and denied responses here.
    source == 0 && player(target, |player| !player.immune)
}

unsafe extern "C" fn find_convar(name: *const c_char) -> u64 {
    u64::from(unsafe { CStr::from_ptr(name) } == c"rs_show_activity")
}

unsafe extern "C" fn read_activity(handle: u64, output: *mut i32) -> bool {
    if handle != 1 {
        return false;
    }

    unsafe { *output = ACTIVITY.get() };
    true
}

unsafe extern "C" fn player_flags(slot: i32, effective: bool) -> u32 {
    match (slot, effective) {
        (0, true) => AdminFlags::GENERIC.bits(),
        (3, true) => AdminFlags::ROOT.bits(),
        _ => 0,
    }
}

unsafe extern "C" fn aim(_: *const RSSchemaObject) -> i32 {
    READS.with_borrow_mut(|reads| reads.aim += 1);
    AIM.with_borrow(|handle| *handle)
}

unsafe extern "C" fn entity_index(handle: i32) -> i32 {
    PLAYERS.with_borrow(|players| {
        players
            .iter()
            .position(|player| player.controller == handle)
            .map_or(-1, |slot| slot as i32 + 1)
    })
}

unsafe extern "C" fn valid(object: *const RSSchemaObject, class: *const c_char) -> bool {
    let handle = unsafe { (*object).entity_handle };
    let class = unsafe { CStr::from_ptr(class) }.to_bytes();
    PLAYERS.with_borrow(|players| match class {
        b"CBasePlayerPawn" => players
            .iter()
            .enumerate()
            .any(|(slot, player)| player.life.is_some() && handle == 1001 + slot as i32),
        b"CCSPlayerController" => players.iter().any(|player| player.controller == handle),
        _ => false,
    })
}

unsafe extern "C" fn get_handle(object: *const RSSchemaObject, _: *const c_char, field: *const c_char, output: *mut i32) -> bool {
    assert_eq!(unsafe { CStr::from_ptr(field) }, c"m_hController");
    let slot = unsafe { (*object).entity_handle } - 1001;
    unsafe { *output = controller(slot) };
    true
}

unsafe extern "C" fn get_bool(object: *const RSSchemaObject, _: *const c_char, field: *const c_char, output: *mut u8) -> bool {
    assert_eq!(unsafe { CStr::from_ptr(field) }, c"m_bIsHLTV");
    let slot = unsafe { entity_index((*object).entity_handle) } - 1;
    unsafe { *output = u8::from(player(slot, |player| player.hltv)) };
    true
}

unsafe extern "C" fn read(object: *const RSSchemaObject, _: RSSchemaValueType, output: *mut u8, size: u32) -> bool {
    assert_eq!(size, 1);
    let object = unsafe { &*object };
    assert_eq!(object.path_length, 1);
    let field = unsafe { CStr::from_ptr((*object.path).field_name) };
    let value = match field.to_bytes() {
        b"m_iTeamNum" => {
            READS.with_borrow_mut(|reads| reads.team += 1);
            player(unsafe { entity_index(object.entity_handle) } - 1, |player| player.team)
        }
        b"m_lifeState" => {
            READS.with_borrow_mut(|reads| reads.life += 1);
            player(object.entity_handle - 1001, |player| player.life.unwrap())
        }
        _ => panic!("unexpected field: {field:?}"),
    };
    unsafe { *output = value };
    true
}

unsafe extern "C" fn read_string(object: *const RSSchemaObject, output: *mut u8, capacity: u32, length: *mut u32) -> bool {
    READS.with_borrow_mut(|reads| reads.name += 1);
    let slot = unsafe { entity_index((*object).entity_handle) } - 1;
    player(slot, |player| {
        unsafe { *length = player.name.len() as u32 };
        if capacity < player.name.len() as u32 {
            return false;
        }
        unsafe { std::ptr::copy_nonoverlapping(player.name.as_ptr(), output, player.name.len()) };
        true
    })
}

unsafe extern "C" fn translate(_: *const c_char, slot: i32, key: *const c_char) -> *const c_char {
    let key = unsafe { CStr::from_ptr(key) };
    TRANSLATIONS.with_borrow_mut(|calls| calls.push((slot, key.to_str().unwrap().into())));
    if key == c"activity" {
        return if slot == 1 { c"Fertig." } else { c"Done." }.as_ptr();
    }
    if key == c"command.usage_min_args" {
        return c"Usage: {0} (requires at least {1} arguments)".as_ptr();
    }
    if slot == 0 {
        c"Localized target error".as_ptr()
    } else {
        c"Server target error".as_ptr()
    }
}

unsafe extern "C" fn print(slot: i32, destination: i32, message: *const c_char) {
    OUTPUT.with_borrow_mut(|messages| messages.push((slot, destination, unsafe { CStr::from_ptr(message) }.to_str().unwrap().into())));
    if slot == 0 && DISCONNECT_ON_CONFIRMATION.replace(false) {
        PLAYERS.with_borrow_mut(|players| {
            players[0].connected = false;
            players[0].controller = -1;
        });
    }
}

unsafe extern "C" fn print_server(message: *const c_char) {
    unsafe { print(-1, 0, message) };
}

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    macro_rules! table {
        ($ty:ident $(, $field:ident: $value:expr)* $(,)?) => {{
            static TABLE: LazyLock<$ty> = LazyLock::new(|| $ty { $($field: $value,)* ..Default::default() });
            std::ptr::from_ref(&*TABLE).cast()
        }};
    }
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"RSPlayerApi" => table!(RSPlayerApi, get_controller_handle: Some(controller), get_pawn_handle: Some(pawn),
            get_max_players: Some(max_players), is_connected: Some(connected), is_in_game: Some(in_game),
            is_fake_client: Some(bot), get_userid: Some(userid), get_steamid: Some(steam), find_picker_entity: Some(aim)),
        b"RSSchemaApi" => table!(RSSchemaApi, schema_get_bool: Some(get_bool), schema_read: Some(read),
            schema_read_string: Some(read_string), schema_is_valid: Some(valid), schema_get_handle: Some(get_handle)),
        b"RSAdminApi" => table!(RSAdminApi, can_target: Some(can_target), player_flags: Some(player_flags)),
        b"RSEntityApi" => table!(RSEntityApi, ent_handle_to_index: Some(entity_index)),
        b"RSConsoleApi" => table!(RSConsoleApi, print_to_client: Some(print), print_to_server: Some(print_server)),
        b"RSTranslationApi" => table!(RSTranslationApi, find_for_player: Some(translate)),
        b"RSListenerApi" => {
            static TABLE: RSListenerApi = RSListenerApi {
                unregister_listener: None,
                register_listener_with_priority: None,
            };
            std::ptr::from_ref(&TABLE).cast()
        }
        b"RSEventApi" => table!(RSEventApi),
        b"RSCommandApi" => table!(RSCommandApi),
        b"RSTimerApi" => table!(RSTimerApi),
        b"RSConVarApi" => table!(RSConVarApi, find_convar: Some(find_convar), get_convar_i32: Some(read_activity)),
        b"RSTransmitApi" => table!(RSTransmitApi),
        b"RSUserMessageApi" => table!(RSUserMessageApi),
        b"RSEngineApi" => table!(RSEngineApi),
        b"RSKeyValuesApi" => table!(RSKeyValuesApi),
        b"RSCustomHudApi" => table!(RSCustomHudApi),
        b"RSTraceApi" => table!(RSTraceApi),
        b"RSNavMeshApi" => table!(RSNavMeshApi),
        name => common::core_service(name),
    }
}

unsafe extern "C" fn log(_: u32, _: *const c_char) {}

struct Fixture;
impl Fixture {
    fn new() -> Self {
        let names = [
            "Admin",
            "Alpha",
            "Alpha Two",
            "Protected",
            "Bot",
            "Observer",
            "Loading",
            "HLTV",
            "Disconnected",
        ];
        PLAYERS.replace(
            names
                .into_iter()
                .enumerate()
                .map(|(slot, name)| Player {
                    name,
                    userid: [41, 57, 63, 71, 100, 101, 102, 103, 104][slot],
                    steam: if matches!(slot, 4 | 6 | 7) {
                        0
                    } else {
                        76561197960265728 + [123, 247, 321, 555, 0, 600, 0, 0, 777][slot]
                    },
                    controller: 101 + slot as i32,
                    connected: slot != 8,
                    in_game: slot != 6 && slot != 8,
                    bot: slot == 4 || slot == 7,
                    hltv: slot == 7,
                    team: [3, 2, 3, 3, 2, 1, 0, 1, 2][slot],
                    life: if slot < 5 { Some(u8::from(slot == 2)) } else { None },
                    immune: slot == 3,
                })
                .collect(),
        );
        READS.replace(Reads::default());
        OUTPUT.with_borrow_mut(Vec::clear);
        TRANSLATIONS.with_borrow_mut(Vec::clear);
        AIM.replace(-1);
        assert!(unsafe {
            source2rust_host::init_host(&RSHostApi {
                version: API_VERSION as i32,
                get_interface: interface,
                log,
            })
        });
        Self
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        source2rust_host::clear_host();
    }
}

fn slots(pattern: &str, caller: Option<&CCSPlayerController>, flags: TargetFlags) -> Result<Vec<i32>, TargetError> {
    process_target_string(pattern, caller, flags).map(|players| players.iter().map(CCSPlayerController::slot).collect())
}

#[test]
fn names_are_unambiguous_before_filtering() {
    let _fixture = Fixture::new();
    let admin = CCSPlayerController::from_slot(0).unwrap();
    assert_eq!(slots("aLpHa", Some(&admin), TargetFlags::ALIVE), Err(TargetError::Ambiguous));
    assert_eq!(slots("#Alpha", Some(&admin), TargetFlags::ALIVE), Ok(vec![1]));
    assert_eq!(slots("#alpha", None, TargetFlags::empty()), Err(TargetError::NoMatch));
    assert_eq!(slots("pha Two", None, TargetFlags::empty()), Ok(vec![2]));
    PLAYERS.with_borrow_mut(|players| {
        players[2].name = "Alpha";
        players[2].immune = true;
    });
    assert_eq!(slots("#Alpha", Some(&admin), TargetFlags::empty()), Err(TargetError::Ambiguous));
    PLAYERS.with_borrow_mut(|players| players[1].name = "Zo\u{00eb}");
    assert_eq!(slots("ZO\u{00cb}", None, TargetFlags::empty()), Ok(vec![1]));
    for pattern in ["", "   "] {
        assert_eq!(slots(pattern, None, TargetFlags::empty()), Err(TargetError::NoMatch));
    }
    for pattern in ["missing", "@unknown", "#", "#57trailing"] {
        assert_eq!(slots(pattern, None, TargetFlags::empty()), Err(TargetError::NoMatch));
    }
}

#[test]
fn quoted_name_whitespace_is_not_changed_into_another_target() {
    let _fixture = Fixture::new();
    PLAYERS.with_borrow_mut(|players| {
        players[2].name = "Alpha ";
        players[3].name = " Alpha";
    });
    assert_eq!(slots("#Alpha ", None, TargetFlags::empty()), Ok(vec![2]));
    assert_eq!(slots("# Alpha", None, TargetFlags::empty()), Ok(vec![3]));
    assert_eq!(slots("Alpha ", None, TargetFlags::empty()), Ok(vec![2]));
    assert_eq!(slots(" Alpha", None, TargetFlags::empty()), Ok(vec![3]));
    assert_eq!(slots("#Alpha", None, TargetFlags::empty()), Ok(vec![1]));
    assert_eq!(slots("@all ", None, TargetFlags::empty()), Err(TargetError::NoMatch));
    with_command(-1, COMMAND_CONTEXT_CONSOLE, Some(c"#Alpha "), |command| {
        assert_eq!(command.target(0, TargetFlags::empty()).unwrap().slot(), 2);
    });
}

#[test]
fn userids_and_steam_ids_resolve_without_reading_names() {
    let _fixture = Fixture::new();
    for pattern in [
        "#57",
        "#76561197960265975",
        "#STEAM_0:1:123",
        "#STEAM_1:1:123",
        "#STEAM_1_1_123",
        "#[U:1:247]",
        "#[U_1_247]",
    ] {
        let targets = process_target_string(pattern, None, TargetFlags::empty()).unwrap();
        assert_eq!(targets[0].slot(), 1, "{pattern}");
        assert!(!targets.spilled());
    }
    for pattern in [
        "#1",
        "#2147483648",
        "#18446744073709551616",
        "#STEAM_1:2:123",
        "#STEAM_1:1:4294967295",
        "#[U:1:0]",
        "#[U:1:247]junk",
    ] {
        assert_eq!(slots(pattern, None, TargetFlags::empty()), Err(TargetError::NoMatch), "{pattern}");
    }
    assert_eq!(READS.with_borrow(|reads| reads.name), 0);
    PLAYERS.with_borrow_mut(|players| players[1].userid = 0);
    assert_eq!(slots("#0", None, TargetFlags::empty()), Ok(vec![1]));
}

#[test]
fn groups_apply_immunity_and_requested_filters() {
    let _fixture = Fixture::new();
    let admin = CCSPlayerController::from_slot(0).unwrap();
    let flags = TargetFlags::empty();
    assert_eq!(slots("@ALL", Some(&admin), flags), Ok(vec![0, 1, 2, 4, 5]));
    assert_eq!(slots("@all", None, flags), Ok(vec![0, 1, 2, 3, 4, 5]));
    assert_eq!(slots("@all", Some(&admin), TargetFlags::NO_IMMUNITY), Ok(vec![0, 1, 2, 3, 4, 5]));
    for pattern in ["@ct", "@cts"] {
        assert_eq!(slots(pattern, Some(&admin), flags), Ok(vec![0, 2]));
    }
    for pattern in ["@t", "@ts"] {
        assert_eq!(slots(pattern, Some(&admin), flags), Ok(vec![1, 4]));
    }
    for pattern in ["@human", "@humans"] {
        assert_eq!(slots(pattern, Some(&admin), flags), Ok(vec![0, 1, 2, 5]));
    }
    assert_eq!(slots("@spec", Some(&admin), flags), Ok(vec![5]));
    assert_eq!(slots("@bots", Some(&admin), flags), Ok(vec![4]));
    assert_eq!(slots("@alive", Some(&admin), flags), Ok(vec![0, 1, 4]));
    assert_eq!(slots("@dead", Some(&admin), flags), Ok(vec![2]));
    assert_eq!(slots("@t", Some(&admin), TargetFlags::NO_BOTS), Ok(vec![1]));
    assert_eq!(slots("@ct", Some(&admin), TargetFlags::ALIVE), Ok(vec![0]));
    assert_eq!(slots("@spec", Some(&admin), TargetFlags::ALIVE), Err(TargetError::EmptyFilter));
    assert_eq!(slots("Protected", Some(&admin), flags), Err(TargetError::Immune));
    let ordinary = CCSPlayerController::from_slot(1).unwrap();
    assert_eq!(slots("@me", Some(&ordinary), flags), Err(TargetError::Immune));
    assert_eq!(slots("@me", Some(&ordinary), TargetFlags::NO_IMMUNITY), Ok(vec![1]));
    assert_eq!(slots("@all", Some(&ordinary), flags), Err(TargetError::EmptyFilter));
    assert_eq!(slots("@bots", None, TargetFlags::NO_BOTS), Err(TargetError::NotHuman));
    assert_eq!(slots("Bot", None, TargetFlags::NO_BOTS), Err(TargetError::NotHuman));
    assert_eq!(slots("HLTV", None, flags), Err(TargetError::NotHuman));
    assert_eq!(slots("@alive", None, TargetFlags::DEAD), Err(TargetError::NotDead));
    assert_eq!(slots("@dead", None, TargetFlags::ALIVE), Err(TargetError::NotAlive));
    assert_eq!(slots("#Alpha", None, TargetFlags::DEAD), Err(TargetError::NotDead));
    assert_eq!(slots("Observer", None, TargetFlags::DEAD), Err(TargetError::NotDead));
    assert_eq!(slots("#Alpha Two", None, TargetFlags::ALIVE), Err(TargetError::NotAlive));
    PLAYERS.with_borrow_mut(|players| players[2].life = Some(3));
    assert_eq!(slots("@dead", None, flags), Ok(vec![2]));
}

#[test]
fn loading_clients_and_single_target_restrictions() {
    let _fixture = Fixture::new();
    assert_eq!(slots("Loading", None, TargetFlags::empty()), Err(TargetError::NotInGame));
    assert_eq!(slots("Loading", None, TargetFlags::CONNECTED), Ok(vec![6]));
    assert_eq!(slots("@all", None, TargetFlags::CONNECTED), Ok(vec![0, 1, 2, 3, 4, 5, 6]));
    assert_eq!(slots("Disconnected", None, TargetFlags::CONNECTED), Err(TargetError::NoMatch));
    for pattern in ["@all", "@spec", "@bots", "@t", "@ct", "@dead", "@!me"] {
        assert_eq!(slots(pattern, None, TargetFlags::NO_MULTI), Err(TargetError::NoMatch));
    }
    assert_eq!(slots("#57", None, TargetFlags::NO_MULTI), Ok(vec![1]));
    PLAYERS.with_borrow_mut(|players| players[6].controller = -1);
    assert_eq!(slots("Loading", None, TargetFlags::CONNECTED), Err(TargetError::NoMatch));
}

#[test]
fn self_and_aim_use_handles_and_do_not_scan_all_players() {
    let _fixture = Fixture::new();
    let admin = CCSPlayerController::from_slot(0).unwrap();
    assert_eq!(slots("@me", Some(&admin), TargetFlags::NO_MULTI), Ok(vec![0]));
    assert_eq!(slots("@me", None, TargetFlags::empty()), Err(TargetError::NoMatch));
    assert_eq!(slots("@aim", None, TargetFlags::empty()), Err(TargetError::NoMatch));
    for handle in [1002, 102] {
        AIM.replace(handle);
        assert_eq!(slots("@aim", Some(&admin), TargetFlags::NO_MULTI), Ok(vec![1]));
    }
    assert_eq!(READS.with_borrow(|reads| reads.aim), 2);
    assert_eq!(READS.with_borrow(|reads| reads.max_players), 0);
    AIM.replace(1004);
    assert_eq!(slots("@aim", Some(&admin), TargetFlags::empty()), Err(TargetError::Immune));
    AIM.replace(-1);
    assert_eq!(slots("@aim", Some(&admin), TargetFlags::empty()), Err(TargetError::NoMatch));
    AIM.replace(109);
    assert_eq!(slots("@aim", Some(&admin), TargetFlags::CONNECTED), Err(TargetError::NoMatch));
    let bot = CCSPlayerController::from_slot(4).unwrap();
    assert_eq!(slots("@!me", Some(&bot), TargetFlags::NO_IMMUNITY), Ok(vec![0, 1, 2, 3, 5]));
    PLAYERS.with_borrow_mut(|players| players[0].controller = 999);
    assert_eq!(slots("@all", Some(&admin), TargetFlags::empty()), Err(TargetError::NotInGame));
}

#[test]
fn broad_selectors_do_not_read_unneeded_fields_or_check_immunity_twice() {
    let _fixture = Fixture::new();
    let admin = CCSPlayerController::from_slot(0).unwrap();
    assert_eq!(slots("@all", Some(&admin), TargetFlags::empty()).unwrap().len(), 5);
    let reads = READS.with_borrow(|reads| *reads);
    assert_eq!((reads.max_players, reads.immunity), (1, 6));
    assert_eq!(
        (reads.name, reads.userid, reads.steam, reads.team, reads.life, reads.aim),
        (0, 0, 0, 0, 0, 0)
    );
    READS.replace(Reads::default());
    slots("@all", Some(&admin), TargetFlags::NO_IMMUNITY).unwrap();
    assert_eq!(READS.with_borrow(|reads| reads.immunity), 0);
}

fn with_command(slot: i32, context: i32, target: Option<&CStr>, call: impl FnOnce(&CommandInfo<'_>)) {
    let values = [c"rs_target".as_ptr(), target.unwrap_or(c"").as_ptr()];
    let raw = RSCommandArgs {
        count: if target.is_some() { 2 } else { 1 },
        values: values.as_ptr(),
        command_line: c"rs_target".as_ptr(),
        args_string: target.unwrap_or(c"").as_ptr(),
    };
    unsafe { source2rust_host::events::commands::with_arguments(&raw, |args| call(&CommandInfo::new(slot, context, args))) };
}

#[test]
fn activity_confirms_once_and_localizes_for_visible_recipients() {
    let _fixture = Fixture::new();
    console::__set_chat_prefix("{green}[Ops]");
    PLAYERS.with_borrow_mut(|players| players[0].name = "{red}Ada\n");

    let announce = |slot| {
        with_command(slot, COMMAND_CONTEXT_CONSOLE, None, |command| {
            command.show_activity(translations::CORE.message("activity", &[]));
        });
        OUTPUT.take()
    };

    let prefix = " \x04[Ops]\x01 ";
    assert_eq!(
        announce(0),
        [
            (0, 3, format!("{prefix}Done.")),
            (1, 3, format!("{prefix}ADMIN: Fertig.")),
            (2, 3, format!("{prefix}ADMIN: Done.")),
            (3, 3, format!("{prefix}{{red}}Ada: Done.")),
            (5, 3, format!("{prefix}ADMIN: Done.")),
        ]
    );

    ACTIVITY.set(16);
    assert_eq!(
        announce(-1),
        [(-1, 0, "[Ops] Done.\n".into()), (3, 3, format!("{prefix}Console: Done."))]
    );

    ACTIVITY.set(4);
    assert_eq!(
        announce(1),
        [
            (1, 3, format!("{prefix}Fertig.")),
            (0, 3, format!("{prefix}PLAYER: Done.")),
            (3, 3, format!("{prefix}PLAYER: Done.")),
        ]
    );

    ACTIVITY.set(0);
    READS.replace(Reads::default());
    assert_eq!(announce(0), [(0, 3, format!("{prefix}Done."))]);
    assert_eq!(READS.with_borrow(|reads| reads.max_players), 0);
    assert!(announce(8).is_empty());
}

#[test]
fn activity_preserves_the_actor_if_a_message_hook_disconnects_them() {
    let _fixture = Fixture::new();
    DISCONNECT_ON_CONFIRMATION.set(true);

    with_command(0, COMMAND_CONTEXT_CHAT, None, |command| command.show_activity("Ready."));

    let output = OUTPUT.take();
    assert_eq!(output.len(), 5);
    assert_eq!(output[0], (0, 3, "Ready.".into()));
    assert_eq!(output[1], (1, 3, "ADMIN: Ready.".into()));
    assert_eq!(output[3], (3, 3, "Admin: Ready.".into()));
}

#[test]
fn command_helpers_reply_to_errors_and_return_targets_on_success() {
    let _fixture = Fixture::new();
    with_command(0, COMMAND_CONTEXT_CHAT, Some(c"#57"), |command| {
        assert_eq!(command.target(0, TargetFlags::empty()).unwrap().slot(), 1)
    });
    assert!(OUTPUT.with_borrow(Vec::is_empty));
    with_command(0, COMMAND_CONTEXT_CHAT, Some(c"Alpha"), |command| {
        assert!(command.targets(0, TargetFlags::empty()).is_none())
    });
    with_command(0, COMMAND_CONTEXT_CONSOLE, Some(c"@spec"), |command| {
        assert!(command.target(0, TargetFlags::empty()).is_none())
    });
    with_command(-1, COMMAND_CONTEXT_CONSOLE, None, |command| {
        assert!(command.targets(0, TargetFlags::empty()).is_none())
    });
    assert_eq!(
        TRANSLATIONS.with_borrow(Clone::clone),
        [
            (0, "target.ambiguous".into()),
            (0, "target.no_match".into()),
            (-1, "command.usage_min_args".into())
        ]
    );
    OUTPUT.with_borrow(|output| {
        assert_eq!(output[0].0, 0);
        assert_eq!(output[0].1, console::HudDestination::Chat as i32);
        assert!(output[0].2.contains("Localized target error"));
        assert_eq!(
            output[1],
            (0, console::HudDestination::Console as i32, "Localized target error\n".into())
        );
        assert_eq!(output[2], (-1, 0, "Usage: rs_target (requires at least 1 arguments)\n".into()));
    });
    PLAYERS.with_borrow_mut(|players| players[0].controller = -1);
    with_command(0, COMMAND_CONTEXT_CHAT, Some(c"Protected"), |command| {
        assert!(command.target(0, TargetFlags::empty()).is_none())
    });
    TRANSLATIONS.with_borrow(|calls| assert_eq!(calls.last().unwrap().1, "target.not_in_game"));
}
