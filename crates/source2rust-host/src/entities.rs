use source2rust_abi::{INVALID_ENTITY_HANDLE, RSDamageParams, RSSchemaObject};
use std::{ffi::c_void, ptr::NonNull};

use crate::{ApiError, host, schema::SchemaObject};

pub fn set_model(object: &SchemaObject, model: &str) -> Result<(), ApiError> {
    if model.is_empty() {
        return Err(ApiError::InvalidString);
    }

    let function = host::entity_api()?.set_model.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(model, |model| {
        object.with_object(|object| check_operation(unsafe { function(object, model.as_ptr()) }))
    })
}

pub fn set_gravity(object: &SchemaObject, scale: f32) -> Result<(), ApiError> {
    let function = host::entity_api()?.set_gravity.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| check_operation(unsafe { function(object, scale) }))
}

pub fn set_entity_name(object: &SchemaObject, name: &str) -> Result<(), ApiError> {
    let function = host::entity_api()?.set_entity_name.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(name, |name| {
        object.with_object(|object| check_operation(unsafe { function(object, name.as_ptr()) }))
    })
}

pub fn is_player_pawn(object: &SchemaObject) -> Result<bool, ApiError> {
    let function = host::entity_api()?.is_entity_player_pawn.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        let mut value = 0;
        check_operation(unsafe { function(object, &mut value) })?;
        Ok(value != 0)
    })
}

pub fn is_player_controller(object: &SchemaObject) -> Result<bool, ApiError> {
    let function = host::entity_api()?
        .is_entity_player_controller
        .ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        let mut value = 0;
        check_operation(unsafe { function(object, &mut value) })?;
        Ok(value != 0)
    })
}

pub fn set_collision_group(object: &SchemaObject, group: u8) -> Result<(), ApiError> {
    let function = host::entity_api()?.set_collision_group.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| check_operation(unsafe { function(object, group) }))
}

pub fn collision_rules_changed(object: &SchemaObject) -> Result<(), ApiError> {
    let function = host::entity_api()?.collision_rules_changed.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| check_operation(unsafe { function(object) }))
}

fn check_operation(success: bool) -> Result<(), ApiError> {
    if success { Ok(()) } else { Err(ApiError::EntityOperationFailed) }
}

pub fn ent_index_to_handle(entity_index: i32) -> Result<Option<i32>, ApiError> {
    let function = host::entity_api()?.ent_index_to_handle.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(optional_handle(unsafe { function(entity_index) }))
}

pub fn ent_handle_to_index(entity_handle: i32) -> Result<i32, ApiError> {
    let function = host::entity_api()?.ent_handle_to_index.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(entity_handle) })
}

pub fn is_valid_entity(entity_handle: i32) -> Result<bool, ApiError> {
    let function = host::entity_api()?.is_valid_entity.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(entity_handle) })
}

pub fn get_first_active_entity() -> Result<Option<i32>, ApiError> {
    let function = host::entity_api()?.get_first_active_entity.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(optional_handle(unsafe { function() }))
}

pub fn get_next_active_entity(entity_handle: i32) -> Result<Option<i32>, ApiError> {
    let function = host::entity_api()?.get_next_active_entity.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(optional_handle(unsafe { function(entity_handle) }))
}

pub fn find_entity_by_classname(start_handle: Option<i32>, classname: &str) -> Result<Option<i32>, ApiError> {
    let function = host::entity_api()?.find_entity_by_classname.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(classname, |text| {
        Ok(optional_handle(unsafe {
            function(start_handle.unwrap_or(INVALID_ENTITY_HANDLE), text.as_ptr())
        }))
    })
}

pub fn find_entity_by_name(start_handle: Option<i32>, name: &str) -> Result<Option<i32>, ApiError> {
    let function = host::entity_api()?.find_entity_by_name.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(name, |text| {
        Ok(optional_handle(unsafe {
            function(start_handle.unwrap_or(INVALID_ENTITY_HANDLE), text.as_ptr())
        }))
    })
}

pub fn create_entity_by_name(classname: &str) -> Result<Option<i32>, ApiError> {
    let function = host::entity_api()?.create_entity_by_name.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(classname, |text| Ok(optional_handle(unsafe { function(text.as_ptr()) })))
}

pub fn spawn_entity_by_classname(
    classname: &str,
    key_values: Option<crate::entity_keyvalues::EntityKeyValues>,
) -> Result<Option<i32>, ApiError> {
    let function = host::entity_api()?
        .spawn_entity_by_classname
        .ok_or(ApiError::FunctionNotAvailable)?;
    let keys = key_values.as_ref().map_or(0, crate::entity_keyvalues::EntityKeyValues::handle);
    host::with_c_str(classname, |text| Ok(optional_handle(unsafe { function(text.as_ptr(), keys) })))
}

