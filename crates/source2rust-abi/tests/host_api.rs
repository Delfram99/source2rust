use core::mem::{align_of, offset_of, size_of};
use source2rust_abi::{
    API_VERSION, S2RCommandApi, S2RCommandArgs, S2RConVarApi, S2RConsoleApi, S2RDamageParams, S2REntityApi, S2REventApi, S2REventContext,
    S2RHostApi, S2RListenerApi, S2RPlayerApi, S2RPluginApi, S2RPluginInfo, S2RSchemaApi, S2RSchemaField, S2RSchemaObject, S2RTimerApi,
    S2RTransmitApi, S2RTransmitInfo, S2RUserMessageApi,
};

#[test]
#[cfg(target_pointer_width = "64")]
fn version_one_layouts_match_native_tables() {
    assert_eq!(API_VERSION, 1);
    assert_eq!(size_of::<source2rust_abi::S2RAdminApi>(), 384);
    assert_eq!(size_of::<source2rust_abi::S2RMenuApi>(), 16);
    assert_eq!(size_of::<source2rust_abi::S2RGameDataApi>(), 64);
    assert_eq!(size_of::<source2rust_abi::S2RTranslationApi>(), 16);
    assert_eq!(size_of::<source2rust_abi::S2RNavMeshApi>(), 24);
    assert_eq!(size_of::<source2rust_abi::S2RNavArea>(), 16);
    assert_eq!(size_of::<source2rust_abi::S2RNavAreaData>(), 52);
    assert_eq!(size_of::<source2rust_abi::S2RTraceApi>(), 48);
    assert_eq!(size_of::<source2rust_abi::S2RTraceOptions>(), 32);
    assert_eq!(size_of::<source2rust_abi::S2RTraceResult>(), 136);
    assert_eq!(offset_of!(source2rust_abi::S2RTraceResult, contents), 56);
    assert_eq!(offset_of!(source2rust_abi::S2RTraceResult, entity_handle), 64);
    assert_eq!(size_of::<source2rust_abi::S2RCustomHudApi>(), 40);
    assert_eq!(offset_of!(source2rust_abi::S2RCustomHudApi, is_input_capture_enabled), 32);
    assert_eq!(size_of::<source2rust_abi::S2RKeyValuesApi>(), 264);
    assert_eq!(offset_of!(source2rust_abi::S2RKeyValuesApi, kv_set_ptr), 200);
    assert_eq!(offset_of!(source2rust_abi::S2RKeyValuesApi, entity_kv_set_string), 256);
    assert_eq!(size_of::<source2rust_abi::S2RColor>(), 4);
    assert_eq!(align_of::<source2rust_abi::S2RColor>(), 1);
    assert_eq!(size_of::<source2rust_abi::S2REngineApi>(), 280);
    assert_eq!(offset_of!(source2rust_abi::S2REngineApi, clear_plugin_resources), 264);
    assert_eq!(offset_of!(source2rust_abi::S2REngineApi, run_on_tick), 272);

    assert_eq!(size_of::<S2RUserMessageApi>(), 200);
    assert_eq!(align_of::<S2RUserMessageApi>(), 8);
    assert_eq!(offset_of!(S2RUserMessageApi, umsg_read), 80);
    assert_eq!(offset_of!(S2RUserMessageApi, umsg_hook), 152);
    assert_eq!(offset_of!(S2RUserMessageApi, clear_plugin), 168);
    assert_eq!(offset_of!(S2RUserMessageApi, umsg_create_by_id), 176);
    assert_eq!(offset_of!(S2RUserMessageApi, umsg_get_type_name), 184);
    assert_eq!(offset_of!(S2RUserMessageApi, umsg_get_sender), 192);

    assert_eq!(size_of::<S2RHostApi>(), 24);
    assert_eq!(align_of::<S2RHostApi>(), 8);
    assert_eq!(offset_of!(S2RHostApi, version), 0);
    assert_eq!(offset_of!(S2RHostApi, get_interface), 8);
    assert_eq!(offset_of!(S2RHostApi, log), 16);

    assert_eq!(size_of::<S2RPluginInfo>(), 32);

    assert_eq!(size_of::<S2RPluginApi>(), 56);
    assert_eq!(offset_of!(S2RPluginApi, struct_size), 4);
    assert_eq!(offset_of!(S2RPluginApi, info), 8);
    assert_eq!(offset_of!(S2RPluginApi, on_load), 40);
    assert_eq!(offset_of!(S2RPluginApi, on_unload), 48);
    assert_eq!(size_of::<source2rust_abi::S2RPluginLifecycleApi>(), 24);
    assert_eq!(offset_of!(source2rust_abi::S2RPluginLifecycleApi, on_load), 8);
    assert_eq!(offset_of!(source2rust_abi::S2RPluginLifecycleApi, on_unload), 16);

    assert_eq!(size_of::<S2RPlayerApi>(), 456);
    assert_eq!(align_of::<S2RPlayerApi>(), 8);
    assert_eq!(offset_of!(S2RPlayerApi, get_controller_handle), 0);
    assert_eq!(offset_of!(S2RPlayerApi, change_team), 88);
    assert_eq!(offset_of!(S2RPlayerApi, get_voice_flags), 424);
    assert_eq!(offset_of!(S2RPlayerApi, set_listen_override), 448);

    assert_eq!(size_of::<S2RListenerApi>(), 24);
    assert_eq!(align_of::<S2RListenerApi>(), 8);
    assert_eq!(offset_of!(S2RListenerApi, register_listener), 0);
    assert_eq!(offset_of!(S2RListenerApi, unregister_listener), 8);
    assert_eq!(offset_of!(S2RListenerApi, register_listener_with_priority), 16);

    assert_eq!(size_of::<S2RSchemaApi>(), 176);
    assert_eq!(align_of::<S2RSchemaApi>(), 8);
    assert_eq!(offset_of!(S2RSchemaApi, schema_get_int), 0);
    assert_eq!(offset_of!(S2RSchemaApi, schema_get_float), 8);
    assert_eq!(offset_of!(S2RSchemaApi, schema_get_bool), 16);
    assert_eq!(offset_of!(S2RSchemaApi, schema_set_int), 24);
    assert_eq!(offset_of!(S2RSchemaApi, schema_set_float), 32);
    assert_eq!(offset_of!(S2RSchemaApi, schema_set_bool), 40);
    assert_eq!(offset_of!(S2RSchemaApi, schema_get_handle), 48);
    assert_eq!(offset_of!(S2RSchemaApi, schema_set_handle), 56);
    assert_eq!(offset_of!(S2RSchemaApi, schema_is_valid), 64);
    assert_eq!(offset_of!(S2RSchemaApi, schema_state_changed), 120);
    assert_eq!(offset_of!(S2RSchemaApi, schema_get_offset), 128);
    assert_eq!(offset_of!(S2RSchemaApi, schema_get_class_size), 136);
    assert_eq!(offset_of!(S2RSchemaApi, schema_get_field_size), 144);
    assert_eq!(offset_of!(S2RSchemaApi, schema_class_exists), 152);
    assert_eq!(offset_of!(S2RSchemaApi, schema_has_field), 160);
    assert_eq!(offset_of!(S2RSchemaApi, schema_is_networked), 168);

    assert_eq!(offset_of!(S2RSchemaField, index), 16);
    assert_eq!(size_of::<S2RSchemaField>(), 24);
    assert_eq!(offset_of!(S2RSchemaField, field_name), 8);

    assert_eq!(size_of::<S2RSchemaObject>(), 24);
    assert_eq!(offset_of!(S2RSchemaObject, entity_handle), 0);
    assert_eq!(offset_of!(S2RSchemaObject, path), 8);
    assert_eq!(offset_of!(S2RSchemaObject, path_length), 16);

    assert_eq!(size_of::<S2REventApi>(), 224);
    assert_eq!(offset_of!(S2REventApi, event_get_name), 216);

    assert_eq!(size_of::<S2REventContext>(), 1);

    assert_eq!(size_of::<S2RCommandApi>(), 56);
    assert_eq!(offset_of!(S2RCommandApi, clear_plugin_commands), 40);
    assert_eq!(offset_of!(S2RCommandApi, remove_command), 48);

    assert_eq!(size_of::<S2RCommandArgs>(), 32);
    assert_eq!(offset_of!(S2RCommandArgs, values), 8);

    assert_eq!(size_of::<S2RConsoleApi>(), 48);
    assert_eq!(offset_of!(S2RConsoleApi, print_to_client), 8);
    assert_eq!(offset_of!(S2RConsoleApi, enable_html_hud_fix), 40);

    assert_eq!(size_of::<S2RTimerApi>(), 32);
    assert_eq!(offset_of!(S2RTimerApi, kill_timer), 8);
    assert_eq!(offset_of!(S2RTimerApi, reschedule_timer), 16);
    assert_eq!(offset_of!(S2RTimerApi, clear_plugin), 24);

    assert_eq!(size_of::<S2RConVarApi>(), 224);
    assert_eq!(offset_of!(S2RConVarApi, query_client_convar_value), 128);
    assert_eq!(offset_of!(S2RConVarApi, clear_plugin), 176);
    assert_eq!(offset_of!(S2RConVarApi, get_convar_name), 184);
    assert_eq!(offset_of!(S2RConVarApi, get_convar_type), 192);
    assert_eq!(offset_of!(S2RConVarApi, create_convar_vector), 200);
    assert_eq!(offset_of!(S2RConVarApi, get_convar_vector), 208);
    assert_eq!(offset_of!(S2RConVarApi, set_convar_vector), 216);

    assert_eq!(size_of::<S2REntityApi>(), 384);
    assert_eq!(offset_of!(S2REntityApi, set_model), 0);
    assert_eq!(offset_of!(S2REntityApi, is_entity_player_controller), 32);
    assert_eq!(offset_of!(S2REntityApi, set_collision_group), 40);
    assert_eq!(offset_of!(S2REntityApi, collision_rules_changed), 48);
    assert_eq!(offset_of!(S2REntityApi, take_damage), 160);
    assert_eq!(size_of::<S2RDamageParams>(), 40);
    assert_eq!(offset_of!(S2RDamageParams, damage_flags), 8);
    assert_eq!(offset_of!(S2RDamageParams, force), 16);
    assert_eq!(offset_of!(S2RDamageParams, position), 28);

    assert_eq!(size_of::<S2RTransmitApi>(), 112);
    assert_eq!(offset_of!(S2RTransmitApi, transmit_is_full_update), 104);
    assert_eq!(size_of::<S2RTransmitInfo>(), 8);

    assert_eq!(size_of::<source2rust_abi::S2RNativeFunctionApi>(), 56);
    assert_eq!(size_of::<source2rust_abi::S2RNativeCall>(), 24);
    assert_eq!(offset_of!(source2rust_abi::S2RNativeCall, result), 8);
    assert_eq!(offset_of!(source2rust_abi::S2RNativeCall, post), 16);
    assert_eq!(size_of::<source2rust_abi::S2RNativeValue>(), 8);
}
