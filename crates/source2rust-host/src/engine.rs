use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::NonNull;

use crate::{ApiError, host, schema::SchemaObject};
use source2rust_abi::{INVALID_ENTITY_HANDLE, LOG_ERROR};

/// Version selection follows Metamod's `VInterfaceMatch`, not a highest-version search.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InterfaceMatch {
    Exact,
    /// `GET_V_IFACE_CURRENT`: start at the version in the supplied name.
    Current,
    /// `GET_V_IFACE_ANY`: search from version 001, including older versions.
    Any,
    AtLeast(u16),
}

/// Borrowed `CreateInterface` function. Neither its module nor its results are owned.
pub struct Factory {
    function: source2rust_abi::S2RCreateInterfaceFn,
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl Factory {
    /// Looks up a loaded module's factory. Engine/server support Metamod synthetic factories.
    pub fn get(module: &str, synthetic: bool) -> Result<Option<Self>, ApiError> {
        let factory = host::engine_api()?.get_factory.ok_or(ApiError::FunctionNotAvailable)?;
        host::with_c_str(module, |module| {
            Ok(unsafe { factory(module.as_ptr(), synthetic) }.map(|function| Self {
                function,
                _thread: std::marker::PhantomData,
            }))
        })
    }

    /// Metamod `GetEngineFactory()` with synthetic interfaces enabled.
    pub fn engine() -> Result<Self, ApiError> {
        Self::get("engine", true)?.ok_or(ApiError::FunctionNotAvailable)
    }

    /// Metamod `GetServerFactory()` with synthetic interfaces enabled.
    pub fn server() -> Result<Self, ApiError> {
        Self::get("server", true)?.ok_or(ApiError::FunctionNotAvailable)
    }

    /// # Safety
    /// The function must implement Valve's `CreateInterface` C ABI and remain loaded when used.
    pub unsafe fn from_raw(function: source2rust_abi::S2RCreateInterfaceFn) -> Self {
        Self {
            function,
            _thread: std::marker::PhantomData,
        }
    }

    pub fn as_raw(&self) -> source2rust_abi::S2RCreateInterfaceFn {
        self.function
    }

    /// Returns a borrowed interface or `None`. A matched version does not prove Rust/C++ ABI compatibility.
    ///
    /// # Safety
    /// Call on the game thread while this factory's module and the host remain loaded.
    /// Verify the selected interface's actual layout before invoking its methods.
    pub unsafe fn query(&self, name: &std::ffi::CStr, selection: InterfaceMatch) -> Result<Option<NonNull<c_void>>, ApiError> {
        let api = host::engine_api()?;
        if name.is_empty() {
            return Err(ApiError::InvalidString);
        }
        let minimum = match selection {
            InterfaceMatch::Exact => {
                let mut status = 0;
                return Ok(NonNull::new(unsafe { (self.function)(name.as_ptr(), &mut status) }));
            }
            InterfaceMatch::Current => -1,
            InterfaceMatch::Any => 0,
            InterfaceMatch::AtLeast(version) if version <= 999 => i32::from(version),
            InterfaceMatch::AtLeast(_) => return Err(ApiError::EngineOperationFailed),
        };
        let matching = api.match_interface.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(NonNull::new(unsafe { matching(self.function, name.as_ptr(), minimum) }))
    }
}

fn check(success: bool) -> Result<(), ApiError> {
    if success { Ok(()) } else { Err(ApiError::EngineOperationFailed) }
}

pub fn get_current_map() -> Result<String, ApiError> {
    let function = host::engine_api()?.get_current_map.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { host::string_from_c_ptr(function()) }.into_owned())
}

pub fn is_map_valid(map: &str) -> Result<bool, ApiError> {
    let function = host::engine_api()?.is_map_valid.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(map, |text| Ok(unsafe { function(text.as_ptr()) }))
}

