//! Synchronous plugin interfaces on the game thread.
//!
//! Raw registration is unsafe because the host cannot verify a manually written
//! wire contract. Prefer the SDK's `#[plugin_interface]` macro.

use std::ffi::c_void;
use std::marker::PhantomData;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use source2rust_abi::{LOG_ERROR, RSInterfaceBuffer, RSInterfaceCall, RSInterfaceDrop};

use crate::{ApiError, expect_api, host};

/// Cached ID for a specific shared contract. Calls validate the provider; copying does not keep it loaded.
#[derive(Clone, Copy, Debug)]
pub struct InterfaceHandle {
    id: usize,
    _local: PhantomData<Rc<()>>,
}

impl InterfaceHandle {
    /// # Safety
    /// Method, arguments and output must match the exact registered C contract.
    /// The provider must fully initialize output before returning true. All
    /// pointers must stay valid until the call returns.
    pub unsafe fn invoke(self, method: u32, arguments: *const c_void, output: *mut c_void) -> Result<(), ApiError> {
        let invoke = host::interface_api()?.invoke.ok_or(ApiError::FunctionNotAvailable)?;

        if unsafe { invoke(self.id, method, arguments, output) } {
            Ok(())
        } else {
            Err(ApiError::InterfaceCallFailed)
        }
    }
}

/// Returns `None` if no provider matches the exact version and wire contract.
/// Look up optional services when needed. After a provider reloads, calling
/// [`InterfaceHandle::invoke`] on the old handle returns [`ApiError::InterfaceCallFailed`].
#[track_caller]
pub fn find(name: &str, version: u32, contract: &str) -> Option<InterfaceHandle> {
    expect_api(
        (|| {
            let find = host::interface_api()?.find.ok_or(ApiError::FunctionNotAvailable)?;

            host::with_c_str(name, |name| {
                host::with_c_str(contract, |contract| {
                    let id = unsafe { find(name.as_ptr(), version, contract.as_ptr()) };
                    Ok((id != 0).then_some(InterfaceHandle { id, _local: PhantomData }))
                })
            })
        })(),
        "interfaces.find",
    )
}

/// # Safety
/// Callbacks must implement the named/versioned C contract exactly, must not
/// unwind, and must remain valid until release. Registration transfers ownership
/// of data only on success. Release must destroy data in its allocating DLL.
pub unsafe fn register_raw(
    name: &str,
    version: u32,
    contract: &str,
    data: *mut c_void,
    call: RSInterfaceCall,
    release: RSInterfaceDrop,
) -> Result<(), ApiError> {
    let register = host::interface_api()?.register_interface.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(name, |name| {
        host::with_c_str(contract, |contract| {
            if unsafe { register(name.as_ptr(), version, contract.as_ptr(), data, call, release) } {
                Ok(())
            } else {
                Err(ApiError::InterfaceRegistrationFailed)
            }
        })
    })
}

type Dispatch<T> = unsafe fn(&T, u32, *const c_void, *mut c_void) -> bool;

struct Provider<T> {
    value: T,
    dispatch: Dispatch<T>,
}

/// # Safety
/// Dispatch must implement the given C contract for every method and initialize
/// output on success. Used by generated interfaces; prefer their registrar.
#[doc(hidden)]
pub unsafe fn register<T: 'static>(name: &str, version: u32, contract: &str, value: T, dispatch: Dispatch<T>) {
    let data = Box::into_raw(Box::new(Provider { value, dispatch })).cast();

    let result = unsafe { register_raw(name, version, contract, data, call::<T>, release::<T>) };

    if result.is_err() {
        unsafe { release::<T>(data) };
    }

    expect_api(result, "interfaces.register");
}

unsafe extern "C" fn call<T>(data: *mut c_void, method: u32, arguments: *const c_void, output: *mut c_void) -> bool {
    match catch_unwind(AssertUnwindSafe(|| {
        let provider = unsafe { &*data.cast::<Provider<T>>() };
        unsafe { (provider.dispatch)(&provider.value, method, arguments, output) }
    })) {
        Ok(success) => success,
        Err(payload) => {
            let _ = host::log(
                LOG_ERROR,
                &format!("Plugin interface panicked: {}", crate::panic_message(payload.as_ref())),
            );
            false
        }
    }
}

unsafe extern "C" fn release<T>(data: *mut c_void) {
    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(data.cast::<Provider<T>>())) })) {
        let _ = host::log(
            LOG_ERROR,
            &format!("Plugin interface cleanup panicked: {}", crate::panic_message(payload.as_ref())),
        );
    }
}

#[doc(hidden)]
pub fn output_buffer(value: &mut Vec<u8>) -> RSInterfaceBuffer {
    unsafe extern "C" fn write(context: *mut c_void, data: *const u8, length: usize) {
        let output = unsafe { &mut *context.cast::<Vec<u8>>() };
        output.extend_from_slice(unsafe { std::slice::from_raw_parts(data, length) });
    }
    RSInterfaceBuffer {
        context: (value as *mut Vec<u8>).cast(),
        write,
    }
}
