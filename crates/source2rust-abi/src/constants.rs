/// Current revision of the native plugin API. Increment when the ABI changes.
pub const API_VERSION: u32 = 1;
/// Oldest plugin revision the host can serve. Set to the new revision on a breaking change.
pub const MIN_PLUGIN_API_VERSION: u32 = 1;
const _: () = assert!(0 < MIN_PLUGIN_API_VERSION && MIN_PLUGIN_API_VERSION <= API_VERSION && API_VERSION <= i32::MAX as u32);

pub const ABI_MAGIC: u32 = 0x5332_5255;
pub const EXTENSION_ABI_VERSION: u32 = 1;
pub const INVALID_ENTITY_HANDLE: i32 = -1;

pub const VOICE_NORMAL: u8 = 0;
pub const VOICE_MUTED: u8 = 1 << 0;
pub const VOICE_ALL: u8 = 1 << 1;
pub const VOICE_LISTEN_ALL: u8 = 1 << 2;
pub const VOICE_TEAM: u8 = 1 << 3;
pub const VOICE_LISTEN_TEAM: u8 = 1 << 4;

pub const LISTEN_DEFAULT: u8 = 0;
pub const LISTEN_MUTE: u8 = 1;
pub const LISTEN_HEAR: u8 = 2;

pub const LOG_INFO: u32 = 1;
pub const LOG_WARN: u32 = 2;
pub const LOG_ERROR: u32 = 3;

pub const HOOK_CONTINUE: i32 = 0;
pub const HOOK_CHANGED: i32 = 1;
pub const HOOK_HANDLED: i32 = 3;
pub const HOOK_STOP: i32 = 4;

pub const TYPED_HOOK_ACCEPT_INPUT: u32 = 0;
pub const TYPED_HOOK_WEAPON_CAN_USE: u32 = 1;
pub const TYPED_HOOK_WEAPON_EQUIP: u32 = 2;
pub const HOOK_TARGET_ALL: u32 = 0;
pub const HOOK_TARGET_ENTITY: u32 = 1;
pub const HOOK_TARGET_CLASS: u32 = 2;
pub const HOOK_TARGET_CLASSNAME: u32 = 3;

