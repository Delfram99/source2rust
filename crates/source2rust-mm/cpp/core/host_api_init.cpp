#include "../plugin.hpp"

#include "listeners.hpp"
#include "logger.hpp"
#include "sdk/navmesh.hpp"
#include "translations.hpp"

#include "../natives/commands.hpp"
#include "../natives/console.hpp"
#include "../natives/convars.hpp"
#include "../natives/custom_hud.hpp"
#include "../natives/engine.hpp"
#include "../natives/entities.hpp"
#include "../natives/entity_keyvalues.hpp"
#include "../natives/entity_outputs.hpp"
#include "../natives/events.hpp"
#include "../natives/gamedata.hpp"
#include "../natives/keyvalues.hpp"
#include "../natives/native_functions.hpp"
#include "../natives/players.hpp"
#include "../natives/schema.hpp"
#include "../natives/trace.hpp"
#include "../natives/transmit.hpp"
#include "../natives/user_messages.hpp"

#include "source2rust_ffi.hpp"

#include <cstring>

namespace source2rust
{

static bool RegisterListener(int32_t listenerId, const void* callback)
{
    const bool registered = s2r_listener_register(listenerId, callback);
    if (registered && (listenerId == LISTENER_ON_ENTITY_START_TOUCH || listenerId == LISTENER_ON_ENTITY_END_TOUCH) &&
        s2r_listener_count(listenerId) == 1)
        g_ListenerHooks.RefreshEntities();
    return registered;
}

static bool UnregisterListener(int32_t listenerId, const void* callback)
{
    return s2r_listener_unregister(listenerId, callback);
}

static bool RegisterListenerWithPriority(int32_t listenerId, const void* callback, int32_t priority)
{
    const bool registered = s2r_listener_register_with_priority(listenerId, callback, priority);
    if (registered && (listenerId == LISTENER_ON_ENTITY_START_TOUCH || listenerId == LISTENER_ON_ENTITY_END_TOUCH) &&
        s2r_listener_count(listenerId) == 1)
        g_ListenerHooks.RefreshEntities();
    return registered;
}

struct InterfaceEntry
{
    const char* name;
    const void* ptr;
};

const void* Source2RustPlugin::GetInterface(const char* name, int version) noexcept
{
    if (!name || version != static_cast<int>(API_VERSION))
        return nullptr;

    static const InterfaceEntry kInterfaces[] = {
        {"S2RNativeEngineApi001", NativeEngineApi()},
        {"S2RNativeConVarApi001", NativeConVarApi()},
        {"S2RPlayerApi",         &gPlugin.m_PlayerApi        },
        {"S2RListenerApi",       &gPlugin.m_ListenerApi      },
        {"S2RSchemaApi",         &gPlugin.m_schemaApi        },
        {"S2REventApi",          &gPlugin.m_EventApi         },
        {"S2RCommandApi",        &gPlugin.m_CommandApi       },
        {"S2RAdminApi",          &gPlugin.m_AdminApi         },
        {"S2RConsoleApi",        &gPlugin.m_ConsoleApi       },
        {"S2RTimerApi",          &gPlugin.m_TimerApi         },
        {"S2RConVarApi",         &gPlugin.m_ConVarApi        },
        {"S2REntityApi",         &gPlugin.m_EntityApi        },
        {"S2RTransmitApi",       &gPlugin.m_TransmitApi      },
        {"S2RUserMessageApi",    &gPlugin.m_UserMessageApi   },
        {"S2REngineApi",         &gPlugin.m_EngineApi        },
        {"S2RKeyValuesApi",      &gPlugin.m_KeyValuesApi     },
        {"S2RCustomHudApi",      &gPlugin.m_CustomHudApi     },
        {"S2RTraceApi",          &gPlugin.m_TraceApi         },
        {"S2RNavMeshApi",        &gPlugin.m_NavMeshApi       },
        {"S2RTranslationApi",    &gPlugin.m_TranslationApi   },
        {"S2RMenuApi",           &gPlugin.m_MenuApi          },
        {"S2RGameDataApi",       &gPlugin.m_GameDataApi      },
        {"S2RInterfaceApi",      &gPlugin.m_InterfaceApi     },
        {"S2RNativeFunctionApi", &gPlugin.m_NativeFunctionApi},
        {"S2RTypedHookApi", &gPlugin.m_TypedHookApi},
    };

    for (const auto& entry : kInterfaces)
        if (std::strcmp(name, entry.name) == 0)
            return entry.ptr;

    return s2r_extension_find(name);
}

void Source2RustPlugin::InitializeHostApi()
{
    m_hostApi.version = static_cast<int>(API_VERSION);
    m_hostApi.get_interface = &GetInterface;
    m_hostApi.log = &logger::Write;

    m_PlayerApi.get_controller_handle = &GetPlayerControllerHandle;
    m_PlayerApi.get_pawn_handle = &GetPlayerPawnHandle;
    m_PlayerApi.get_current_pawn_handle = &GetCurrentPawnHandle;
    m_PlayerApi.is_connected = &IsPlayerConnected;
    m_PlayerApi.is_fake_client = &IsPlayerFakeClient;
    m_PlayerApi.is_authorized = &IsPlayerAuthorized;
    m_PlayerApi.get_steamid = &GetPlayerSteamId;
    m_PlayerApi.get_max_players = &GetMaxClients;
    m_PlayerApi.get_count = &GetPlayerCount;
    m_PlayerApi.kick = &KickPlayer;
    m_PlayerApi.switch_team = &SwitchPlayerTeam;
    m_PlayerApi.change_team = &ChangePlayerTeam;
    m_PlayerApi.respawn = &RespawnPlayer;
    m_PlayerApi.commit_suicide = &CommitPlayerSuicide;
    m_PlayerApi.teleport = &TeleportPlayer;
    m_PlayerApi.set_pawn = &SetPlayerPawn;
    m_PlayerApi.find_picker_entity = &FindPlayerPickerEntity;
    m_PlayerApi.snap_view_angles = &SnapPlayerViewAngles;
    m_PlayerApi.equip_weapon = &EquipPlayerWeapon;
    m_PlayerApi.drop_weapon = &DropPlayerWeapon;
    m_PlayerApi.remove_weapon_item = &RemovePlayerWeaponItem;
    m_PlayerApi.can_use_weapon = &CanPlayerUseWeapon;
    m_PlayerApi.select_weapon = &SelectPlayerWeapon;
    m_PlayerApi.switch_weapon = &SwitchPlayerWeapon;
    m_PlayerApi.give_named_item = &GivePlayerNamedItem;
    m_PlayerApi.remove_all_items = &RemoveAllPlayerItems;
    m_PlayerApi.get_ip = &GetPlayerIp;
    m_PlayerApi.is_in_game = &IsPlayerInGame;
    m_PlayerApi.ban = &BanPlayer;
    m_PlayerApi.ban_identity = &BanIdentity;
    m_PlayerApi.get_userid = &GetPlayerUserId;
    m_PlayerApi.get_client_language = &GetPlayerLanguage;
    m_PlayerApi.get_avg_latency = &GetPlayerAvgLatency;
    m_PlayerApi.get_engine_latency = &GetPlayerEngineLatency;
    m_PlayerApi.get_avg_loss = &GetPlayerAvgLoss;
    m_PlayerApi.get_avg_choke = &GetPlayerAvgChoke;
    m_PlayerApi.get_avg_data = &GetPlayerAvgData;
    m_PlayerApi.get_avg_packets = &GetPlayerAvgPackets;
    m_PlayerApi.get_time_connected = &GetPlayerTimeConnected;
    m_PlayerApi.get_data_rate = &GetPlayerDataRate;
    m_PlayerApi.is_timing_out = &IsPlayerTimingOut;
    m_PlayerApi.get_total_data = &GetPlayerTotalData;
    m_PlayerApi.get_total_packets = &GetPlayerTotalPackets;
    m_PlayerApi.get_sequence_nr = &GetPlayerSequenceNr;
    m_PlayerApi.get_time_since_last_received = &GetPlayerTimeSinceLastReceived;
    m_PlayerApi.get_remote_frametime = &GetPlayerRemoteFrametime;
    m_PlayerApi.get_remote_frametime_stddev = &GetPlayerRemoteFrametimeStddev;
    m_PlayerApi.get_remote_unfiltered_frametime = &GetPlayerRemoteUnfilteredFrametime;
    m_PlayerApi.get_timeout_seconds = &GetPlayerTimeoutSeconds;
    m_PlayerApi.get_time_until_timeout = &GetPlayerTimeUntilTimeout;
    m_PlayerApi.is_loopback = &IsPlayerLoopback;
    m_PlayerApi.is_localhost = &IsPlayerLocalHost;
    m_PlayerApi.is_playback = &IsPlayerPlayback;
    m_PlayerApi.get_voice_flags = &GetPlayerVoiceFlags;
    m_PlayerApi.set_voice_flags = &SetPlayerVoiceFlags;
    m_PlayerApi.get_listen_override = &GetPlayerListenOverride;
    m_PlayerApi.set_listen_override = &SetPlayerListenOverride;

    m_ListenerApi.register_listener = &RegisterListener;
    m_ListenerApi.unregister_listener = &UnregisterListener;
    m_ListenerApi.register_listener_with_priority = &RegisterListenerWithPriority;

    m_schemaApi.schema_get_int = &SchemaGetInt;
    m_schemaApi.schema_get_float = &SchemaGetFloat;
    m_schemaApi.schema_get_bool = &SchemaGetBool;
    m_schemaApi.schema_set_int = &SchemaSetInt;
    m_schemaApi.schema_set_float = &SchemaSetFloat;
    m_schemaApi.schema_set_bool = &SchemaSetBool;
    m_schemaApi.schema_get_handle = &SchemaGetHandle;
    m_schemaApi.schema_set_handle = &SchemaSetHandle;
    m_schemaApi.schema_is_valid = &SchemaIsValid;
    m_schemaApi.schema_read = &SchemaRead;
    m_schemaApi.schema_write = &SchemaWrite;
    m_schemaApi.schema_read_string = &SchemaReadString;
    m_schemaApi.schema_write_string = &SchemaWriteString;
    m_schemaApi.schema_collection_count = &SchemaCollectionCount;
    m_schemaApi.schema_collection_edit = &SchemaCollectionEdit;
    m_schemaApi.schema_state_changed = &SchemaStateChanged;
    m_schemaApi.schema_get_offset = &SchemaGetOffset;
    m_schemaApi.schema_get_class_size = &SchemaGetClassSize;
    m_schemaApi.schema_get_field_size = &SchemaGetFieldSize;
    m_schemaApi.schema_class_exists = &SchemaClassExists;
    m_schemaApi.schema_has_field = &SchemaHasField;
    m_schemaApi.schema_is_networked = &SchemaIsNetworked;

    m_EventApi.hook_event = &HookEvent;
    m_EventApi.unhook_event = &UnhookEvent;
    m_EventApi.create_event = &CreateEvent;
    m_EventApi.fire_event = &FireEvent;
    m_EventApi.cancel_event = &CancelEvent;
    m_EventApi.load_events_from_file = &LoadEventsFromFile;
    m_EventApi.fire_event_to_client = &FireEventToClient;
    m_EventApi.event_intern_key = &EventInternKey;
    m_EventApi.event_get_bool_by_key = &EventGetBoolByKey;
    m_EventApi.event_get_int_by_key = &EventGetIntByKey;
    m_EventApi.event_get_float_by_key = &EventGetFloatByKey;
    m_EventApi.event_get_string_by_key = &EventGetStringByKey;
    m_EventApi.event_get_uint64_by_key = &EventGetUint64ByKey;
    m_EventApi.event_get_ptr_by_key = &EventGetPtrByKey;
    m_EventApi.event_get_player_slot_by_key = &EventGetPlayerSlotByKey;
    m_EventApi.event_get_player_pawn_handle_by_key = &EventGetPlayerPawnHandleByKey;
    m_EventApi.event_get_entity_handle_by_key = &EventGetEntityHandleByKey;
    m_EventApi.event_get_player_controller_handle_by_key = &EventGetPlayerControllerHandleByKey;
    m_EventApi.event_set_bool_by_key = &EventSetBoolByKey;
    m_EventApi.event_set_int_by_key = &EventSetIntByKey;
    m_EventApi.event_set_float_by_key = &EventSetFloatByKey;
    m_EventApi.event_set_string_by_key = &EventSetStringByKey;
    m_EventApi.event_set_uint64_by_key = &EventSetUint64ByKey;
    m_EventApi.event_set_player_slot_by_key = &EventSetPlayerSlotByKey;
    m_EventApi.event_set_entity_handle_by_key = &EventSetEntityHandleByKey;
    m_EventApi.event_set_player_controller_handle_by_key = &EventSetPlayerControllerHandleByKey;
    m_EventApi.clear_plugin_events = &ClearPluginEvents;
    m_EventApi.event_get_name = &EventGetName;

    m_AdminApi.create_admin = &s2r_admin_create_admin;
    m_AdminApi.remove_admin = &s2r_admin_remove_admin;
    m_AdminApi.create_auth_method = &s2r_admin_create_auth_method;
    m_AdminApi.bind_identity = &s2r_admin_bind_identity;
    m_AdminApi.find_admin = &s2r_admin_find_admin;
    m_AdminApi.admin_name = &s2r_admin_admin_name;
    m_AdminApi.admin_password = &s2r_admin_admin_password;
    m_AdminApi.set_admin_password = &s2r_admin_set_admin_password;
    m_AdminApi.admin_flags = &s2r_admin_admin_flags;
    m_AdminApi.set_admin_flags = &s2r_admin_set_admin_flags;
    m_AdminApi.change_admin_flags = &s2r_admin_change_admin_flags;
    m_AdminApi.admin_immunity = &s2r_admin_admin_immunity;
    m_AdminApi.set_admin_immunity = &s2r_admin_set_admin_immunity;
    m_AdminApi.inherit_group = &s2r_admin_inherit_group;
    m_AdminApi.admin_group_count = &s2r_admin_admin_group_count;
    m_AdminApi.admin_group = &s2r_admin_admin_group;
    m_AdminApi.create_group = &s2r_admin_create_group;
    m_AdminApi.find_group = &s2r_admin_find_group;
    m_AdminApi.group_name = &s2r_admin_group_name;
    m_AdminApi.group_flags = &s2r_admin_group_flags;
    m_AdminApi.change_group_flags = &s2r_admin_change_group_flags;
    m_AdminApi.group_immunity = &s2r_admin_group_immunity;
    m_AdminApi.set_group_immunity = &s2r_admin_set_group_immunity;
    m_AdminApi.add_group_immunity = &s2r_admin_add_group_immunity;
    m_AdminApi.group_immunity_count = &s2r_admin_group_immunity_count;
    m_AdminApi.group_immunity_at = &s2r_admin_group_immunity_at;
    m_AdminApi.set_group_override = &s2r_admin_set_group_override;
    m_AdminApi.group_override = &s2r_admin_group_override;
    m_AdminApi.set_override = &s2r_admin_set_override;
    m_AdminApi.get_override = &s2r_admin_get_override;
    m_AdminApi.unset_override = &s2r_admin_unset_override;
    m_AdminApi.get_player_admin = &s2r_admin_get_player_admin;
    m_AdminApi.set_player_admin = &s2r_admin_set_player_admin;
    m_AdminApi.player_flags = &s2r_admin_player_flags;
    m_AdminApi.set_player_flags = &s2r_admin_set_player_flags;
    m_AdminApi.change_player_flags = &s2r_admin_change_player_flags;
    m_AdminApi.recheck_player = &s2r_admin_recheck_player;
    m_AdminApi.recheck_players = &s2r_admin_recheck_players;
    m_AdminApi.dump_cache = &s2r_admin_dump_cache;
    m_AdminApi.immunity_mode = &s2r_admin_immunity_mode;
    m_AdminApi.set_immunity_mode = &s2r_admin_set_immunity_mode;
    m_AdminApi.set_flag_char = &s2r_admin_set_flag_char;
    m_AdminApi.find_flag = &s2r_admin_find_flag;
    m_AdminApi.flag_char = &s2r_admin_flag_char;
    m_AdminApi.read_flags = &s2r_admin_read_flags;
    m_AdminApi.can_admin_target = &s2r_admin_can_admin_target;
    m_AdminApi.can_target = &s2r_admin_can_target;
    m_AdminApi.check_access = &CheckCommandAccess;

    m_CommandApi.register_command = &RegisterCommand;
    m_CommandApi.add_command_listener = &AddCommandListener;
    m_CommandApi.remove_command_listener = &RemoveCommandListener;
    m_CommandApi.client_command = &ClientCommand;
    m_CommandApi.fake_client_command = &FakeClientCommand;
    m_CommandApi.clear_plugin_commands = &ClearPluginCommands;
    m_CommandApi.remove_command = &RemoveCommand;

    m_ConsoleApi.print_to_server = &PrintToServer;
    m_ConsoleApi.print_to_client = &PrintToClient;
    m_ConsoleApi.print_to_all_clients = &PrintToAllClients;
    m_ConsoleApi.print_center_html = &PrintCenterHtml;
    m_ConsoleApi.print_center_html_all = &PrintCenterHtmlAll;
    m_ConsoleApi.enable_html_hud_fix = &EnableHtmlHudFix;

    m_TimerApi.create_timer = &s2r_timer_create;
    m_TimerApi.kill_timer = &s2r_timer_kill;
    m_TimerApi.reschedule_timer = &s2r_timer_reschedule;
    m_TimerApi.clear_plugin = &s2r_timer_clear_plugin;

    m_ConVarApi.create_convar_bool = &CreateConVarBool;
    m_ConVarApi.create_convar_i32 = &CreateConVarI32;
    m_ConVarApi.create_convar_f32 = &CreateConVarF32;
    m_ConVarApi.create_convar_string = &CreateConVarString;
    m_ConVarApi.find_convar = &FindConVar;
    m_ConVarApi.get_convar_bool = &GetConVarBool;
    m_ConVarApi.get_convar_i32 = &GetConVarI32;
    m_ConVarApi.get_convar_f32 = &GetConVarF32;
    m_ConVarApi.get_convar_string = &GetConVarString;
    m_ConVarApi.set_convar_bool = &SetConVarBool;
    m_ConVarApi.set_convar_i32 = &SetConVarI32;
    m_ConVarApi.set_convar_f32 = &SetConVarF32;
    m_ConVarApi.set_convar_string = &SetConVarString;
    m_ConVarApi.get_convar_flags = &GetConVarFlags;
    m_ConVarApi.set_convar_flags = &SetConVarFlags;
    m_ConVarApi.get_client_convar_value = &GetClientConVarValue;
    m_ConVarApi.query_client_convar_value = &QueryClientConVarValue;
    m_ConVarApi.hook_convar_change = &HookConVarChange;
    m_ConVarApi.unhook_convar_change = &UnhookConVarChange;
    m_ConVarApi.replicate_convar_to_client = &ReplicateConVarToClient;
    m_ConVarApi.convar_get_value_ptr = &ConVarGetValuePtr;
    m_ConVarApi.send_multiple_convar_values = &SendMultipleConVarValues;
    m_ConVarApi.clear_plugin = &ClearPluginConVars;
    m_ConVarApi.get_convar_name = &GetConVarName;
    m_ConVarApi.get_convar_type = &GetConVarType;
    m_ConVarApi.create_convar_vector = &CreateConVarVector;
    m_ConVarApi.get_convar_vector = &GetConVarVector;
    m_ConVarApi.set_convar_vector = &SetConVarVector;

    m_EntityApi.set_model = &SetEntityModel;
    m_EntityApi.set_gravity = &SetEntityGravity;
    m_EntityApi.set_entity_name = &SetEntityName;
    m_EntityApi.is_entity_player_pawn = &IsEntityPlayerPawn;
    m_EntityApi.is_entity_player_controller = &IsEntityPlayerController;
    m_EntityApi.set_collision_group = &SetEntityCollisionGroup;
    m_EntityApi.collision_rules_changed = &EntityCollisionRulesChanged;
    m_EntityApi.ent_index_to_handle = &EntityIndexToHandle;
    m_EntityApi.ent_handle_to_index = &EntityHandleToIndex;
    m_EntityApi.is_valid_entity = &IsValidEntity;
    m_EntityApi.get_entity_handle = &GetEntityHandle;
    m_EntityApi.get_entity_classname = &GetEntityClassname;
    m_EntityApi.get_entity_name = &GetEntityName;
    m_EntityApi.find_entity_by_classname = &FindEntityByClassname;
    m_EntityApi.find_entity_by_name = &FindEntityByName;
    m_EntityApi.get_first_active_entity = &GetFirstActiveEntity;
    m_EntityApi.get_next_active_entity = &GetNextActiveEntity;
    m_EntityApi.create_entity_by_name = &CreateEntityByName;
    m_EntityApi.dispatch_spawn = &DispatchEntitySpawn;
    m_EntityApi.remove_entity = &RemoveEntity;
    m_EntityApi.queue_entity_input = &QueueEntityInput;
    m_EntityApi.set_entity_owner = &SetEntityOwner;
    m_EntityApi.take_damage = &TakeEntityDamage;
    m_EntityApi.set_ground_entity = &SetGroundEntity;
    m_EntityApi.passes_trigger_filters = &EntityPassesTriggerFilters;
    m_EntityApi.use_entity = &UseEntity;
    m_EntityApi.start_touch_entity = &StartTouchEntity;
    m_EntityApi.touch_entity = &TouchEntity;
    m_EntityApi.end_touch_entity = &EndTouchEntity;
    m_EntityApi.accept_entity_input = &AcceptEntityInput;
    m_EntityApi.set_entity_move_type = &SetEntityMoveType;
    m_EntityApi.teleport_entity = &TeleportEntity;
    m_EntityApi.is_entity_weapon = &IsEntityWeapon;
    m_EntityApi.entity_classname_matches = &EntityClassnameMatches;
    m_EntityApi.entity_get_raw_ptr = &GetEntityRawPointer;
    m_EntityApi.get_weapon_vdata_from_key = &GetWeaponVDataFromKey;
    m_EntityApi.get_weapon_vdata = &GetWeaponVData;
    m_EntityApi.get_weapon_type = &GetWeaponType;
    m_EntityApi.get_weapon_category = &GetWeaponCategory;
    m_EntityApi.get_weapon_gear_slot = &GetWeaponGearSlot;
    m_EntityApi.hook_entity_output = &HookEntityOutput;
    m_EntityApi.unhook_entity_output = &UnhookEntityOutput;
    m_EntityApi.clear_plugin_entity_outputs = &ClearPluginEntityOutputs;
    m_EntityApi.variant_get_type = &VariantGetType;
    m_EntityApi.variant_read = &VariantRead;
    m_EntityApi.variant_write = &VariantWrite;
    m_EntityApi.variant_get_string = &VariantGetString;
    m_EntityApi.variant_set_string = &VariantSetString;

    m_TransmitApi.transmit_set_entity = &TransmitSetEntity;
    m_TransmitApi.transmit_clear_entity = &TransmitClearEntity;
    m_TransmitApi.transmit_is_entity_set = &TransmitIsEntitySet;
    m_TransmitApi.transmit_set_non_players = &TransmitSetNonPlayers;
    m_TransmitApi.transmit_clear_non_players = &TransmitClearNonPlayers;
    m_TransmitApi.transmit_is_non_players_set = &TransmitIsNonPlayersSet;
    m_TransmitApi.transmit_set_out_of_pvs = &TransmitSetOutOfPVS;
    m_TransmitApi.transmit_clear_out_of_pvs = &TransmitClearOutOfPVS;
    m_TransmitApi.transmit_is_out_of_pvs_set = &TransmitIsOutOfPVSSet;
    m_TransmitApi.transmit_set_hltv = &TransmitSetHLTV;
    m_TransmitApi.transmit_clear_hltv = &TransmitClearHLTV;
    m_TransmitApi.transmit_is_hltv_set = &TransmitIsHLTVSet;
    m_TransmitApi.transmit_get_player_slot = &TransmitGetPlayerSlot;
    m_TransmitApi.transmit_is_full_update = &TransmitIsFullUpdate;

    m_UserMessageApi.umsg_create = &UserMessageCreate;
    m_UserMessageApi.umsg_destroy = &UserMessageDestroy;
    m_UserMessageApi.umsg_send = &UserMessageSend;
    m_UserMessageApi.umsg_get_name = &UserMessageGetName;
    m_UserMessageApi.umsg_get_id = &UserMessageGetId;
    m_UserMessageApi.umsg_get_recipients = &UserMessageGetRecipients;
    m_UserMessageApi.umsg_set_recipients = &UserMessageSetRecipients;
    m_UserMessageApi.umsg_get_reliable = &UserMessageGetReliable;
    m_UserMessageApi.umsg_set_reliable = &UserMessageSetReliable;
    m_UserMessageApi.umsg_has_field = &UserMessageHasField;
    m_UserMessageApi.umsg_read = &UserMessageRead;
    m_UserMessageApi.umsg_write = &UserMessageWrite;
    m_UserMessageApi.umsg_read_string = &UserMessageReadString;
    m_UserMessageApi.umsg_write_string = &UserMessageWriteString;
    m_UserMessageApi.umsg_repeated_count = &UserMessageRepeatedCount;
    m_UserMessageApi.umsg_remove_repeated = &UserMessageRemoveRepeated;
    m_UserMessageApi.umsg_add_message = &UserMessageAddMessage;
    m_UserMessageApi.umsg_clear_field = &UserMessageClearField;
    m_UserMessageApi.umsg_debug_string = &UserMessageDebugString;
    m_UserMessageApi.umsg_hook = &UserMessageHook;
    m_UserMessageApi.umsg_unhook = &UserMessageUnhook;
    m_UserMessageApi.clear_plugin = &ClearPluginUserMessages;
    m_UserMessageApi.umsg_create_by_id = &UserMessageCreateById;
    m_UserMessageApi.umsg_get_type_name = &UserMessageGetTypeName;
    m_UserMessageApi.umsg_get_sender = &UserMessageGetSender;

    m_EngineApi.get_current_map = &GetCurrentMap;
    m_EngineApi.is_map_valid = &IsMapValid;
    m_EngineApi.get_game_time = &GetGameTime;
    m_EngineApi.get_game_tick_count = &GetGameTickCount;
    m_EngineApi.get_game_frame_time = &GetGameFrameTime;
    m_EngineApi.get_max_clients = &GetMaxClients;
    m_EngineApi.get_engine_time = &GetEngineTime;
    m_EngineApi.get_game_directory = &GetGameDirectory;
    m_EngineApi.is_server_paused = &IsServerPaused;
    m_EngineApi.precache_resource = &PrecacheResource;
    m_EngineApi.is_resource_precached = &IsResourcePrecached;
    m_EngineApi.server_command = &ServerCommand;
    m_EngineApi.get_game_rules_proxy = &GetGameRulesProxy;
    m_EngineApi.get_game_rules = &GetGameRules;
    m_EngineApi.get_game_team_manager = &GetGameTeamManager;
    m_EngineApi.get_game_team_score = &GetGameTeamScore;
    m_EngineApi.get_game_player_count = &GetGamePlayerCount;
    m_EngineApi.get_game_total_rounds_played = &GetGameTotalRoundsPlayed;
    m_EngineApi.terminate_round = &TerminateRound;
    m_EngineApi.emit_sound = &EmitSound;
    m_EngineApi.stop_sound = &StopSound;
    m_EngineApi.dispatch_particle = &DispatchParticle;
    m_EngineApi.emit_sound_to_client = &EmitSoundToClient;
    m_EngineApi.get_public_address = &GetPublicAddress;
    m_EngineApi.get_local_address = &GetLocalAddress;
    m_EngineApi.query_interface = &QueryInterface;
    m_EngineApi.get_tick_interval = &GetTickInterval;
    m_EngineApi.get_ticked_time = &s2r_engine_get_ticked_time;
    m_EngineApi.is_dedicated_server = &IsDedicatedServer;
    m_EngineApi.get_server_language = &GetServerLanguage;
    m_EngineApi.get_follow_cs2_guidelines = &GetFollowCS2Guidelines;
    m_EngineApi.next_frame = &s2r_engine_next_frame;
    m_EngineApi.next_world_update = &s2r_engine_next_world_update;
    m_EngineApi.run_on_tick = &s2r_engine_run_on_tick;
    m_EngineApi.clear_plugin_resources = &ClearPluginResources;

    m_KeyValuesApi.kv_create = &KeyValuesCreate;
    m_KeyValuesApi.kv_destroy = &KeyValuesDestroy;
    m_KeyValuesApi.kv_make_copy = &KeyValuesMakeCopy;
    m_KeyValuesApi.kv_clear = &KeyValuesClear;
    m_KeyValuesApi.kv_get_name = &KeyValuesGetName;
    m_KeyValuesApi.kv_set_name = &KeyValuesSetName;
    m_KeyValuesApi.kv_find_key = &KeyValuesFindKey;
    m_KeyValuesApi.kv_find_or_create_key = &KeyValuesFindOrCreateKey;
    m_KeyValuesApi.kv_create_key = &KeyValuesCreateKey;
    m_KeyValuesApi.kv_create_new_key = &KeyValuesCreateNewKey;
    m_KeyValuesApi.kv_add_sub_key = &KeyValuesAddSubKey;
    m_KeyValuesApi.kv_get_first_sub_key = &KeyValuesGetFirstSubKey;
    m_KeyValuesApi.kv_get_next_key = &KeyValuesGetNextKey;
    m_KeyValuesApi.kv_is_empty = &KeyValuesIsEmpty;
    m_KeyValuesApi.kv_get_int = &KeyValuesGetInt;
    m_KeyValuesApi.kv_get_float = &KeyValuesGetFloat;
    m_KeyValuesApi.kv_get_string = &KeyValuesGetString;
    m_KeyValuesApi.kv_get_bool = &KeyValuesGetBool;
    m_KeyValuesApi.kv_get_color = &KeyValuesGetColor;
    m_KeyValuesApi.kv_get_ptr = &KeyValuesGetPtr;
    m_KeyValuesApi.kv_set_int = &KeyValuesSetInt;
    m_KeyValuesApi.kv_set_float = &KeyValuesSetFloat;
    m_KeyValuesApi.kv_set_string = &KeyValuesSetString;
    m_KeyValuesApi.kv_set_bool = &KeyValuesSetBool;
    m_KeyValuesApi.kv_set_color = &KeyValuesSetColor;
    m_KeyValuesApi.kv_set_ptr = &KeyValuesSetPtr;

    m_KeyValuesApi.entity_kv_create = &EntityKeyValuesCreate;
    m_KeyValuesApi.entity_kv_release = &EntityKeyValuesRelease;
    m_KeyValuesApi.entity_kv_has_value = &EntityKeyValuesHasValue;
    m_KeyValuesApi.entity_kv_get_value = &EntityKeyValuesGetValue;
    m_KeyValuesApi.entity_kv_set_value = &EntityKeyValuesSetValue;
    m_KeyValuesApi.entity_kv_get_string = &EntityKeyValuesGetString;
    m_KeyValuesApi.entity_kv_set_string = &EntityKeyValuesSetString;

    m_CustomHudApi.create = &CreateCustomHud;
    m_CustomHudApi.set_has_class = &CustomHudSetHasClass;
    m_CustomHudApi.set_dialog_variable_string = &CustomHudSetDialogVariableString;
    m_CustomHudApi.set_input_capture_enabled = &CustomHudSetInputCaptureEnabled;
    m_CustomHudApi.is_input_capture_enabled = &CustomHudIsInputCaptureEnabled;

    m_TraceApi.trace_shape = &TraceShape;
    m_TraceApi.trace_end_shape = &TraceEndShape;
    m_TraceApi.trace_hull_shape = &TraceHullShape;
    m_TraceApi.point_contents = &TracePointContents;
    m_TraceApi.check_area_overlapping_entity = &TraceCheckAreaOverlappingEntity;
    m_TraceApi.get_entity_world_space_aabb = &TraceGetEntityWorldSpaceAABB;

    m_NavMeshApi.get_all_nav_areas = &navmesh::GetAll;
    m_NavMeshApi.get_closest_nav_area = &navmesh::GetClosest;
    m_NavMeshApi.get_nav_area_data = &navmesh::GetData;

    m_TranslationApi.find = &FindTranslation;
    m_TranslationApi.find_for_player = &FindPlayerTranslation;

    m_MenuApi.acquire = &s2r_menu_acquire;
    m_MenuApi.release = &s2r_menu_release;

    m_GameDataApi.load = &GameDataLoad;
    m_GameDataApi.close = &GameDataClose;
    m_GameDataApi.get_offset = &GameDataGetOffset;
    m_GameDataApi.get_signature = &GameDataGetSignature;
    m_GameDataApi.get_library = &GameDataGetLibrary;
    m_GameDataApi.get_key_value = &GameDataGetKeyValue;
    m_GameDataApi.resolve_signature = &GameDataResolveSignature;
    m_GameDataApi.clear_plugin = &GameDataClearPlugin;

    m_InterfaceApi.register_interface = &s2r_interface_register;
    m_InterfaceApi.find = &s2r_interface_find;
    m_InterfaceApi.invoke = &s2r_interface_invoke;

    InitializeNativeFunctionApi(m_NativeFunctionApi);
}

}  // namespace source2rust
