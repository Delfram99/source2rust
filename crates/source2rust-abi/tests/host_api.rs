#![cfg(target_pointer_width = "64")]

use core::mem::{align_of, offset_of, size_of};

use source2rust_abi::{
    EXTENSION_ABI_VERSION, RSAdminApi, RSColor, RSCommandApi, RSCommandArgs, RSConVarApi, RSConsoleApi, RSCustomHudApi, RSDamageParams,
    RSEngineApi, RSEntityApi, RSEventApi, RSEventContext, RSExtensionApi, RSGameDataApi, RSHostApi, RSKeyValuesApi, RSListenerApi,
    RSLogApi, RSMenuApi, RSNativeCall, RSNativeConVarApi, RSNativeEngineApi, RSNativeFunctionApi, RSNativePluginContextApi, RSNativeValue,
    RSNavArea, RSNavAreaData, RSNavMeshApi, RSPlayerApi, RSPluginApi, RSPluginInfo, RSSchemaApi, RSSchemaField, RSSchemaObject, RSTimerApi,
    RSTraceApi, RSTraceOptions, RSTraceResult, RSTranslationApi, RSTransmitApi, RSTransmitInfo, RSUserMessageApi,
};

#[test]
fn plugin_entry_points_layout() {
    assert_eq!(size_of::<RSHostApi>(), 24);
    assert_eq!(align_of::<RSHostApi>(), 8);
    assert_eq!(offset_of!(RSHostApi, version), 0);
    assert_eq!(offset_of!(RSHostApi, get_interface), 8);
    assert_eq!(offset_of!(RSHostApi, log), 16);
    assert_eq!(size_of::<RSLogApi>(), 16);
    assert_eq!(offset_of!(RSLogApi, write_file), 0);
    assert_eq!(offset_of!(RSLogApi, log_action), 8);

    assert_eq!(size_of::<RSPluginInfo>(), 32);

    assert_eq!(size_of::<RSPluginApi>(), 64);
    assert_eq!(offset_of!(RSPluginApi, version), 0);
    assert_eq!(offset_of!(RSPluginApi, struct_size), 4);
    assert_eq!(offset_of!(RSPluginApi, info), 8);
    assert_eq!(offset_of!(RSPluginApi, on_load), 40);
    assert_eq!(offset_of!(RSPluginApi, on_unload), 48);
    assert_eq!(offset_of!(RSPluginApi, on_finalize), 56);
}

#[test]
fn native_extensions_layout() {
    assert_eq!(EXTENSION_ABI_VERSION, 1);

    assert_eq!(size_of::<RSExtensionApi>(), 48);
    assert_eq!(offset_of!(RSExtensionApi, size), 0);
    assert_eq!(offset_of!(RSExtensionApi, version), 4);
    assert_eq!(offset_of!(RSExtensionApi, on_load), 8);
    assert_eq!(offset_of!(RSExtensionApi, on_unload), 16);
    assert_eq!(offset_of!(RSExtensionApi, get_interface), 24);
    assert_eq!(offset_of!(RSExtensionApi, is_busy), 32);
    assert_eq!(offset_of!(RSExtensionApi, clear_plugin), 40);

    assert_eq!(size_of::<RSNativeEngineApi>(), 16);
    assert_eq!(offset_of!(RSNativeEngineApi, sdk_abi), 0);
    assert_eq!(offset_of!(RSNativeEngineApi, get_global), 8);

    assert_eq!(size_of::<RSNativePluginContextApi>(), 24);
    assert_eq!(offset_of!(RSNativePluginContextApi, active), 0);
    assert_eq!(offset_of!(RSNativePluginContextApi, can_register), 8);
    assert_eq!(offset_of!(RSNativePluginContextApi, invoke), 16);

    assert_eq!(size_of::<RSNativeConVarApi>(), 16);
    assert_eq!(offset_of!(RSNativeConVarApi, hook_global), 0);
    assert_eq!(offset_of!(RSNativeConVarApi, unhook), 8);
}

#[test]
fn commands_and_access_control_layout() {
    assert_eq!(size_of::<RSCommandArgs>(), 32);
    assert_eq!(offset_of!(RSCommandArgs, values), 8);

    assert_eq!(size_of::<RSCommandApi>(), 56);
    assert_eq!(offset_of!(RSCommandApi, clear_plugin_commands), 40);
    assert_eq!(offset_of!(RSCommandApi, remove_command), 48);

    assert_eq!(size_of::<RSConsoleApi>(), 40);
    assert_eq!(offset_of!(RSConsoleApi, print_to_client), 8);
    assert_eq!(offset_of!(RSConsoleApi, print_center_html_all), 32);

    assert_eq!(size_of::<RSAdminApi>(), 384);
}

