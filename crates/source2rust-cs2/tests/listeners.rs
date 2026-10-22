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
    static CALLBACKS: RefCell<BTreeMap<i32, usize>> = const { RefCell::new(BTreeMap::new()) };
    static RESOURCES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn register(id: i32, callback: *const c_void, _: i32) -> bool {
    CALLBACKS.with_borrow_mut(|callbacks| callbacks.insert(id, callback as usize).is_none())
}
unsafe extern "C" fn player_handle(_: i32) -> i32 {
    -1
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

static TRANSMIT: S2RTransmitApi = S2RTransmitApi {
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
    static PLAYER: LazyLock<S2RPlayerApi> = LazyLock::new(|| S2RPlayerApi {
        get_controller_handle: Some(player_handle),
        change_team: None,
        ..Default::default()
    });
    static LISTENER: LazyLock<S2RListenerApi> = LazyLock::new(|| S2RListenerApi {
        register_listener_with_priority: Some(register),
        register_listener: None,
        unregister_listener: None,
    });
    static SCHEMA: LazyLock<S2RSchemaApi> = LazyLock::new(S2RSchemaApi::default);
    static EVENT: LazyLock<S2REventApi> = LazyLock::new(S2REventApi::default);
    static COMMAND: LazyLock<S2RCommandApi> = LazyLock::new(S2RCommandApi::default);
    static CONSOLE: LazyLock<S2RConsoleApi> = LazyLock::new(S2RConsoleApi::default);
    static TIMER: LazyLock<S2RTimerApi> = LazyLock::new(S2RTimerApi::default);
    static CONVAR: LazyLock<S2RConVarApi> = LazyLock::new(S2RConVarApi::default);
    static ENTITY: LazyLock<S2REntityApi> = LazyLock::new(S2REntityApi::default);
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"S2RPlayerApi" => std::ptr::from_ref(&*PLAYER).cast(),
        b"S2RListenerApi" => std::ptr::from_ref(&*LISTENER).cast(),
        b"S2RSchemaApi" => std::ptr::from_ref(&*SCHEMA).cast(),
        b"S2REventApi" => std::ptr::from_ref(&*EVENT).cast(),
        b"S2RCommandApi" => std::ptr::from_ref(&*COMMAND).cast(),
        b"S2RConsoleApi" => std::ptr::from_ref(&*CONSOLE).cast(),
        b"S2RTimerApi" => std::ptr::from_ref(&*TIMER).cast(),
        b"S2RConVarApi" => std::ptr::from_ref(&*CONVAR).cast(),
        b"S2REntityApi" => std::ptr::from_ref(&*ENTITY).cast(),
        b"S2RTransmitApi" => std::ptr::from_ref(&TRANSMIT).cast(),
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

#[listener(OnGameFrame)]
fn on_game_frame(_: bool, _: bool, _: bool) {}

#[listener(OnMapStart)]
fn on_map_start(_: &str) {}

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

#[listener(OnCustomHudClicked)]
fn on_custom_hud_clicked(player: Option<CCSPlayerController>, layout: Option<CCSCustomHudLayout>, button_id: &str) {
    assert!(player.is_none());
    assert!(layout.is_none());
    assert_eq!(button_id, "Close");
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
    CALLBACKS.with_borrow(|callbacks| callbacks[&id])
}

#[test]
fn listener_contracts_preserve_returns_and_mutable_data() {
    let host = S2RHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&host) });
    source2rust_host::events::listeners::register_all().unwrap();
    CALLBACKS.with_borrow(|callbacks| {
        assert_eq!(
            callbacks.keys().copied().collect::<Vec<_>>(),
            (0..LISTENER_COUNT as i32).collect::<Vec<_>>()
        )
    });

    let connect: unsafe extern "C" fn(i32, *const c_char, u64, *const c_char) -> bool =
        unsafe { std::mem::transmute(callback(LISTENER_ON_CLIENT_CONNECT)) };
    assert!(!unsafe { connect(1, c"client".as_ptr(), 123, c"network".as_ptr()) });
    let damage: unsafe extern "C" fn(i32, *mut S2RDamageInfo) -> i32 =
        unsafe { std::mem::transmute(callback(LISTENER_ON_ENTITY_TAKE_DAMAGE_PRE)) };
    let mut info = S2RDamageInfo {
        damage: 100.0,
        ..Default::default()
    };
    assert_eq!(unsafe { damage(-1, &mut info) }, HOOK_HANDLED);
    assert_eq!(info.damage, 50.0);

    let acquire: unsafe extern "C" fn(i32, u16, i32, *mut i32) -> i32 = unsafe { std::mem::transmute(callback(LISTENER_ON_CAN_ACQUIRE)) };
    let mut result = 0;
    assert_eq!(unsafe { acquire(-1, 7, 0, &mut result) }, HOOK_CHANGED);
    assert_eq!(result, 2);

    let process: unsafe extern "C" fn(i32, *mut S2RUserCmd, bool, f32) =
        unsafe { std::mem::transmute(callback(LISTENER_ON_PROCESS_USERCMDS)) };
    let mut command = S2RUserCmd::default();
    unsafe { process(0, &mut command, false, 0.0) };
    assert_eq!(command.forward_move, 100.0);
    assert_eq!(command.buttons[0], 2);

    let clicked: unsafe extern "C" fn(i32, i32, *const c_char) = unsafe { std::mem::transmute(callback(LISTENER_ON_CUSTOM_HUD_CLICKED)) };
    unsafe { clicked(-1, -1, c"Close".as_ptr()) };

    let transmit: unsafe extern "C" fn(i32, *mut S2RTransmitInfo) = unsafe { std::mem::transmute(callback(LISTENER_ON_CHECK_TRANSMIT)) };
    let mut context = TestTransmit {
        sets: [[0, 2]; 4],
        slot: 5,
        full_update: true,
    };
    let mut info = S2RTransmitInfo {
        info_handle: std::ptr::from_mut(&mut context) as u64,
    };
    unsafe { transmit(0, &mut info) };
    assert_eq!(context.sets, [[0, 0], [0, 2], [0, 2], [0, 2]]);

    let precache: unsafe extern "C" fn(*const S2RResourceManifest) =
        unsafe { std::mem::transmute(callback(LISTENER_ON_BUILD_GAME_SESSION_MANIFEST)) };
    let manifest = S2RResourceManifest {
        context: std::ptr::null_mut(),
        add_resource,
    };
    unsafe { precache(&manifest) };
    RESOURCES.with_borrow(|resources| assert_eq!(&resources[..], &["models/test.vmdl"]));
    source2rust_host::clear_host();
}
