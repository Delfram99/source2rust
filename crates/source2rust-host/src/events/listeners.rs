use std::ffi::c_void;
use std::marker::PhantomData;
use std::rc::Rc;

use crate::{ApiError, host};

#[doc(hidden)]
pub struct ListenerRegistration {
    pub register: fn() -> Result<ListenerHandle, ApiError>,
}

inventory::collect!(ListenerRegistration);

#[doc(hidden)]
pub fn register_all() -> Result<(), ApiError> {
    for listener in inventory::iter::<ListenerRegistration> {
        (listener.register)()?;
    }
    Ok(())
}

/// Explicit removal handle for an engine listener; dropping it leaves registration intact.
#[derive(Clone, Copy)]
pub struct ListenerHandle {
    id: i32,
    callback: *const c_void,
    _thread: PhantomData<Rc<()>>,
}

/// Callback-scoped engine resource manifest. Resources are added immediately.
pub struct ResourceManifest<'a> {
    raw: &'a source2rust_abi::S2RResourceManifest,
    _thread: PhantomData<Rc<()>>,
}

impl<'a> ResourceManifest<'a> {
    /// # Safety
    /// The manifest and its callback must remain valid for the entire borrow.
    pub unsafe fn from_raw(raw: &'a source2rust_abi::S2RResourceManifest) -> Self {
        Self { raw, _thread: PhantomData }
    }

    /// Adds an engine-relative resource path to this manifest; does not distribute asset files.
    #[track_caller]
    pub fn add_resource(&self, resource: &str) {
        crate::expect_api(
            host::with_c_str(resource, |resource| {
                unsafe { (self.raw.add_resource)(self.raw.context, resource.as_ptr()) };
                Ok(())
            }),
            "manifest.add_resource",
        )
    }
}

impl ListenerHandle {
    /// Removes the listener and returns whether removal succeeded.
    #[track_caller]
    pub fn unregister(self) -> bool {
        crate::expect_api(unsafe { unregister_listener(self.id, self.callback) }, "listener.unregister")
    }
}

/// # Safety
/// `callback` must match `id`, must not unwind, and must remain valid until unload.
pub unsafe fn register(id: i32, callback: *const c_void, priority: i32) -> Result<ListenerHandle, ApiError> {
    if !unsafe { register_listener_with_priority(id, callback, priority) }? {
        return Err(ApiError::ListenerRegistrationFailed);
    }
    Ok(ListenerHandle {
        id,
        callback,
        _thread: PhantomData,
    })
}

/// # Safety
/// `callback` must match the listener's ABI signature, must not unwind, and must
/// remain callable until unregistered and all active dispatches have finished.
pub unsafe fn register_listener(listener_id: i32, callback: *const c_void) -> Result<bool, ApiError> {
    let function = host::listener_api()?.register_listener.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(listener_id, callback) })
}

/// # Safety
/// Any active dispatch may still call `callback` after it is unregistered.
pub unsafe fn unregister_listener(listener_id: i32, callback: *const c_void) -> Result<bool, ApiError> {
    let function = host::listener_api()?.unregister_listener.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(listener_id, callback) })
}

/// Higher priorities run first; equal priorities keep registration order.
///
/// # Safety
/// `callback` must satisfy the same requirements as `register_listener`.
pub unsafe fn register_listener_with_priority(listener_id: i32, callback: *const c_void, priority: i32) -> Result<bool, ApiError> {
    let function = host::listener_api()?
        .register_listener_with_priority
        .ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(listener_id, callback, priority) })
}
