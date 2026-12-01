use crate::{ApiError, events::listeners, host};

pub fn acquire(slot: i32, controller: i32, close: extern "C" fn(i32, i32)) -> Result<bool, ApiError> {
    let function = host::menu_api()?.acquire.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot, controller, close) })
}

pub fn release(slot: i32, controller: i32) -> Result<(), ApiError> {
    let function = host::menu_api()?.release.ok_or(ApiError::FunctionNotAvailable)?;
    unsafe { function(slot, controller) };
    Ok(())
}

pub fn register_listeners(
    frame: extern "C" fn(bool, bool, bool),
    map_end: extern "C" fn(),
    disconnect: extern "C" fn(i32, i32),
) -> Result<Vec<listeners::ListenerHandle>, ApiError> {
    let mut handles = Vec::with_capacity(3);
    for (id, callback) in [
        (source2rust_abi::LISTENER_ON_GAME_FRAME, frame as *const ()),
        (source2rust_abi::LISTENER_ON_MAP_END, map_end as *const ()),
        (source2rust_abi::LISTENER_ON_CLIENT_DISCONNECT, disconnect as *const ()),
    ] {
        match unsafe { listeners::register(id, callback.cast(), 0) } {
            Ok(handle) => handles.push(handle),
            Err(error) => {
                for handle in handles {
                    handle.unregister();
                }
                return Err(error);
            }
        }
    }

    Ok(handles)
}
