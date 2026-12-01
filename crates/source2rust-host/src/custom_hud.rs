use source2rust_abi::{INVALID_ENTITY_HANDLE, RSSchemaObject};

use crate::{ApiError, host, schema::SchemaObject};

pub fn create(layout: &str, target_name: Option<&str>) -> Result<Option<i32>, ApiError> {
    let function = host::custom_hud_api()?.create.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(layout, |layout| {
        host::with_c_str(target_name.unwrap_or(""), |target_name| {
            let handle = unsafe { function(layout.as_ptr(), target_name.as_ptr()) };
            Ok((handle != INVALID_ENTITY_HANDLE).then_some(handle))
        })
    })
}

fn with_target<T>(
    object: &SchemaObject,
    player: Option<&SchemaObject>,
    call: impl FnOnce(*const RSSchemaObject, *const RSSchemaObject) -> Result<T, ApiError>,
) -> Result<T, ApiError> {
    object.with_object(|object| match player {
        Some(player) => player.with_object(|player| call(object, player)),
        None => call(object, std::ptr::null()),
    })
}

pub fn set_has_class(
    object: &SchemaObject,
    player: Option<&SchemaObject>,
    panel: &str,
    class: &str,
    enabled: bool,
) -> Result<(), ApiError> {
    let function = host::custom_hud_api()?.set_has_class.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(panel, |panel| {
        host::with_c_str(class, |class| {
            with_target(object, player, |object, player| {
                if unsafe { function(object, player, panel.as_ptr(), class.as_ptr(), enabled) } {
                    Ok(())
                } else {
                    Err(ApiError::CustomHudOperationFailed)
                }
            })
        })
    })
}

pub fn set_dialog_variable_string(
    object: &SchemaObject,
    player: Option<&SchemaObject>,
    panel: &str,
    variable: &str,
    value: &str,
) -> Result<(), ApiError> {
    let function = host::custom_hud_api()?
        .set_dialog_variable_string
        .ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(panel, |panel| {
        host::with_c_str(variable, |variable| {
            host::with_c_str(value, |value| {
                with_target(object, player, |object, player| {
                    if unsafe { function(object, player, panel.as_ptr(), variable.as_ptr(), value.as_ptr()) } {
                        Ok(())
                    } else {
                        Err(ApiError::CustomHudOperationFailed)
                    }
                })
            })
        })
    })
}

pub fn set_input_capture_enabled(object: &SchemaObject, player: Option<&SchemaObject>, enabled: bool) -> Result<(), ApiError> {
    let function = host::custom_hud_api()?
        .set_input_capture_enabled
        .ok_or(ApiError::FunctionNotAvailable)?;

    with_target(object, player, |object, player| {
        if unsafe { function(object, player, enabled) } {
            Ok(())
        } else {
            Err(ApiError::CustomHudOperationFailed)
        }
    })
}

pub fn is_input_capture_enabled(object: &SchemaObject, player: Option<&SchemaObject>) -> Result<bool, ApiError> {
    let function = host::custom_hud_api()?
        .is_input_capture_enabled
        .ok_or(ApiError::FunctionNotAvailable)?;

    with_target(object, player, |object, player| {
        let mut value = 0;
        if unsafe { function(object, player, &mut value) } {
            Ok(value != 0)
        } else {
            Err(ApiError::CustomHudOperationFailed)
        }
    })
}