pub fn get_entity_handle(object: &SchemaObject) -> Result<i32, ApiError> {
    let function = host::entity_api()?.get_entity_handle.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| Ok(unsafe { function(object) }))
}

pub fn get_entity_classname(object: &SchemaObject) -> Result<String, ApiError> {
    let function = host::entity_api()?.get_entity_classname.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        let pointer = unsafe { function(object) };

        if pointer.is_null() {
            return Err(ApiError::EntityOperationFailed);
        }

        Ok(unsafe { host::string_from_c_ptr(pointer) }.into_owned())
    })
}

pub fn get_entity_name(object: &SchemaObject) -> Result<String, ApiError> {
    let function = host::entity_api()?.get_entity_name.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        let pointer = unsafe { function(object) };

        if pointer.is_null() {
            return Err(ApiError::EntityOperationFailed);
        }

        Ok(unsafe { host::string_from_c_ptr(pointer) }.into_owned())
    })
}

pub fn dispatch_spawn(object: &SchemaObject, key_values: Option<&crate::entity_keyvalues::EntityKeyValues>) -> Result<(), ApiError> {
    let function = host::entity_api()?.dispatch_spawn.ok_or(ApiError::FunctionNotAvailable)?;
    let handle = key_values.map_or(0, crate::entity_keyvalues::EntityKeyValues::handle);
    object.with_object(|object| check_operation(unsafe { function(object, handle) }))
}

pub fn remove_entity(object: &SchemaObject) -> Result<(), ApiError> {
    let function = host::entity_api()?.remove_entity.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| check_operation(unsafe { function(object) }))
}

pub fn take_damage(
    object: &SchemaObject,
    inflictor: Option<&SchemaObject>,
    attacker: Option<&SchemaObject>,
    ability: Option<&SchemaObject>,
    params: &RSDamageParams,
) -> Result<(), ApiError> {
    let function = host::entity_api()?.take_damage.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        with_optional_object(inflictor, |inflictor| {
            with_optional_object(attacker, |attacker| {
                with_optional_object(ability, |ability| {
                    check_operation(unsafe { function(object, inflictor, attacker, ability, params) })
                })
            })
        })
    })
}

pub fn accept_entity_input(
    object: &SchemaObject,
    input_name: &str,
    activator: Option<&SchemaObject>,
    caller: Option<&SchemaObject>,
    value: &str,
) -> Result<(), ApiError> {
    let function = host::entity_api()?.accept_entity_input.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(input_name, |input| {
        host::with_c_str(value, |value| {
            object.with_object(|object| {
                with_optional_object(activator, |activator| {
                    with_optional_object(caller, |caller| {
                        check_operation(unsafe { function(object, input.as_ptr(), activator, caller, value.as_ptr()) })
                    })
                })
            })
        })
    })
}

pub fn queue_entity_input(
    object: &SchemaObject,
    input_name: &str,
    activator: Option<&SchemaObject>,
    caller: Option<&SchemaObject>,
    value: &str,
    delay: f32,
) -> Result<(), ApiError> {
    let function = host::entity_api()?.queue_entity_input.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(input_name, |input| {
        host::with_c_str(value, |value| {
            object.with_object(|object| {
                with_optional_object(activator, |activator| {
                    with_optional_object(caller, |caller| {
                        check_operation(unsafe { function(object, input.as_ptr(), activator, caller, value.as_ptr(), delay) })
                    })
                })
            })
        })
    })
}

pub fn use_entity(
    object: &SchemaObject,
    activator: Option<&SchemaObject>,
    caller: Option<&SchemaObject>,
    value: &str,
    output_id: i32,
) -> Result<(), ApiError> {
    let function = host::entity_api()?.use_entity.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(value, |value| {
        object.with_object(|object| {
            with_optional_object(activator, |activator| {
                with_optional_object(caller, |caller| {
                    check_operation(unsafe { function(object, activator, caller, value.as_ptr(), output_id) })
                })
            })
        })
    })
}

pub fn start_touch_entity(object: &SchemaObject, other: &SchemaObject) -> Result<(), ApiError> {
    let function = host::entity_api()?.start_touch_entity.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| other.with_object(|other| check_operation(unsafe { function(object, other) })))
}

pub fn touch_entity(object: &SchemaObject, other: &SchemaObject) -> Result<(), ApiError> {
    let function = host::entity_api()?.touch_entity.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| other.with_object(|other| check_operation(unsafe { function(object, other) })))
}

