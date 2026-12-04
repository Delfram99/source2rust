mod inventory;
mod network;

use source2rust_abi::INVALID_ENTITY_HANDLE;

use crate::{ApiError, host, schema::SchemaObject};

pub use inventory::{
    can_use_weapon, drop_weapon, equip_weapon, give_named_item, remove_all_items, remove_weapon_item, select_weapon, switch_weapon,
};
pub use network::{
    get_avg_choke, get_avg_data, get_avg_latency, get_avg_loss, get_avg_packets, get_data_rate, get_engine_latency, get_remote_frametime,
    get_remote_frametime_stddev, get_remote_unfiltered_frametime, get_sequence_nr, get_time_connected, get_time_since_last_received,
    get_time_until_timeout, get_timeout_seconds, get_total_data, get_total_packets, is_localhost, is_loopback, is_playback, is_timing_out,
};

pub fn get_voice_flags(object: &SchemaObject) -> Result<u8, ApiError> {
    let function = host::player_api()?.get_voice_flags.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        let mut flags = 0;
        if unsafe { function(object, &mut flags) } {
            Ok(flags)
        } else {
            Err(ApiError::InvalidPlayer)
        }
    })
}

pub fn set_voice_flags(object: &SchemaObject, flags: u8) -> Result<(), ApiError> {
    let function = host::player_api()?.set_voice_flags.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        if unsafe { function(object, flags) } {
            Ok(())
        } else {
            Err(ApiError::EntityOperationFailed)
        }
    })
}

pub fn get_listen_override(receiver: &SchemaObject, sender: &SchemaObject) -> Result<u8, ApiError> {
    let function = host::player_api()?.get_listen_override.ok_or(ApiError::FunctionNotAvailable)?;

    receiver.with_object(|receiver| {
        sender.with_object(|sender| {
            let mut value = 0;
            if unsafe { function(receiver, sender, &mut value) } {
                Ok(value)
            } else {
                Err(ApiError::InvalidPlayer)
            }
        })
    })
}

pub fn set_listen_override(receiver: &SchemaObject, sender: &SchemaObject, value: u8) -> Result<(), ApiError> {
    let function = host::player_api()?.set_listen_override.ok_or(ApiError::FunctionNotAvailable)?;

    receiver.with_object(|receiver| {
        sender.with_object(|sender| {
            if unsafe { function(receiver, sender, value) } {
                Ok(())
            } else {
                Err(ApiError::EntityOperationFailed)
            }
        })
    })
}

pub fn get_controller_handle(slot: i32) -> Result<Option<i32>, ApiError> {
    let function = host::player_api()?.get_controller_handle.ok_or(ApiError::FunctionNotAvailable)?;
    let handle = unsafe { function(slot) };
    Ok((handle != INVALID_ENTITY_HANDLE).then_some(handle))
}

pub fn get_pawn_handle(slot: i32) -> Result<Option<i32>, ApiError> {
    let function = host::player_api()?.get_pawn_handle.ok_or(ApiError::FunctionNotAvailable)?;
    let handle = unsafe { function(slot) };
    Ok((handle != INVALID_ENTITY_HANDLE).then_some(handle))
}

pub fn get_current_pawn_handle(slot: i32) -> Result<Option<i32>, ApiError> {
    let function = host::player_api()?.get_current_pawn_handle.ok_or(ApiError::FunctionNotAvailable)?;
    let handle = unsafe { function(slot) };
    Ok((handle != INVALID_ENTITY_HANDLE).then_some(handle))
}

