mod common;

use source2rust_abi::*;
use source2rust_cs2::{
    listeners::{DamageInfo, DamageResult, ResourceManifest, TransmitInfo, UserCmd},
    prelude::*,
    schema::wrappers::{CBaseEntity, CCSPlayerPawn},
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    ffi::{CStr, c_char, c_void},
    sync::LazyLock,
};

thread_local! {
    static CALLBACKS: RefCell<BTreeMap<i32, (usize, i32)>> = const { RefCell::new(BTreeMap::new()) };
    static RESOURCES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static OBSERVED: RefCell<Vec<Observation>> = const { RefCell::new(Vec::new()) };
}

#[derive(Debug, PartialEq)]
enum Observation {
    Level([String; 4], bool, bool),
    EventFile(String, bool),
    Touch(bool, bool),
    ClientMessage(i32, i32, Vec<u8>),
    HudClick(String),
}

unsafe extern "C" fn register(id: i32, callback: *const c_void, priority: i32) -> bool {
    CALLBACKS.with_borrow_mut(|callbacks| callbacks.insert(id, (callback as usize, priority)).is_none())
}

unsafe extern "C" fn player_handle(_: i32) -> i32 {
    -1
}

unsafe extern "C" fn valid_entity(object: *const RSSchemaObject, class: *const c_char) -> bool {
    unsafe { (*object).entity_handle == TRANSMIT_ENTITY && CStr::from_ptr(class) == c"CBaseEntity" }
}

unsafe extern "C" fn log(_: u32, _: *const c_char) {}

#[repr(C)]
struct TestTransmit {
    sets: [[u32; 2]; 4],
    slot: i32,
    full_update: bool,
}

const TRANSMIT_ENTITY: i32 = (7 << 15) | 33;

unsafe extern "C" fn set_transmit<const N: usize>(info: u64, entity: i32) {
    assert_eq!(entity, TRANSMIT_ENTITY);
    unsafe { (*(info as *mut TestTransmit)).sets[N][1] |= 2 };
}

unsafe extern "C" fn clear_transmit<const N: usize>(info: u64, entity: i32) {
    assert_eq!(entity, TRANSMIT_ENTITY);
    unsafe { (*(info as *mut TestTransmit)).sets[N][1] &= !2 };
}

unsafe extern "C" fn is_transmit_set<const N: usize>(info: u64, entity: i32) -> bool {
    assert_eq!(entity, TRANSMIT_ENTITY);
    unsafe { (*(info as *const TestTransmit)).sets[N][1] & 2 != 0 }
}

unsafe extern "C" fn transmit_slot(info: u64) -> i32 {
    unsafe { (*(info as *const TestTransmit)).slot }
}

unsafe extern "C" fn transmit_full_update(info: u64) -> bool {
    unsafe { (*(info as *const TestTransmit)).full_update }
}

static TRANSMIT: RSTransmitApi = RSTransmitApi {
    transmit_set_entity: Some(set_transmit::<0>),
    transmit_clear_entity: Some(clear_transmit::<0>),
    transmit_is_entity_set: Some(is_transmit_set::<0>),
    transmit_set_non_players: Some(set_transmit::<1>),
    transmit_clear_non_players: Some(clear_transmit::<1>),
    transmit_is_non_players_set: Some(is_transmit_set::<1>),
    transmit_set_out_of_pvs: Some(set_transmit::<2>),
    transmit_clear_out_of_pvs: Some(clear_transmit::<2>),
    transmit_is_out_of_pvs_set: Some(is_transmit_set::<2>),
    transmit_set_hltv: Some(set_transmit::<3>),
    transmit_clear_hltv: Some(clear_transmit::<3>),
    transmit_is_hltv_set: Some(is_transmit_set::<3>),
    transmit_get_player_slot: Some(transmit_slot),
    transmit_is_full_update: Some(transmit_full_update),
};

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    static PLAYER: LazyLock<RSPlayerApi> = LazyLock::new(|| RSPlayerApi {
        get_controller_handle: Some(player_handle),
        change_team: None,
        ..Default::default()
    });
    static LISTENER: LazyLock<RSListenerApi> = LazyLock::new(|| RSListenerApi {
        register_listener_with_priority: Some(register),
        unregister_listener: None,
    });
    static SCHEMA: LazyLock<RSSchemaApi> = LazyLock::new(|| RSSchemaApi {
        schema_is_valid: Some(valid_entity),
        ..Default::default()
    });
    static EVENT: LazyLock<RSEventApi> = LazyLock::new(RSEventApi::default);
    static COMMAND: LazyLock<RSCommandApi> = LazyLock::new(RSCommandApi::default);
    static CONSOLE: LazyLock<RSConsoleApi> = LazyLock::new(RSConsoleApi::default);
    static TIMER: LazyLock<RSTimerApi> = LazyLock::new(RSTimerApi::default);
    static CONVAR: LazyLock<RSConVarApi> = LazyLock::new(RSConVarApi::default);
    static ENTITY: LazyLock<RSEntityApi> = LazyLock::new(RSEntityApi::default);
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"RSPlayerApi" => std::ptr::from_ref(&*PLAYER).cast(),
        b"RSListenerApi" => std::ptr::from_ref(&*LISTENER).cast(),
        b"RSSchemaApi" => std::ptr::from_ref(&*SCHEMA).cast(),
        b"RSEventApi" => std::ptr::from_ref(&*EVENT).cast(),
        b"RSCommandApi" => std::ptr::from_ref(&*COMMAND).cast(),
        b"RSConsoleApi" => std::ptr::from_ref(&*CONSOLE).cast(),
        b"RSTimerApi" => std::ptr::from_ref(&*TIMER).cast(),
        b"RSConVarApi" => std::ptr::from_ref(&*CONVAR).cast(),
        b"RSEntityApi" => std::ptr::from_ref(&*ENTITY).cast(),
        b"RSTransmitApi" => std::ptr::from_ref(&TRANSMIT).cast(),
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