pub const LISTENER_ON_GAME_FRAME: i32 = 0;
pub const LISTENER_ON_MAP_START: i32 = 1;
pub const LISTENER_ON_MAP_END: i32 = 2;
pub const LISTENER_ON_CLIENT_ACTIVE: i32 = 3;
pub const LISTENER_ON_CLIENT_DISCONNECT: i32 = 4;
pub const LISTENER_ON_CLIENT_PUT_IN_SERVER: i32 = 5;
pub const LISTENER_ON_CLIENT_SETTINGS_CHANGED: i32 = 6;
pub const LISTENER_ON_CLIENT_CONNECT: i32 = 7;
pub const LISTENER_ON_CLIENT_FULLY_CONNECT: i32 = 8;
pub const LISTENER_ON_CLIENT_CONNECTED: i32 = 9;
pub const LISTENER_ON_CLIENT_CONNECT_POST: i32 = 10;
pub const LISTENER_ON_CLIENT_DISCONNECT_POST: i32 = 11;
pub const LISTENER_ON_CLIENT_AUTHENTICATED: i32 = 12;
pub const LISTENER_ON_SERVER_STARTUP: i32 = 13;
pub const LISTENER_ON_SERVER_ACTIVATE: i32 = 14;
pub const LISTENER_ON_PRE_WORLD_UPDATE: i32 = 15;
pub const LISTENER_ON_UPDATE_WHEN_NOT_IN_GAME: i32 = 16;
pub const LISTENER_ON_ROUND_TERMINATED: i32 = 17;
pub const LISTENER_ON_SERVER_SPAWN: i32 = 18;
pub const LISTENER_ON_BUILD_GAME_SESSION_MANIFEST: i32 = 19;
pub const LISTENER_ON_ENTITY_CREATED: i32 = 20;
pub const LISTENER_ON_ENTITY_DELETED: i32 = 21;
pub const LISTENER_ON_ENTITY_PARENT_CHANGED: i32 = 22;
pub const LISTENER_ON_CHECK_TRANSMIT: i32 = 23;
pub const LISTENER_ON_ENTITY_START_TOUCH: i32 = 24;
pub const LISTENER_ON_ENTITY_END_TOUCH: i32 = 25;
pub const LISTENER_ON_CAN_ACQUIRE: i32 = 26;
pub const LISTENER_ON_POST_THINK: i32 = 27;
pub const LISTENER_ON_ENTITY_TAKE_DAMAGE_PRE: i32 = 28;
pub const LISTENER_ON_ENTITY_TAKE_DAMAGE_POST: i32 = 29;
pub const LISTENER_ON_PLAYER_TAKE_DAMAGE_PRE: i32 = 30;
pub const LISTENER_ON_PLAYER_TAKE_DAMAGE_POST: i32 = 31;
pub const LISTENER_ON_ENTITY_OUTPUT_PRE: i32 = 32;
pub const LISTENER_ON_ENTITY_OUTPUT_POST: i32 = 33;
pub const LISTENER_ON_ENTITY_SPAWNED: i32 = 34;
pub const LISTENER_ON_CLIENT_VOICE: i32 = 35;
pub const LISTENER_ON_HOST_NAME_CHANGED: i32 = 36;
pub const LISTENER_ON_STEAM_API_ACTIVATED: i32 = 37;
pub const LISTENER_ON_STEAM_API_DEACTIVATED: i32 = 38;
pub const LISTENER_ON_PRE_FATAL_SHUTDOWN: i32 = 39;
pub const LISTENER_ON_SERVER_HIBERNATION_UPDATE: i32 = 40;
pub const LISTENER_ON_ALL_PLUGINS_LOADED: i32 = 41;
pub const LISTENER_ON_PLAYER_BUTTONS_CHANGED: i32 = 42;
pub const LISTENER_ON_PROCESS_USERCMDS: i32 = 43;
pub const LISTENER_ON_CUSTOM_HUD_CLICKED: i32 = 44;
pub const LISTENER_ON_REBUILD_ADMIN_CACHE: i32 = 45;
pub const LISTENER_ON_LEVEL_INIT: i32 = 46;
pub const LISTENER_ON_LOAD_EVENTS_FROM_FILE: i32 = 47;
pub const LISTENER_ON_ENTITY_TOUCH: i32 = 48;
pub const LISTENER_ON_CLIENT_SVC_USER_MESSAGE: i32 = 49;
pub const LISTENER_ON_LOG_ACTION: i32 = 50;
pub const LISTENER_ON_GAME_LOG: i32 = 51;

pub const LISTENER_COUNT: usize = 52;

pub const SCHEMA_PATH_SKELETON_INSTANCE: i32 = -2;
pub const SCHEMA_PATH_VDATA: i32 = -3;

pub const EVENT_HOOK_PRE: i32 = 0;
pub const EVENT_HOOK_POST: i32 = 1;
/// Pre-send hook on a single engine client, separate from game event dispatch.
pub const USER_MESSAGE_HOOK_DIRECT: i32 = 2;

pub const COMMAND_CONTEXT_CONSOLE: i32 = 0;
pub const COMMAND_CONTEXT_CHAT: i32 = 1;

pub const TIMER_FLAG_REPEAT: u32 = 1 << 0;
pub const TIMER_FLAG_STOP_ON_MAP_CHANGE: u32 = 1 << 1;

pub const ADMIN_FLAG_BAN: u32 = 1 << 3;
pub const ADMIN_FLAG_ROOT: u32 = 1 << 14;
pub const ADMIN_FLAGS_ALL: u32 = (1 << 21) - 1;
