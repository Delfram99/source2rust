use std::borrow::Cow;
use std::cell::Cell;
use std::ffi::{CStr, CString, c_char};

use source2rust_abi::{
    API_VERSION, IFACE_EVENT, IFACE_LISTENER, IFACE_PLAYER, IFACE_SCHEMA, S2REventApi, S2RHostApi, S2RListenerApi, S2RPlayerApi,
    S2RSchemaApi,
};

use crate::ApiError;

#[derive(Clone, Copy)]
struct InterfaceTable {
    host: S2RHostApi,
    player: S2RPlayerApi,
    listener: S2RListenerApi,
    schema: S2RSchemaApi,
    event: S2REventApi,
}

thread_local! {
    static INTERFACES: Cell<Option<InterfaceTable>> = const { Cell::new(None) };
}

/// # Safety
///
/// `host` must provide valid ABI tables and callbacks until `clear_host`.
pub unsafe fn init_host(host: &S2RHostApi) -> bool {
    if host.version != API_VERSION as i32 || INTERFACES.with(|interfaces| interfaces.get().is_some()) {
        return false;
    }

    let pointer = unsafe { (host.get_interface)(IFACE_PLAYER.as_ptr().cast(), API_VERSION as i32) };
    let Some(player) = (unsafe { pointer.cast::<S2RPlayerApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_LISTENER.as_ptr().cast(), API_VERSION as i32) };
    let Some(listener) = (unsafe { pointer.cast::<S2RListenerApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_SCHEMA.as_ptr().cast(), API_VERSION as i32) };
    let Some(schema) = (unsafe { pointer.cast::<S2RSchemaApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_EVENT.as_ptr().cast(), API_VERSION as i32) };
    let Some(event) = (unsafe { pointer.cast::<S2REventApi>().as_ref() }).copied() else {
        return false;
    };

    INTERFACES.with(|interfaces| {
        interfaces.set(Some(InterfaceTable {
            host: *host,
            player,
            listener,
            schema,
            event,
        }))
    });
    true
}

pub fn clear_host() {
    INTERFACES.with(|interfaces| interfaces.set(None));
}

pub fn is_initialized() -> bool {
    INTERFACES.with(|interfaces| interfaces.get().is_some())
}

pub(crate) fn player_api() -> Result<S2RPlayerApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.player).ok_or(ApiError::NotInitialized))
}

pub(crate) fn listener_api() -> Result<S2RListenerApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.listener).ok_or(ApiError::NotInitialized))
}

pub(crate) fn schema_api() -> Result<S2RSchemaApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.schema).ok_or(ApiError::NotInitialized))
}

pub fn log(level: u32, message: &str) -> Result<(), ApiError> {
    let api = INTERFACES.with(|interfaces| interfaces.get().map(|table| table.host).ok_or(ApiError::NotInitialized))?;
    with_c_str(message, |message| {
        unsafe { (api.log)(level, message.as_ptr()) };
        Ok(())
    })
}

pub fn with_c_str<T>(text: &str, call: impl FnOnce(&CStr) -> Result<T, ApiError>) -> Result<T, ApiError> {
    let mut buffer = [0; 512];
    if text.len() < buffer.len() {
        buffer[..text.len()].copy_from_slice(text.as_bytes());
        let text = CStr::from_bytes_with_nul(&buffer[..=text.len()]).map_err(|_| ApiError::InvalidString)?;
        call(text)
    } else {
        let text = CString::new(text).map_err(|_| ApiError::InvalidString)?;
        call(&text)
    }
}

/// # Safety
/// A non-null `pointer` must reference a C string valid for `'a`.
pub unsafe fn string_from_c_ptr<'a>(pointer: *const c_char) -> Cow<'a, str> {
    if pointer.is_null() {
        Cow::Borrowed("")
    } else {
        unsafe { CStr::from_ptr(pointer) }.to_string_lossy()
    }
}

pub(crate) fn event_api() -> Result<S2REventApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.event).ok_or(ApiError::NotInitialized))
}
