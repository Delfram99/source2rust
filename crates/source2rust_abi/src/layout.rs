//! ABI layout registry for matching C++ declarations.

use crate::{S2RHostApi, S2RPluginApi, S2RPluginInfo};

use crate::S2RPlayerApi;

use crate::S2RListenerApi;

use crate::{S2RSchemaApi, S2RSchemaField, S2RSchemaObject};

use crate::{S2REventApi, S2REventContext};

use crate::{S2RCommandApi, S2RCommandArgs};

use crate::S2RConsoleApi;

use crate::S2RTimerApi;

use crate::S2RConVarApi;

use crate::S2REntityApi;

pub struct AbiField {
    pub name: &'static str,
    pub offset: usize,
}

pub struct AbiStruct {
    pub name: &'static str,
    pub size: usize,
    pub align: usize,
    pub fields: &'static [AbiField],
}

macro_rules! abi_struct {
    ($ty:ident { $($field:ident),* $(,)? }) => {
        AbiStruct {
            name: stringify!($ty),
            size: core::mem::size_of::<$ty>(),
            align: core::mem::align_of::<$ty>(),
            fields: &[
                $(
                    AbiField {
                        name: stringify!($field),
                        offset: core::mem::offset_of!($ty, $field),
                    },
                )*
            ],
        }
    };
}

pub const ABI_LAYOUT_REGISTRY: &[AbiStruct] = &[
    abi_struct!(S2RHostApi {
        version,
        get_interface,
        log,
    }),
    abi_struct!(S2RPluginInfo {
        name,
        version,
        author,
        description,
    }),
    abi_struct!(S2RPluginApi {
        version,
        struct_size,
        info,
        on_load,
        on_unload,
    }),
    abi_struct!(S2RPlayerApi {
        get_player_controller_handle,
        change_team,
    }),
    abi_struct!(S2RListenerApi {
        register_listener,
        unregister_listener,
        register_listener_with_priority,
    }),
    abi_struct!(S2RSchemaApi {
        schema_get_int,
        schema_get_float,
        schema_get_bool,
        schema_set_int,
        schema_set_float,
        schema_set_bool,
        schema_get_handle,
        schema_set_handle,
        schema_is_valid,
        schema_read,
        schema_write,
        schema_read_string,
        schema_write_string,
        schema_collection_count,
        schema_collection_edit,
        schema_state_changed,
        schema_get_offset,
        schema_get_class_size,
        schema_get_field_size,
        schema_class_exists,
        schema_has_field,
        schema_is_networked,
    }),
    abi_struct!(S2REventApi {
        hook_event,
        unhook_event,
        create_event,
        fire_event,
        cancel_event,
        load_events_from_file,
        fire_event_to_client,
        event_intern_key,
        event_get_bool_by_key,
        event_get_int_by_key,
        event_get_float_by_key,
        event_get_string_by_key,
        event_get_uint64_by_key,
        event_get_ptr_by_key,
        event_get_player_slot_by_key,
        event_get_player_pawn_handle_by_key,
        event_get_entity_handle_by_key,
        event_get_player_controller_handle_by_key,
        event_set_bool_by_key,
        event_set_int_by_key,
        event_set_float_by_key,
        event_set_string_by_key,
        event_set_uint64_by_key,
        event_set_player_slot_by_key,
        event_set_entity_handle_by_key,
        event_set_player_controller_handle_by_key,
        clear_plugin_events,
        event_get_name,
    }),
    abi_struct!(S2RCommandArgs {
        count,
        values,
        command_line,
        args_string
    }),
    abi_struct!(S2RCommandApi {
        register_command,
        add_command_listener,
        remove_command_listener,
        client_command,
        fake_client_command,
        clear_plugin_commands,
    }),
    abi_struct!(S2RConsoleApi {
        print_to_server,
        print_to_client,
        print_to_all_clients,
        print_center_html,
        print_center_html_all,
        enable_html_hud_fix,
    }),
    abi_struct!(S2RTimerApi {
        create_timer,
        kill_timer,
        reschedule_timer,
        clear_plugin,
    }),
    abi_struct!(S2RConVarApi {
        create_convar_bool,
        create_convar_i32,
        create_convar_f32,
        create_convar_string,
        find_convar,
        get_convar_bool,
        get_convar_i32,
        get_convar_f32,
        get_convar_string,
        set_convar_bool,
        set_convar_i32,
        set_convar_f32,
        set_convar_string,
        get_convar_flags,
        set_convar_flags,
        get_client_convar_value,
        query_client_convar_value,
        hook_convar_change,
        unhook_convar_change,
        replicate_convar_to_client,
        convar_get_value_ptr,
        send_multiple_convar_values,
        clear_plugin,
    }),
    abi_struct!(S2REntityApi {
        set_model,
        set_gravity,
        set_entity_name,
        emit_sound_params,
        is_entity_player_pawn,
        is_entity_player_controller,
        set_collision_group,
        collision_rules_changed,
    }),
    abi_struct!(S2REventContext { dont_broadcast }),
    abi_struct!(S2RSchemaField {
        class_name,
        field_name,
        index
    }),
    abi_struct!(S2RSchemaObject {
        entity_handle,
        path,
        path_length
    }),
];