#[listener(OnGameFrame)]
fn on_game_frame(_: bool, _: bool, _: bool) {}

const MAP_PRIORITY: i32 = -10;

#[listener(OnMapStart, MAP_PRIORITY)]
fn on_map_start(_: &str) {}

#[listener(OnLevelInit)]
fn on_level_init(map: &str, entities: &str, previous: &str, landmark: &str, load_game: bool, background: bool) {
    let names = [map, entities, previous, landmark].map(str::to_owned);
    OBSERVED.with_borrow_mut(|events| events.push(Observation::Level(names, load_game, background)));
}

#[listener(OnLoadEventsFromFile)]
fn on_load_events_from_file(filename: &str, search_all: bool) {
    OBSERVED.with_borrow_mut(|events| events.push(Observation::EventFile(filename.into(), search_all)));
}

#[listener(OnMapEnd)]
fn on_map_end() {}

#[listener(OnClientActive)]
fn on_client_active(_: Option<CCSPlayerController>, _: bool) {}

#[listener(OnClientDisconnect)]
fn on_client_disconnect(_: Option<CCSPlayerController>, _: i32) {}

#[listener(OnClientPutInServer)]
fn on_client_put_in_server(_: Option<CCSPlayerController>) {}

#[listener(OnClientSettingsChanged)]
fn on_client_settings_changed(_: Option<CCSPlayerController>) {}

#[listener(OnClientConnect)]
fn on_client_connect(_: i32, _: &str, _: u64, _: &str) -> bool {
    false
}

#[listener(OnClientFullyConnect)]
fn on_client_fully_connect(_: Option<CCSPlayerController>) {}

#[listener(OnClientConnected)]
fn on_client_connected(_: Option<CCSPlayerController>) {}

#[listener(OnClientConnectPost)]
fn on_client_connect_post(_: i32, _: bool) {}

#[listener(OnClientDisconnectPost)]
fn on_client_disconnect_post(_: i32, _: i32) {}

#[listener(OnClientAuthenticated)]
fn on_client_authenticated(_: Option<CCSPlayerController>, _: u64) {}

#[listener(OnServerStartup)]
fn on_server_startup(_: &str) {}

#[listener(OnServerActivate)]
fn on_server_activate() {}

#[listener(OnPreWorldUpdate)]
fn on_pre_world_update(_: bool) {}

#[listener(OnUpdateWhenNotInGame)]
fn on_update_when_not_in_game(_: f32) {}

#[listener(OnRoundTerminated)]
fn on_round_terminated(_: f32, _: i32) {}

#[listener(OnServerSpawn)]
fn on_server_spawn(_: &str) {}

#[listener(OnBuildGameSessionManifest)]
fn on_build_game_session_manifest(manifest: ResourceManifest<'_>) {
    manifest.add_resource("models/test.vmdl");
}

#[listener(OnEntityCreated)]
fn on_entity_created(_: i32, _: &str) {}

#[listener(OnEntityDeleted)]
fn on_entity_deleted(_: i32, _: &str) {}

