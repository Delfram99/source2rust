use std::ffi::{CStr, c_void};
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::OnceLock;

use source2rust_abi::{S2REventApi, S2REventCallback, S2REventContext};

use crate::host::{event_api, with_c_str};
use crate::{ApiError, string_from_c_ptr};

/// A static event field name with a lazily cached engine key ID.
///
/// Reuse a `static EventKey` for repeated field access; construction performs no host call.
pub struct EventKey {
    name: &'static CStr,
    id: OnceLock<u32>,
}

impl EventKey {
    /// Creates a static field key whose ID is interned on first use.
    pub const fn new(name: &'static CStr) -> Self {
        Self { name, id: OnceLock::new() }
    }
}

/// Converts a string or cached [`EventKey`] to an engine field ID.
pub trait AsEventKey {
    /// Returns the engine key ID, caching it when supported by the implementation.
    fn intern(&self) -> Result<u32, ApiError>;
}

fn intern(name: &CStr) -> Result<u32, ApiError> {
    let function = event_api()?.event_intern_key.ok_or(ApiError::FunctionNotAvailable)?;
    let id = unsafe { function(name.as_ptr()) };
    if id == u32::MAX { Err(ApiError::InvalidString) } else { Ok(id) }
}

impl AsEventKey for EventKey {
    fn intern(&self) -> Result<u32, ApiError> {
        if let Some(id) = self.id.get() {
            return Ok(*id);
        }
        let id = intern(self.name)?;
        let _ = self.id.set(id);
        Ok(id)
    }
}

impl AsEventKey for str {
    fn intern(&self) -> Result<u32, ApiError> {
        with_c_str(self, intern)
    }
}

#[derive(Clone, Copy)]
pub struct GameEvent<'event> {
    handle: NonNull<c_void>,
    context: *mut S2REventContext,
    _lifetime: PhantomData<&'event ()>,
    _local: PhantomData<Rc<()>>,
}

/// # Safety
/// The event and optional writable context must remain valid until `call` returns.
pub unsafe fn with_event<R>(
    handle: *mut c_void,
    context: *mut S2REventContext,
    call: impl for<'event> FnOnce(GameEvent<'event>) -> R,
) -> R {
    call(GameEvent {
        handle: NonNull::new(handle).expect("event callback received null"),
        context,
        _lifetime: PhantomData,
        _local: PhantomData,
    })
}

impl GameEvent<'_> {
    pub fn name(&self) -> Result<String, ApiError> {
        let function = event_api()?.event_get_name.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { string_from_c_ptr(function(self.handle.as_ptr())) }.into_owned())
    }

    pub fn dont_broadcast(&self) -> bool {
        unsafe { self.context.as_ref() }.is_some_and(|context| context.dont_broadcast)
    }

    pub fn set_dont_broadcast(&self, value: bool) {
        if !self.context.is_null() {
            unsafe { (*self.context).dont_broadcast = value };
        }
    }

    pub fn fire_to_client(&self, slot: i32) -> Result<(), ApiError> {
        let function = event_api()?.fire_event_to_client.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.handle.as_ptr(), slot) })
    }

    pub fn get_bool(&self, key: &(impl AsEventKey + ?Sized)) -> Result<bool, ApiError> {
        let function = event_api()?.event_get_bool_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { function(self.handle.as_ptr(), key.intern()?) })
    }

    pub fn set_bool(&self, key: &(impl AsEventKey + ?Sized), value: bool) -> Result<(), ApiError> {
        let function = event_api()?.event_set_bool_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.handle.as_ptr(), key.intern()?, value) })
    }

    pub fn get_int(&self, key: &(impl AsEventKey + ?Sized)) -> Result<i32, ApiError> {
        let function = event_api()?.event_get_int_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { function(self.handle.as_ptr(), key.intern()?) })
    }

    pub fn set_int(&self, key: &(impl AsEventKey + ?Sized), value: i32) -> Result<(), ApiError> {
        let function = event_api()?.event_set_int_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.handle.as_ptr(), key.intern()?, value) })
    }

    pub fn get_float(&self, key: &(impl AsEventKey + ?Sized)) -> Result<f32, ApiError> {
        let function = event_api()?.event_get_float_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { function(self.handle.as_ptr(), key.intern()?) })
    }

    pub fn set_float(&self, key: &(impl AsEventKey + ?Sized), value: f32) -> Result<(), ApiError> {
        let function = event_api()?.event_set_float_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.handle.as_ptr(), key.intern()?, value) })
    }

    pub fn get_string(&self, key: &(impl AsEventKey + ?Sized)) -> Result<String, ApiError> {
        let function = event_api()?.event_get_string_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { string_from_c_ptr(function(self.handle.as_ptr(), key.intern()?)) }.into_owned())
    }

    pub fn set_string(&self, key: &(impl AsEventKey + ?Sized), value: &str) -> Result<(), ApiError> {
        let function = event_api()?.event_set_string_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        with_c_str(value, |value| {
            success(unsafe { function(self.handle.as_ptr(), key.intern()?, value.as_ptr()) })
        })
    }

    pub fn get_uint64(&self, key: &(impl AsEventKey + ?Sized)) -> Result<u64, ApiError> {
        let function = event_api()?.event_get_uint64_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { function(self.handle.as_ptr(), key.intern()?) })
    }

    pub fn set_uint64(&self, key: &(impl AsEventKey + ?Sized), value: u64) -> Result<(), ApiError> {
        let function = event_api()?.event_set_uint64_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.handle.as_ptr(), key.intern()?, value) })
    }

    pub fn get_ptr(&self, key: &(impl AsEventKey + ?Sized)) -> Result<*mut c_void, ApiError> {
        let function = event_api()?.event_get_ptr_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { function(self.handle.as_ptr(), key.intern()?) })
    }

    pub fn get_player_slot(&self, key: &(impl AsEventKey + ?Sized)) -> Result<i32, ApiError> {
        let function = event_api()?.event_get_player_slot_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { function(self.handle.as_ptr(), key.intern()?) })
    }

    pub fn set_player_slot(&self, key: &(impl AsEventKey + ?Sized), value: i32) -> Result<(), ApiError> {
        let function = event_api()?.event_set_player_slot_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.handle.as_ptr(), key.intern()?, value) })
    }

    pub fn get_player_pawn_handle(&self, key: &(impl AsEventKey + ?Sized)) -> Result<i32, ApiError> {
        let function = event_api()?
            .event_get_player_pawn_handle_by_key
            .ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { function(self.handle.as_ptr(), key.intern()?) })
    }

    pub fn get_entity_handle(&self, key: &(impl AsEventKey + ?Sized)) -> Result<i32, ApiError> {
        let function = event_api()?.event_get_entity_handle_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { function(self.handle.as_ptr(), key.intern()?) })
    }

    pub fn set_entity_handle(&self, key: &(impl AsEventKey + ?Sized), value: i32) -> Result<(), ApiError> {
        let function = event_api()?.event_set_entity_handle_by_key.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.handle.as_ptr(), key.intern()?, value) })
    }

    pub fn get_player_controller_handle(&self, key: &(impl AsEventKey + ?Sized)) -> Result<i32, ApiError> {
        let function = event_api()?
            .event_get_player_controller_handle_by_key
            .ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { function(self.handle.as_ptr(), key.intern()?) })
    }

    pub fn set_player_controller_handle(&self, key: &(impl AsEventKey + ?Sized), value: i32) -> Result<(), ApiError> {
        let function = event_api()?
            .event_set_player_controller_handle_by_key
            .ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.handle.as_ptr(), key.intern()?, value) })
    }
}