#[test]
fn engine_scheduling_and_convars_layout() {
    assert_eq!(size_of::<RSEngineApi>(), 312);
    assert_eq!(offset_of!(RSEngineApi, clear_plugin_resources), 280);
    assert_eq!(offset_of!(RSEngineApi, run_on_tick), 288);
    assert_eq!(offset_of!(RSEngineApi, current_map_workshop_id), 296);
    assert_eq!(offset_of!(RSEngineApi, reload_current_map), 304);

    assert_eq!(size_of::<RSTimerApi>(), 32);
    assert_eq!(offset_of!(RSTimerApi, kill_timer), 8);
    assert_eq!(offset_of!(RSTimerApi, reschedule_timer), 16);
    assert_eq!(offset_of!(RSTimerApi, clear_plugin), 24);

    assert_eq!(size_of::<RSConVarApi>(), 224);
    assert_eq!(offset_of!(RSConVarApi, query_client_convar_value), 128);
    assert_eq!(offset_of!(RSConVarApi, clear_plugin), 176);
    assert_eq!(offset_of!(RSConVarApi, get_convar_name), 184);
    assert_eq!(offset_of!(RSConVarApi, get_convar_type), 192);
    assert_eq!(offset_of!(RSConVarApi, create_convar_vector), 200);
    assert_eq!(offset_of!(RSConVarApi, get_convar_vector), 208);
    assert_eq!(offset_of!(RSConVarApi, set_convar_vector), 216);

    assert_eq!(size_of::<RSGameDataApi>(), 64);
}

#[test]
fn events_and_listeners_layout() {
    assert_eq!(size_of::<RSEventContext>(), 1);

    assert_eq!(size_of::<RSEventApi>(), 224);
    assert_eq!(offset_of!(RSEventApi, event_get_name), 216);

    assert_eq!(size_of::<RSListenerApi>(), 16);
    assert_eq!(align_of::<RSListenerApi>(), 8);
    assert_eq!(offset_of!(RSListenerApi, register_listener_with_priority), 0);
    assert_eq!(offset_of!(RSListenerApi, unregister_listener), 8);
}

#[test]
fn players_and_entities_layout() {
    assert_eq!(size_of::<RSPlayerApi>(), 464);
    assert_eq!(align_of::<RSPlayerApi>(), 8);
    assert_eq!(offset_of!(RSPlayerApi, get_controller_handle), 0);
    assert_eq!(offset_of!(RSPlayerApi, change_team), 88);
    assert_eq!(offset_of!(RSPlayerApi, get_voice_flags), 424);
    assert_eq!(offset_of!(RSPlayerApi, set_listen_override), 448);
    assert_eq!(offset_of!(RSPlayerApi, disconnect_connection), 456);

    assert_eq!(size_of::<RSEntityApi>(), 392);
    assert_eq!(offset_of!(RSEntityApi, set_model), 0);
    assert_eq!(offset_of!(RSEntityApi, is_entity_player_controller), 32);
    assert_eq!(offset_of!(RSEntityApi, set_collision_group), 40);
    assert_eq!(offset_of!(RSEntityApi, collision_rules_changed), 48);
    assert_eq!(offset_of!(RSEntityApi, take_damage), 160);
    assert_eq!(offset_of!(RSEntityApi, spawn_entity_by_classname), 384);

    assert_eq!(size_of::<RSDamageParams>(), 40);
    assert_eq!(offset_of!(RSDamageParams, damage_flags), 8);
    assert_eq!(offset_of!(RSDamageParams, force), 16);
    assert_eq!(offset_of!(RSDamageParams, position), 28);
}

