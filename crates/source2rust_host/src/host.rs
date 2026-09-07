use std::cell::Cell;

use source2rust_abi::{API_VERSION, IFACE_LISTENER, IFACE_SCHEMA, S2RHostApi, S2RListenerApi, S2RSchemaApi};

use crate::ApiError;

#[derive(Clone, Copy)]
struct InterfaceTable {
    schema: S2RSchemaApi,
    listener: S2RListenerApi,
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

    let pointer = unsafe { (host.get_interface)(IFACE_SCHEMA.as_ptr().cast(), API_VERSION as i32) };
    let Some(schema) = (unsafe { pointer.cast::<S2RSchemaApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_LISTENER.as_ptr().cast(), API_VERSION as i32) };
    let Some(listener) = (unsafe { pointer.cast::<S2RListenerApi>().as_ref() }).copied() else {
        return false;
    };

    INTERFACES.with(|interfaces| interfaces.set(Some(InterfaceTable { schema, listener })));
    true
}

pub fn clear_host() {
    INTERFACES.with(|interfaces| interfaces.set(None));
}

pub(crate) fn schema_api() -> Result<S2RSchemaApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.schema).ok_or(ApiError::NotInitialized))
}

pub(crate) fn listener_api() -> Result<S2RListenerApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.listener).ok_or(ApiError::NotInitialized))
}