#[listener(OnEntityParentChanged)]
fn on_entity_parent_changed(_: Option<CBaseEntity>, _: Option<CBaseEntity>) {}

#[listener(OnCheckTransmit)]
fn on_check_transmit(_: Option<CCSPlayerController>, mut info: TransmitInfo<'_>) {
    assert_eq!(info.player_slot(), 5);
    assert!(info.is_full_update());
    assert!(info.is_entity_set(TRANSMIT_ENTITY));
    info.clear_entity(TRANSMIT_ENTITY);
    assert!(!info.is_entity_set(TRANSMIT_ENTITY));
    assert!(info.is_hltv_set(TRANSMIT_ENTITY));
    info.set_entity(TRANSMIT_ENTITY);
    assert!(info.is_entity_set(TRANSMIT_ENTITY));
    info.clear_entity(TRANSMIT_ENTITY);

    assert!(info.is_non_players_set(TRANSMIT_ENTITY));
    info.clear_non_players(TRANSMIT_ENTITY);
    assert!(!info.is_non_players_set(TRANSMIT_ENTITY));
    info.set_non_players(TRANSMIT_ENTITY);
    assert!(info.is_non_players_set(TRANSMIT_ENTITY));

    assert!(info.is_out_of_pvs_set(TRANSMIT_ENTITY));
    info.clear_out_of_pvs(TRANSMIT_ENTITY);
    assert!(!info.is_out_of_pvs_set(TRANSMIT_ENTITY));
    info.set_out_of_pvs(TRANSMIT_ENTITY);
    assert!(info.is_out_of_pvs_set(TRANSMIT_ENTITY));

    info.clear_hltv(TRANSMIT_ENTITY);
    assert!(!info.is_hltv_set(TRANSMIT_ENTITY));
    info.set_hltv(TRANSMIT_ENTITY);
    assert!(info.is_hltv_set(TRANSMIT_ENTITY));
}

#[listener(OnEntityStartTouch)]
fn on_entity_start_touch(_: Option<CBaseEntity>, _: Option<CBaseEntity>) {}

#[listener(OnEntityTouch)]
fn on_entity_touch(entity: Option<CBaseEntity>, other: Option<CBaseEntity>) {
    OBSERVED.with_borrow_mut(|events| events.push(Observation::Touch(entity.is_some(), other.is_some())));
}

#[listener(OnEntityEndTouch)]
fn on_entity_end_touch(_: Option<CBaseEntity>, _: Option<CBaseEntity>) {}

#[listener(OnCanAcquire)]
fn on_can_acquire(_: Option<CCSPlayerPawn>, _: u16, _: i32, result: &mut i32) -> Action {
    *result = 2;
    Action::Changed
}

#[listener(OnPostThink)]
fn on_post_think(_: Option<CCSPlayerPawn>) {}

#[listener(OnEntityTakeDamagePre)]
fn on_entity_take_damage_pre(_: Option<CBaseEntity>, info: &mut DamageInfo) -> Action {
    info.damage *= 0.5;
    Action::Handled
}

#[listener(OnEntityTakeDamagePost)]
fn on_entity_take_damage_post(_: Option<CBaseEntity>, _: &DamageInfo, _: &DamageResult) {}

#[listener(OnPlayerTakeDamagePre)]
fn on_player_take_damage_pre(_: Option<CCSPlayerPawn>, _: &mut DamageInfo) -> Action {
    Action::Continue
}

#[listener(OnPlayerTakeDamagePost)]
fn on_player_take_damage_post(_: Option<CCSPlayerPawn>, _: &DamageInfo, _: &DamageResult) {}

#[listener(OnEntityOutputPre)]
fn on_entity_output_pre(_: Option<CBaseEntity>, _: Option<CBaseEntity>, _: &str, _: &str, _: f32) -> Action {
    Action::Continue
}

#[listener(OnEntityOutputPost)]
fn on_entity_output_post(_: Option<CBaseEntity>, _: Option<CBaseEntity>, _: &str, _: &str, _: f32) {}

#[listener(OnEntitySpawned)]
fn on_entity_spawned(_: i32, _: &str) {}

#[listener(OnClientVoice)]
fn on_client_voice(_: Option<CCSPlayerController>) {}

#[listener(OnClientSvcUserMessage)]
fn on_client_message(slot: i32, message_type: i32, payload: &[u8]) {
    OBSERVED.with_borrow_mut(|events| events.push(Observation::ClientMessage(slot, message_type, payload.to_vec())));
}