#[test]
fn schema_paths_and_field_access_layout() {
    assert_eq!(size_of::<RSSchemaObject>(), 24);
    assert_eq!(offset_of!(RSSchemaObject, entity_handle), 0);
    assert_eq!(offset_of!(RSSchemaObject, path), 8);
    assert_eq!(offset_of!(RSSchemaObject, path_length), 16);

    assert_eq!(offset_of!(RSSchemaField, index), 16);
    assert_eq!(size_of::<RSSchemaField>(), 24);
    assert_eq!(offset_of!(RSSchemaField, field_name), 8);

    assert_eq!(size_of::<RSSchemaApi>(), 176);
    assert_eq!(align_of::<RSSchemaApi>(), 8);
    assert_eq!(offset_of!(RSSchemaApi, schema_get_int), 0);
    assert_eq!(offset_of!(RSSchemaApi, schema_get_float), 8);
    assert_eq!(offset_of!(RSSchemaApi, schema_get_bool), 16);
    assert_eq!(offset_of!(RSSchemaApi, schema_set_int), 24);
    assert_eq!(offset_of!(RSSchemaApi, schema_set_float), 32);
    assert_eq!(offset_of!(RSSchemaApi, schema_set_bool), 40);
    assert_eq!(offset_of!(RSSchemaApi, schema_get_handle), 48);
    assert_eq!(offset_of!(RSSchemaApi, schema_set_handle), 56);
    assert_eq!(offset_of!(RSSchemaApi, schema_is_valid), 64);
    assert_eq!(offset_of!(RSSchemaApi, schema_state_changed), 120);
    assert_eq!(offset_of!(RSSchemaApi, schema_get_offset), 128);
    assert_eq!(offset_of!(RSSchemaApi, schema_get_class_size), 136);
    assert_eq!(offset_of!(RSSchemaApi, schema_get_field_size), 144);
    assert_eq!(offset_of!(RSSchemaApi, schema_class_exists), 152);
    assert_eq!(offset_of!(RSSchemaApi, schema_has_field), 160);
    assert_eq!(offset_of!(RSSchemaApi, schema_is_networked), 168);
}

#[test]
fn entity_transmission_and_user_messages_layout() {
    assert_eq!(size_of::<RSTransmitInfo>(), 8);

    assert_eq!(size_of::<RSTransmitApi>(), 112);
    assert_eq!(offset_of!(RSTransmitApi, transmit_is_full_update), 104);

    assert_eq!(size_of::<RSUserMessageApi>(), 208);
    assert_eq!(align_of::<RSUserMessageApi>(), 8);
    assert_eq!(offset_of!(RSUserMessageApi, umsg_read), 80);
    assert_eq!(offset_of!(RSUserMessageApi, umsg_hook), 152);
    assert_eq!(offset_of!(RSUserMessageApi, clear_plugin), 168);
    assert_eq!(offset_of!(RSUserMessageApi, umsg_create_by_id), 176);
    assert_eq!(offset_of!(RSUserMessageApi, umsg_get_type_name), 184);
    assert_eq!(offset_of!(RSUserMessageApi, umsg_get_sender), 192);
    assert_eq!(offset_of!(RSUserMessageApi, umsg_get_direct_recipient), 200);
}

#[test]
fn traces_and_navigation_layout() {
    assert_eq!(size_of::<RSTraceOptions>(), 32);

    assert_eq!(size_of::<RSTraceResult>(), 136);
    assert_eq!(offset_of!(RSTraceResult, contents), 56);
    assert_eq!(offset_of!(RSTraceResult, entity_handle), 64);

    assert_eq!(size_of::<RSTraceApi>(), 48);

    assert_eq!(size_of::<RSNavArea>(), 16);

    assert_eq!(size_of::<RSNavAreaData>(), 52);

    assert_eq!(size_of::<RSNavMeshApi>(), 24);
}

#[test]
fn keyvalues_layout() {
    assert_eq!(size_of::<RSColor>(), 4);
    assert_eq!(align_of::<RSColor>(), 1);

    assert_eq!(size_of::<RSKeyValuesApi>(), 264);
    assert_eq!(offset_of!(RSKeyValuesApi, kv_set_ptr), 200);
    assert_eq!(offset_of!(RSKeyValuesApi, entity_kv_set_string), 256);
}

#[test]
fn hud_menus_and_translations_layout() {
    assert_eq!(size_of::<RSCustomHudApi>(), 40);
    assert_eq!(offset_of!(RSCustomHudApi, is_input_capture_enabled), 32);

    assert_eq!(size_of::<RSMenuApi>(), 16);

    assert_eq!(size_of::<RSTranslationApi>(), 16);
}

#[test]
fn native_functions_layout() {
    assert_eq!(size_of::<RSNativeValue>(), 8);

    assert_eq!(size_of::<RSNativeCall>(), 24);
    assert_eq!(offset_of!(RSNativeCall, result), 8);
    assert_eq!(offset_of!(RSNativeCall, post), 16);

    assert_eq!(size_of::<RSNativeFunctionApi>(), 64);
}
