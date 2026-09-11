use source2rust_abi::INVALID_ENTITY_HANDLE;

use crate::{ApiError, host, schema::SchemaObject};

pub fn get_player_controller_handle(slot: i32) -> Result<Option<i32>, ApiError> {
    let function = host::player_api()?
        .get_player_controller_handle
        .ok_or(ApiError::FunctionNotAvailable)?;
    let handle = unsafe { function(slot) };
    Ok((handle != INVALID_ENTITY_HANDLE).then_some(handle))
}

pub fn change_team(object: &SchemaObject, team: i32) -> Result<(), ApiError> {
    let function = host::player_api()?.change_team.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| {
        if unsafe { function(object, team) } {
            Ok(())
        } else {
            Err(ApiError::EntityOperationFailed)
        }
    })
}