pub fn get_game_time() -> Result<f32, ApiError> {
    let function = host::engine_api()?.get_game_time.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

pub fn get_game_tick_count() -> Result<i32, ApiError> {
    let function = host::engine_api()?.get_game_tick_count.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

pub fn get_game_frame_time() -> Result<f32, ApiError> {
    let function = host::engine_api()?.get_game_frame_time.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

pub fn get_max_clients() -> Result<i32, ApiError> {
    let function = host::engine_api()?.get_max_clients.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

pub fn get_engine_time() -> Result<f64, ApiError> {
    let function = host::engine_api()?.get_engine_time.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

pub fn get_game_directory() -> Result<String, ApiError> {
    let function = host::engine_api()?.get_game_directory.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { host::string_from_c_ptr(function()) }.into_owned())
}

pub fn is_server_paused() -> Result<bool, ApiError> {
    let function = host::engine_api()?.is_server_paused.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

pub fn precache_resource(resource: &str) -> Result<(), ApiError> {
    let function = host::engine_api()?.precache_resource.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(resource, |text| check(unsafe { function(text.as_ptr()) }))
}

pub fn clear_plugin_resources(plugin_id: usize) {
    if let Ok(api) = host::engine_api()
        && let Some(clear) = api.clear_plugin_resources
    {
        unsafe { clear(plugin_id) };
    }
}

pub fn is_resource_precached(resource: &str) -> Result<bool, ApiError> {
    let function = host::engine_api()?.is_resource_precached.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(resource, |text| Ok(unsafe { function(text.as_ptr()) }))
}

pub fn server_command(command: &str) -> Result<(), ApiError> {
    let function = host::engine_api()?.server_command.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(command, |text| {
        unsafe { function(text.as_ptr()) };
        Ok(())
    })
}

pub fn get_game_rules_proxy() -> Result<i32, ApiError> {
    let function = host::engine_api()?.get_game_rules_proxy.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

/// Returns the handle owning the game rules. The game SDK resolves its schema path.
pub fn get_game_rules() -> Result<Option<i32>, ApiError> {
    let function = host::engine_api()?.get_game_rules.ok_or(ApiError::FunctionNotAvailable)?;
    let handle = unsafe { function() };
    Ok((handle != INVALID_ENTITY_HANDLE).then_some(handle))
}

pub fn get_game_team_manager(team: i32) -> Result<i32, ApiError> {
    let function = host::engine_api()?.get_game_team_manager.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(team) })
}

pub fn get_game_team_score(team: i32) -> Result<i32, ApiError> {
    let function = host::engine_api()?.get_game_team_score.ok_or(ApiError::FunctionNotAvailable)?;
    let mut value = 0;
    check(unsafe { function(team, &mut value) })?;
    Ok(value)
}

pub fn get_game_player_count(team: i32) -> Result<i32, ApiError> {
    let function = host::engine_api()?.get_game_player_count.ok_or(ApiError::FunctionNotAvailable)?;
    let mut value = 0;
    check(unsafe { function(team, &mut value) })?;
    Ok(value)
}

pub fn get_game_total_rounds_played() -> Result<i32, ApiError> {
    let function = host::engine_api()?
        .get_game_total_rounds_played
        .ok_or(ApiError::FunctionNotAvailable)?;
    let mut value = 0;
    check(unsafe { function(&mut value) })?;
    Ok(value)
}

pub fn terminate_round(delay: f32, reason: i32) -> Result<(), ApiError> {
    let function = host::engine_api()?.terminate_round.ok_or(ApiError::FunctionNotAvailable)?;
    check(unsafe { function(delay, reason) })
}

pub fn emit_sound(object: &SchemaObject, sound: &str, pitch: i32, volume: f32, delay: f32) -> Result<(), ApiError> {
    if sound.is_empty() {
        return Err(ApiError::InvalidString);
    }
    let function = host::engine_api()?.emit_sound.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(sound, |sound| {
        object.with_object(|object| check(unsafe { function(object, sound.as_ptr(), pitch, volume, delay) }))
    })
}

pub fn dispatch_particle(
    object: &SchemaObject,
    name: &str,
    attachment: i32,
    attachment_point: i8,
    attachment_name: &str,
    recipients: u64,
) -> Result<(), ApiError> {
    let function = host::engine_api()?.dispatch_particle.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(name, |name| {
        host::with_c_str(attachment_name, |attachment_name| {
            object.with_object(|object| {
                if unsafe {
                    function(
                        object,
                        name.as_ptr(),
                        attachment,
                        attachment_point,
                        attachment_name.as_ptr(),
                        recipients,
                    )
                } {
                    Ok(())
                } else {
                    Err(ApiError::EntityOperationFailed)
                }
            })
        })
    })
}

pub fn stop_sound(object: &SchemaObject, sound: &str) -> Result<(), ApiError> {
    let function = host::engine_api()?.stop_sound.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(sound, |sound| {
        object.with_object(|object| check(unsafe { function(object, sound.as_ptr()) }))
    })
}

pub fn emit_sound_to_client(
    slot: i32,
    sound: &str,
    volume: f32,
    flags: i32,
    pitch: i32,
    origin: [f32; 3],
    sound_time: f32,
) -> Result<(), ApiError> {
    let function = host::engine_api()?.emit_sound_to_client.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(sound, |sound| {
        check(unsafe {
            function(
                slot,
                sound.as_ptr(),
                volume,
                flags,
                pitch,
                origin[0],
                origin[1],
                origin[2],
                sound_time,
            )
        })
    })
}

pub fn get_public_address(only_base: bool) -> Result<String, ApiError> {
    let function = host::engine_api()?.get_public_address.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { host::string_from_c_ptr(function(only_base)) }.into_owned())
}

pub fn get_local_address(only_base: bool) -> Result<String, ApiError> {
    let function = host::engine_api()?.get_local_address.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { host::string_from_c_ptr(function(only_base)) }.into_owned())
}

pub fn query_interface(module: &str, name: &str) -> Result<Option<NonNull<c_void>>, ApiError> {
    let function = host::engine_api()?.query_interface.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(module, |module| {
        host::with_c_str(name, |name| Ok(NonNull::new(unsafe { function(module.as_ptr(), name.as_ptr()) })))
    })
}

pub fn get_tick_interval() -> Result<f64, ApiError> {
    let function = host::engine_api()?.get_tick_interval.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

pub fn get_ticked_time() -> Result<f64, ApiError> {
    let function = host::engine_api()?.get_ticked_time.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

pub fn is_dedicated_server() -> Result<bool, ApiError> {
    let function = host::engine_api()?.is_dedicated_server.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

pub fn next_frame(callback: impl FnOnce() + 'static) -> Result<(), ApiError> {
    queue_task(false, callback)
}

pub fn next_world_update(callback: impl FnOnce() + 'static) -> Result<(), ApiError> {
    queue_task(true, callback)
}

pub fn run_on_tick(tick: i32, callback: impl FnOnce() + 'static) -> Result<(), ApiError> {
    let function = host::engine_api()?.run_on_tick.ok_or(ApiError::FunctionNotAvailable)?;
    queue_closure(|call, data, release| unsafe { function(tick, call, data, release) }, callback)
}

fn queue_task(world_update: bool, callback: impl FnOnce() + 'static) -> Result<(), ApiError> {
    let api = host::engine_api()?;
    let function = if world_update { api.next_world_update } else { api.next_frame }.ok_or(ApiError::FunctionNotAvailable)?;
    queue_closure(|call, data, release| unsafe { function(call, data, release) }, callback)
}

fn queue_closure<F: FnOnce() + 'static>(
    function: impl FnOnce(source2rust_abi::S2REngineTaskFn, *mut c_void, source2rust_abi::S2REngineTaskFn) -> bool,
    callback: F,
) -> Result<(), ApiError> {
    let data = Box::into_raw(Box::new(Some(callback))).cast();
    if !function(call::<F>, data, release::<F>) {
        unsafe { release::<F>(data) };
        return Err(ApiError::EngineOperationFailed);
    }
    Ok(())
}

unsafe extern "C" fn call<F: FnOnce()>(data: *mut c_void) {
    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| {
        let callback = unsafe { (&mut *data.cast::<Option<F>>()).take() };
        if let Some(callback) = callback {
            callback();
        }
    })) {
        let message = crate::panic_message(payload.as_ref());
        let _ = host::log(LOG_ERROR, &format!("Engine task panicked: {message}"));
    }
}

unsafe extern "C" fn release<F>(data: *mut c_void) {
    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(data.cast::<Option<F>>())) })) {
        let message = crate::panic_message(payload.as_ref());
        let _ = host::log(LOG_ERROR, &format!("Engine task cleanup panicked: {message}"));
    }
}

pub fn get_server_language() -> Result<String, ApiError> {
    let function = host::engine_api()?.get_server_language.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { host::string_from_c_ptr(function()) }.into_owned())
}

pub fn get_follow_cs2_guidelines() -> Result<bool, ApiError> {
    let function = host::engine_api()?
        .get_follow_cs2_guidelines
        .ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}
