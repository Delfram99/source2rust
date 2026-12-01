use source2rust_abi::INVALID_ENTITY_HANDLE;

use crate::{ApiError, host, schema::SchemaObject};

pub fn equip_weapon(object: &SchemaObject, weapon: &SchemaObject) -> Result<(), ApiError> {
    let function = host::player_api()?.equip_weapon.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        weapon.with_object(|weapon| {
            if unsafe { function(object, weapon) } {
                Ok(())
            } else {
                Err(ApiError::EntityOperationFailed)
            }
        })
    })
}

pub fn drop_weapon(object: &SchemaObject, weapon: &SchemaObject) -> Result<(), ApiError> {
    let function = host::player_api()?.drop_weapon.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        weapon.with_object(|weapon| {
            if unsafe { function(object, weapon) } {
                Ok(())
            } else {
                Err(ApiError::EntityOperationFailed)
            }
        })
    })
}

pub fn remove_weapon_item(object: &SchemaObject, weapon: &SchemaObject) -> Result<(), ApiError> {
    let function = host::player_api()?.remove_weapon_item.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        weapon.with_object(|weapon| {
            if unsafe { function(object, weapon) } {
                Ok(())
            } else {
                Err(ApiError::EntityOperationFailed)
            }
        })
    })
}

pub fn can_use_weapon(object: &SchemaObject, weapon: &SchemaObject) -> Result<bool, ApiError> {
    let function = host::player_api()?.can_use_weapon.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| weapon.with_object(|weapon| Ok(unsafe { function(object, weapon) })))
}

pub fn select_weapon(object: &SchemaObject, weapon: &SchemaObject) -> Result<(), ApiError> {
    let function = host::player_api()?.select_weapon.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        weapon.with_object(|weapon| {
            if unsafe { function(object, weapon) } {
                Ok(())
            } else {
                Err(ApiError::EntityOperationFailed)
            }
        })
    })
}

pub fn switch_weapon(object: &SchemaObject, weapon: &SchemaObject) -> Result<bool, ApiError> {
    let function = host::player_api()?.switch_weapon.ok_or(ApiError::FunctionNotAvailable)?;
    object.with_object(|object| weapon.with_object(|weapon| Ok(unsafe { function(object, weapon) })))
}

pub fn give_named_item(object: &SchemaObject, name: &str) -> Result<Option<i32>, ApiError> {
    let function = host::player_api()?.give_named_item.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        host::with_c_str(name, |name| {
            let handle = unsafe { function(object, name.as_ptr()) };
            Ok((handle != INVALID_ENTITY_HANDLE).then_some(handle))
        })
    })
}

pub fn remove_all_items(object: &SchemaObject, remove_suit: bool) -> Result<(), ApiError> {
    let function = host::player_api()?.remove_all_items.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        if unsafe { function(object, remove_suit) } {
            Ok(())
        } else {
            Err(ApiError::EntityOperationFailed)
        }
    })
}