#[listener(OnCustomHudClicked)]
fn on_custom_hud_clicked(player: Option<CCSPlayerController>, layout: Option<CCSCustomHudLayout>, button_id: &str) {
    assert!(player.is_none());
    assert!(layout.is_none());
    assert_eq!(button_id, "Close");
    OBSERVED.with_borrow_mut(|events| events.push(Observation::HudClick(button_id.into())));
}

#[listener(OnHostNameChanged)]
fn on_host_name_changed(_: &str) {}

#[listener(OnSteamAPIActivated)]
fn on_steamapi_activated() {}

#[listener(OnSteamAPIDeactivated)]
fn on_steamapi_deactivated() {}

#[listener(OnPreFatalShutdown)]
fn on_pre_fatal_shutdown() {}

#[listener(OnServerHibernationUpdate)]
fn on_server_hibernation_update(_: bool) {}

#[listener(OnAllPluginsLoaded)]
fn on_all_plugins_loaded() {}

#[listener(OnRebuildAdminCache)]
fn on_rebuild_admin_cache(_: source2rust_cs2::admin::AdminCachePart) {}

#[listener(OnPlayerButtonsChanged)]
fn on_player_buttons_changed(_: Option<CCSPlayerController>, _: u64, _: u64) {}

#[listener(OnProcessUsercmds)]
fn on_process_usercmds(_: Option<CCSPlayerController>, command: &mut UserCmd, _: bool, _: f32) {
    command.forward_move = 100.0;
    command.buttons[0] |= 2;
}

unsafe extern "C" fn add_resource(_: *mut c_void, name: *const c_char) {
    RESOURCES.with_borrow_mut(|resources| resources.push(unsafe { CStr::from_ptr(name) }.to_str().unwrap().to_owned()));
}

fn callback(id: i32) -> usize {
    CALLBACKS.with_borrow(|callbacks| callbacks[&id].0)
}

#[listener(OnLogAction)]
fn observe_action(owner: usize, plugin: &str, client: i32, target: i32, message: &str) -> Action {
    if (owner, plugin, client, target, message) == (7, "admin.so", 0, 1, "kick") {
        Action::Handled
    } else {
        Action::Continue
    }
}

#[listener(OnGameLog)]
fn observe_game_log(message: &str) -> Action {
    if message == "game line\n" { Action::Stop } else { Action::Continue }
}

fn check_log_hooks() {
    let action: unsafe extern "C" fn(usize, *const c_char, i32, i32, *const c_char) -> i32 =
        unsafe { std::mem::transmute(callback(LISTENER_ON_LOG_ACTION)) };
    let game_log: unsafe extern "C" fn(*const c_char) -> i32 = unsafe { std::mem::transmute(callback(LISTENER_ON_GAME_LOG)) };

    // SAFETY: The registered hooks have the signatures above. String literals live throughout each call.
    unsafe {
        assert_eq!(action(7, c"admin.so".as_ptr(), 0, 1, c"kick".as_ptr()), HOOK_HANDLED);
        assert_eq!(action(0, c"".as_ptr(), -1, -1, c"notice".as_ptr()), HOOK_CONTINUE);
        assert_eq!(game_log(c"game line\n".as_ptr()), HOOK_STOP);
        assert_eq!(game_log(c"unfiltered".as_ptr()), HOOK_CONTINUE);
    }
}

fn check_notifications() {
    type LevelInit = unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, *const c_char, bool, bool);
    let level: LevelInit = unsafe { std::mem::transmute(callback(LISTENER_ON_LEVEL_INIT)) };
    let file: unsafe extern "C" fn(*const c_char, bool) = unsafe { std::mem::transmute(callback(LISTENER_ON_LOAD_EVENTS_FROM_FILE)) };
    let touch: unsafe extern "C" fn(i32, i32) = unsafe { std::mem::transmute(callback(LISTENER_ON_ENTITY_TOUCH)) };
    let message: unsafe extern "C" fn(i32, i32, RSInterfaceBytes) =
        unsafe { std::mem::transmute(callback(LISTENER_ON_CLIENT_SVC_USER_MESSAGE)) };
    let clicked: unsafe extern "C" fn(i32, i32, *const c_char) = unsafe { std::mem::transmute(callback(LISTENER_ON_CUSTOM_HUD_CLICKED)) };

    let bytes = [0, 0xff, 2];
    unsafe {
        level(
            c"de_nuke".as_ptr(),
            std::ptr::null(),
            c"de_train".as_ptr(),
            c"entry".as_ptr(),
            true,
            false,
        );
        file(c"resource/gameevents.res".as_ptr(), false);
        touch(TRANSMIT_ENTITY, -1);
        message(
            3,
            42,
            RSInterfaceBytes {
                data: bytes.as_ptr(),
                length: bytes.len(),
            },
        );
        message(
            4,
            17,
            RSInterfaceBytes {
                data: std::ptr::null(),
                length: 0,
            },
        );
        clicked(-1, -1, c"Close".as_ptr());
    }

    OBSERVED.with_borrow(|events| {
        assert_eq!(
            events.as_slice(),
            [
                Observation::Level(["de_nuke", "", "de_train", "entry"].map(str::to_owned), true, false),
                Observation::EventFile("resource/gameevents.res".into(), false),
                Observation::Touch(true, false),
                Observation::ClientMessage(3, 42, bytes.to_vec()),
                Observation::ClientMessage(4, 17, vec![]),
                Observation::HudClick("Close".into()),
            ]
        );
    });
}