fn success(value: bool) -> Result<(), ApiError> {
    if value { Ok(()) } else { Err(ApiError::EventOperationFailed) }
}

pub struct OwnedEvent {
    handle: Option<NonNull<c_void>>,
    _local: PhantomData<Rc<()>>,
}

impl OwnedEvent {
    pub fn create(name: &str, force: bool) -> Result<Self, ApiError> {
        let function = event_api()?.create_event.ok_or(ApiError::FunctionNotAvailable)?;
        let handle = with_c_str(name, |name| Ok(unsafe { function(name.as_ptr(), force) }))?;
        Ok(Self {
            handle: Some(NonNull::new(handle).ok_or(ApiError::EventOperationFailed)?),
            _local: PhantomData,
        })
    }

    pub fn event(&self) -> GameEvent<'_> {
        GameEvent {
            handle: self.handle.expect("owned event"),
            context: std::ptr::null_mut(),
            _lifetime: PhantomData,
            _local: PhantomData,
        }
    }

    /// Consumes the event even when the engine reports that it was blocked.
    pub fn fire(mut self, dont_broadcast: bool) -> Result<bool, ApiError> {
        let function = event_api()?.fire_event.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { function(self.handle.take().expect("owned event").as_ptr(), dont_broadcast) })
    }

    pub fn cancel(mut self) -> Result<(), ApiError> {
        let function = event_api()?.cancel_event.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.handle.take().expect("owned event").as_ptr()) })
    }
}

impl Drop for OwnedEvent {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take()
            && let Ok(api) = event_api()
            && let Some(cancel) = api.cancel_event
        {
            unsafe { cancel(handle.as_ptr()) };
        }
    }
}

pub fn load_events_from_file(path: &str, search_all: bool) -> Result<i32, ApiError> {
    let function = event_api()?.load_events_from_file.ok_or(ApiError::FunctionNotAvailable)?;
    with_c_str(path, |path| Ok(unsafe { function(path.as_ptr(), search_all) }))
}

/// # Safety
/// The plugin must have stopped using its event callbacks and owned events.
pub unsafe fn clear_plugin(plugin_id: usize) {
    if let Ok(S2REventApi {
        clear_plugin_events: Some(clear),
        ..
    }) = event_api()
    {
        unsafe { clear(plugin_id) };
    }
}

pub struct EventRegistration {
    pub register: fn() -> Result<EventHook, ApiError>,
}

inventory::collect!(EventRegistration);

pub fn register_all() -> Result<(), ApiError> {
    for registration in inventory::iter::<EventRegistration> {
        (registration.register)()?;
    }
    Ok(())
}

/// Explicit removal handle for a game-event hook. Dropping it does not unregister.
pub struct EventHook {
    name: String,
    mode: i32,
    callback: S2REventCallback,
    _local: PhantomData<Rc<()>>,
}

impl EventHook {
    /// Removes the event hook early; plugin unload also removes it.
    #[track_caller]
    pub fn unregister(self) {
        let result = event_api().and_then(|api| {
            let function = api.unhook_event.ok_or(ApiError::FunctionNotAvailable)?;
            with_c_str(&self.name, |name| {
                success(unsafe { function(name.as_ptr(), self.mode, self.callback) })
            })
        });
        crate::expect_api(result, "event.unregister");
    }
}

/// # Safety
/// `callback` must implement the event ABI and remain valid until unregistered or plugin unload.
pub unsafe fn register(name: &str, mode: i32, callback: S2REventCallback) -> Result<EventHook, ApiError> {
    let function = event_api()?.hook_event.ok_or(ApiError::FunctionNotAvailable)?;
    with_c_str(name, |name| success(unsafe { function(name.as_ptr(), mode, callback) }))?;
    Ok(EventHook {
        name: name.to_owned(),
        mode,
        callback,
        _local: PhantomData,
    })
}