pub fn end_touch_entity(object: &SchemaObject, other: &SchemaObject) -> Result<(), ApiError> {
    let function = host::entity_api()?.end_touch_entity.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| other.with_object(|other| check_operation(unsafe { function(object, other) })))
}

pub fn passes_trigger_filters(object: &SchemaObject, other: &SchemaObject) -> Result<bool, ApiError> {
    let function = host::entity_api()?.passes_trigger_filters.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        other.with_object(|other| {
            let mut value = 0;
            check_operation(unsafe { function(object, other, &mut value) })?;
            Ok(value != 0)
        })
    })
}

pub fn set_entity_owner(object: &SchemaObject, owner: Option<&SchemaObject>) -> Result<(), ApiError> {
    let function = host::entity_api()?.set_entity_owner.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| with_optional_object(owner, |owner| check_operation(unsafe { function(object, owner) })))
}

pub fn set_ground_entity(object: &SchemaObject, ground: Option<&SchemaObject>) -> Result<(), ApiError> {
    let function = host::entity_api()?.set_ground_entity.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| with_optional_object(ground, |ground| check_operation(unsafe { function(object, ground) })))
}

pub fn set_entity_move_type(object: &SchemaObject, move_type: i32) -> Result<(), ApiError> {
    let function = host::entity_api()?.set_entity_move_type.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| check_operation(unsafe { function(object, move_type) }))
}

pub fn teleport_entity(
    object: &SchemaObject,
    position: Option<&[f32; 3]>,
    angles: Option<&[f32; 3]>,
    velocity: Option<&[f32; 3]>,
) -> Result<(), ApiError> {
    let function = host::entity_api()?.teleport_entity.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        check_operation(unsafe {
            function(
                object,
                position.map_or(std::ptr::null(), |value| value.as_ptr()),
                angles.map_or(std::ptr::null(), |value| value.as_ptr()),
                velocity.map_or(std::ptr::null(), |value| value.as_ptr()),
            )
        })
    })
}

pub fn is_entity_weapon(object: &SchemaObject) -> Result<bool, ApiError> {
    let function = host::entity_api()?.is_entity_weapon.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        let mut value = 0;
        check_operation(unsafe { function(object, &mut value) })?;
        Ok(value != 0)
    })
}

pub fn entity_classname_matches(object: &SchemaObject, name: &str) -> Result<bool, ApiError> {
    let function = host::entity_api()?.entity_classname_matches.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(name, |name| {
        object.with_object(|object| {
            let mut value = 0;
            check_operation(unsafe { function(object, name.as_ptr(), &mut value) })?;
            Ok(value != 0)
        })
    })
}

pub fn get_weapon_vdata_from_key(name: &str) -> Result<Option<NonNull<c_void>>, ApiError> {
    let function = host::entity_api()?
        .get_weapon_vdata_from_key
        .ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(name, |name| Ok(NonNull::new(unsafe { function(name.as_ptr()) })))
}

pub fn entity_get_raw_ptr(object: &SchemaObject) -> Result<Option<NonNull<c_void>>, ApiError> {
    let function = host::entity_api()?.entity_get_raw_ptr.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| Ok(NonNull::new(unsafe { function(object) })))
}

pub fn get_weapon_vdata(object: &SchemaObject) -> Result<Option<NonNull<c_void>>, ApiError> {
    let function = host::entity_api()?.get_weapon_vdata.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| Ok(NonNull::new(unsafe { function(object) })))
}

pub fn get_weapon_type(object: &SchemaObject) -> Result<i32, ApiError> {
    let function = host::entity_api()?.get_weapon_type.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        let mut value = 0;
        check_operation(unsafe { function(object, &mut value) })?;
        Ok(value)
    })
}

pub fn get_weapon_category(object: &SchemaObject) -> Result<i32, ApiError> {
    let function = host::entity_api()?.get_weapon_category.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        let mut value = 0;
        check_operation(unsafe { function(object, &mut value) })?;
        Ok(value)
    })
}

pub fn get_weapon_gear_slot(object: &SchemaObject) -> Result<i32, ApiError> {
    let function = host::entity_api()?.get_weapon_gear_slot.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        let mut value = 0;
        check_operation(unsafe { function(object, &mut value) })?;
        Ok(value)
    })
}

fn optional_handle(handle: i32) -> Option<i32> {
    (handle != INVALID_ENTITY_HANDLE).then_some(handle)
}

fn with_optional_object<T>(
    object: Option<&SchemaObject>,
    callback: impl FnOnce(*const RSSchemaObject) -> Result<T, ApiError>,
) -> Result<T, ApiError> {
    match object {
        Some(object) => object.with_object(|object| callback(object)),
        None => callback(std::ptr::null()),
    }
}
