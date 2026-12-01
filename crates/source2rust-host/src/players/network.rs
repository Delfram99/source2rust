use crate::{ApiError, host};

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
