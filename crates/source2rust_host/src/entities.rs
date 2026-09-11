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

pub fn emit_sound_params(object: &SchemaObject, sound: &str, pitch: i32, volume: f32, delay: f32) -> Result<(), ApiError> {
    if sound.is_empty() {
        return Err(ApiError::InvalidString);
    }
    let function = host::entity_api()?.emit_sound_params.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(sound, |sound| {
        object.with_object(|object| check_operation(unsafe { function(object, sound.as_ptr(), pitch, volume, delay) }))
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