pub fn is_connected(slot: i32) -> Result<bool, ApiError> {
    let function = host::player_api()?.is_connected.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn is_fake_client(slot: i32) -> Result<bool, ApiError> {
    let function = host::player_api()?.is_fake_client.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn is_authorized(slot: i32) -> Result<bool, ApiError> {
    let function = host::player_api()?.is_authorized.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn get_steamid(slot: i32) -> Result<u64, ApiError> {
    let function = host::player_api()?.get_steamid.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn get_max_players() -> Result<i32, ApiError> {
    let function = host::player_api()?.get_max_players.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

pub fn get_count() -> Result<i32, ApiError> {
    let function = host::player_api()?.get_count.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

pub fn disconnect_connection(connection: std::num::NonZeroU32, reason: u32, detail: &str) -> Result<(), ApiError> {
    let function = host::player_api()?.disconnect_connection.ok_or(ApiError::FunctionNotAvailable)?;
    let detail = std::ffi::CString::new(detail).map_err(|_| ApiError::InvalidString)?;
    crate::engine::next_world_update(move || {
        // Resolve the original channel after the current engine callback has returned.
        unsafe { function(connection.get(), reason, detail.as_ptr()) };
    })
}

pub fn kick(slot: i32, reason: &str) -> Result<(), ApiError> {
    let function = host::player_api()?.kick.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(reason, |reason| {
        if unsafe { function(slot, reason.as_ptr()) } {
            Ok(())
        } else {
            Err(ApiError::EntityOperationFailed)
        }
    })
}

pub fn switch_team(object: &SchemaObject, team: i32) -> Result<(), ApiError> {
    let function = host::player_api()?.switch_team.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        if unsafe { function(object, team) } {
            Ok(())
        } else {
            Err(ApiError::EntityOperationFailed)
        }
    })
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

pub fn respawn(object: &SchemaObject) -> Result<(), ApiError> {
    let function = host::player_api()?.respawn.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        if unsafe { function(object) } {
            Ok(())
        } else {
            Err(ApiError::EntityOperationFailed)
        }
    })
}

pub fn commit_suicide(object: &SchemaObject, explode: bool, force: bool) -> Result<(), ApiError> {
    let function = host::player_api()?.commit_suicide.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        if unsafe { function(object, explode, force) } {
            Ok(())
        } else {
            Err(ApiError::EntityOperationFailed)
        }
    })
}

pub fn teleport(
    object: &SchemaObject,
    position: Option<&[f32; 3]>,
    angles: Option<&[f32; 3]>,
    velocity: Option<&[f32; 3]>,
) -> Result<(), ApiError> {
    let function = host::player_api()?.teleport.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        if unsafe {
            function(
                object,
                position.map_or(std::ptr::null(), |value| value.as_ptr()),
                angles.map_or(std::ptr::null(), |value| value.as_ptr()),
                velocity.map_or(std::ptr::null(), |value| value.as_ptr()),
            )
        } {
            Ok(())
        } else {
            Err(ApiError::EntityOperationFailed)
        }
    })
}

pub fn set_pawn(object: &SchemaObject, pawn: Option<&SchemaObject>) -> Result<(), ApiError> {
    let function = host::player_api()?.set_pawn.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        let invoke = |pawn| {
            if unsafe { function(object, pawn) } {
                Ok(())
            } else {
                Err(ApiError::EntityOperationFailed)
            }
        };

        match pawn {
            Some(pawn) => pawn.with_object(|pawn| invoke(pawn)),
            None => invoke(std::ptr::null()),
        }
    })
}

pub fn find_picker_entity(object: &SchemaObject) -> Result<Option<i32>, ApiError> {
    let function = host::player_api()?.find_picker_entity.ok_or(ApiError::FunctionNotAvailable)?;

    object.with_object(|object| {
        let handle = unsafe { function(object) };
        Ok((handle != INVALID_ENTITY_HANDLE).then_some(handle))
    })
}

pub fn snap_view_angles(pawn: &SchemaObject, angles: &[f32; 3]) -> Result<(), ApiError> {
    let function = host::player_api()?.snap_view_angles.ok_or(ApiError::FunctionNotAvailable)?;

    pawn.with_object(|pawn| {
        if unsafe { function(pawn, angles.as_ptr()) } {
            Ok(())
        } else {
            Err(ApiError::EntityOperationFailed)
        }
    })
}

pub fn get_ip(slot: i32) -> Result<String, ApiError> {
    let function = host::player_api()?.get_ip.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { host::string_from_c_ptr(function(slot)) }.into_owned())
}

pub fn is_in_game(slot: i32) -> Result<bool, ApiError> {
    let function = host::player_api()?.is_in_game.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn ban(slot: i32, duration: f32, kick: bool) -> Result<(), ApiError> {
    let function = host::player_api()?.ban.ok_or(ApiError::FunctionNotAvailable)?;

    if unsafe { function(slot, duration, kick) } {
        Ok(())
    } else {
        Err(ApiError::EntityOperationFailed)
    }
}

pub fn ban_identity(steam_id: u64, duration: f32, kick: bool) -> Result<(), ApiError> {
    let function = host::player_api()?.ban_identity.ok_or(ApiError::FunctionNotAvailable)?;

    if unsafe { function(steam_id, duration, kick) } {
        Ok(())
    } else {
        Err(ApiError::EntityOperationFailed)
    }
}

pub fn get_userid(slot: i32) -> Result<i32, ApiError> {
    let function = host::player_api()?.get_userid.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn get_client_language(slot: i32) -> Result<String, ApiError> {
    with_client_language(slot, str::to_owned)
}

pub fn with_client_language<T>(slot: i32, read: impl FnOnce(&str) -> T) -> Result<T, ApiError> {
    let function = host::player_api()?.get_client_language.ok_or(ApiError::FunctionNotAvailable)?;
    let language = unsafe { host::string_from_c_ptr(function(slot)) };
    Ok(read(&language))
}