#[test]
fn listener_contracts_preserve_returns_and_mutable_data() {
    let host = RSHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&host) });
    source2rust_host::events::listeners::register_all().unwrap();
    CALLBACKS.with_borrow_mut(|callbacks| {
        assert_eq!(
            callbacks.keys().copied().collect::<Vec<_>>(),
            (0..LISTENER_COUNT as i32).collect::<Vec<_>>()
        );
        assert_eq!(callbacks[&LISTENER_ON_GAME_FRAME].1, 0);
        assert_eq!(callbacks.remove(&LISTENER_ON_MAP_START).unwrap().1, MAP_PRIORITY);
    });
    register_listener!(OnMapStart, on_map_start, MAP_PRIORITY);
    CALLBACKS.with_borrow(|callbacks| assert_eq!(callbacks[&LISTENER_ON_MAP_START].1, MAP_PRIORITY));

    let connect: unsafe extern "C" fn(i32, *const c_char, u64, *const c_char) -> bool =
        unsafe { std::mem::transmute(callback(LISTENER_ON_CLIENT_CONNECT)) };
    assert!(!unsafe { connect(1, c"client".as_ptr(), 123, c"network".as_ptr()) });
    let damage: unsafe extern "C" fn(i32, *mut RSDamageInfo) -> i32 =
        unsafe { std::mem::transmute(callback(LISTENER_ON_ENTITY_TAKE_DAMAGE_PRE)) };
    let mut info = RSDamageInfo {
        damage: 100.0,
        ..Default::default()
    };
    assert_eq!(unsafe { damage(-1, &mut info) }, HOOK_HANDLED);
    assert_eq!(info.damage, 50.0);

    let acquire: unsafe extern "C" fn(i32, u16, i32, *mut i32) -> i32 = unsafe { std::mem::transmute(callback(LISTENER_ON_CAN_ACQUIRE)) };
    let mut result = 0;
    assert_eq!(unsafe { acquire(-1, 7, 0, &mut result) }, HOOK_CHANGED);
    assert_eq!(result, 2);

    let process: unsafe extern "C" fn(i32, *mut RSUserCmd, bool, f32) =
        unsafe { std::mem::transmute(callback(LISTENER_ON_PROCESS_USERCMDS)) };
    let mut command = RSUserCmd::default();
    unsafe { process(0, &mut command, false, 0.0) };
    assert_eq!(command.forward_move, 100.0);
    assert_eq!(command.buttons[0], 2);

    check_log_hooks();
    check_notifications();

    let transmit: unsafe extern "C" fn(i32, *mut RSTransmitInfo) = unsafe { std::mem::transmute(callback(LISTENER_ON_CHECK_TRANSMIT)) };
    let mut context = TestTransmit {
        sets: [[0, 2]; 4],
        slot: 5,
        full_update: true,
    };
    let mut info = RSTransmitInfo {
        info_handle: std::ptr::from_mut(&mut context) as u64,
    };
    unsafe { transmit(0, &mut info) };
    assert_eq!(context.sets, [[0, 0], [0, 2], [0, 2], [0, 2]]);

    let precache: unsafe extern "C" fn(*const RSResourceManifest) =
        unsafe { std::mem::transmute(callback(LISTENER_ON_BUILD_GAME_SESSION_MANIFEST)) };
    let manifest = RSResourceManifest {
        context: std::ptr::null_mut(),
        add_resource,
    };
    unsafe { precache(&manifest) };
    RESOURCES.with_borrow(|resources| assert_eq!(&resources[..], &["models/test.vmdl"]));
    source2rust_host::clear_host();
}
