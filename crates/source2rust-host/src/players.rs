use source2rust_abi::INVALID_ENTITY_HANDLE;

use crate::{ApiError, host, schema::SchemaObject};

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

pub fn get_avg_latency(slot: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?.get_avg_latency.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn get_engine_latency(slot: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?.get_engine_latency.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn get_avg_loss(slot: i32, flow: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?.get_avg_loss.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot, flow) })
}

pub fn get_avg_choke(slot: i32, flow: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?.get_avg_choke.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot, flow) })
}

pub fn get_avg_data(slot: i32, flow: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?.get_avg_data.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot, flow) })
}

pub fn get_avg_packets(slot: i32, flow: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?.get_avg_packets.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot, flow) })
}

pub fn get_time_connected(slot: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?.get_time_connected.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn get_data_rate(slot: i32) -> Result<i32, ApiError> {
    let function = host::player_api()?.get_data_rate.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn is_timing_out(slot: i32) -> Result<bool, ApiError> {
    let function = host::player_api()?.is_timing_out.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn get_total_data(slot: i32, flow: i32) -> Result<u64, ApiError> {
    let function = host::player_api()?.get_total_data.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot, flow) })
}

pub fn get_total_packets(slot: i32, flow: i32) -> Result<i32, ApiError> {
    let function = host::player_api()?.get_total_packets.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot, flow) })
}

pub fn get_sequence_nr(slot: i32, flow: i32) -> Result<i32, ApiError> {
    let function = host::player_api()?.get_sequence_nr.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot, flow) })
}

pub fn get_time_since_last_received(slot: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?
        .get_time_since_last_received
        .ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn get_remote_frametime(slot: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?.get_remote_frametime.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn get_remote_frametime_stddev(slot: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?
        .get_remote_frametime_stddev
        .ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn get_remote_unfiltered_frametime(slot: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?
        .get_remote_unfiltered_frametime
        .ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn get_timeout_seconds(slot: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?.get_timeout_seconds.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn get_time_until_timeout(slot: i32) -> Result<f32, ApiError> {
    let function = host::player_api()?.get_time_until_timeout.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn is_loopback(slot: i32) -> Result<bool, ApiError> {
    let function = host::player_api()?.is_loopback.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn is_localhost(slot: i32) -> Result<bool, ApiError> {
    let function = host::player_api()?.is_localhost.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn is_playback(slot: i32) -> Result<bool, ApiError> {
    let function = host::player_api()?.is_playback.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}
