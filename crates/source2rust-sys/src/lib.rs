#![doc = include_str!("../README.md")]

use core::fmt;
use core::marker::PhantomData;
use std::cell::{Cell, OnceCell};
use std::rc::Rc;

#[cfg(all(target_arch = "x86_64", target_os = "windows", target_env = "msvc"))]
#[path = "generated/windows.rs"]
#[rustfmt::skip]
mod generated;
#[cfg(all(target_arch = "x86_64", target_os = "linux", target_env = "gnu"))]
#[path = "generated/linux.rs"]
#[rustfmt::skip]
mod generated;
#[cfg(not(all(
    target_arch = "x86_64",
    any(all(target_os = "windows", target_env = "msvc"), all(target_os = "linux", target_env = "gnu"))
)))]
compile_error!("source2rust-sys supports Windows MSVC x64 and Linux GNU x64");

pub use generated::{SDK_REVISION, types};

/// Failure to resolve a compatible operation, or an exception in its native implementation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CallError {
    Unavailable { operation: &'static str },
    NativeException,
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable { operation } => write!(
                f,
                "SDK operation {operation} is unavailable or incompatible; rebuild the plugin against the installed SDK"
            ),
            Self::NativeException => f.write_str("s2sdk call raised a C++ exception"),
        }
    }
}
impl std::error::Error for CallError {}

type Function = unsafe extern "C" fn();
#[repr(C)]
struct Api {
    resolve: unsafe extern "C" fn(key: *const u8) -> Option<Function>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectError {
    HostUnavailable,
    IncompatibleBindings,
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::HostUnavailable => "Source2Rust is not initialized on this thread",
            Self::IncompatibleBindings => "the SDK extension is unavailable or does not provide the SDK resolver interface",
        })
    }
}

impl std::error::Error for ConnectError {}

/// Generated s2sdk operations, available on the plugin's game thread.
///
/// Calls are unsafe: the caller must keep the host and all referenced native
/// objects alive, obey the C++ method's preconditions and clean up any native
/// registrations before unloading. This handle does not keep the host loaded.
pub struct Sdk {
    api: core::ptr::NonNull<Api>,
    functions: OnceCell<Box<[Cell<Option<Function>>]>>,
    _thread: PhantomData<Rc<()>>,
}

impl Sdk {
    /// Loads the SDK extension. Each operation validates its own ABI on first use.
    pub fn connect() -> Result<Self, ConnectError> {
        let pointer = source2rust_host::query_host_interface(generated::INTERFACE_NAME)
            .map_err(|_| ConnectError::HostUnavailable)?
            .ok_or(ConnectError::IncompatibleBindings)?;
        Ok(Self {
            api: pointer.cast(),
            functions: OnceCell::new(),
            _thread: PhantomData,
        })
    }
    #[inline]
    fn resolve(&self, index: usize, key: &[u8; 32], operation: &'static str) -> Result<Function, CallError> {
        let functions = self
            .functions
            .get_or_init(|| vec![Cell::new(None); generated::FUNCTION_COUNT].into_boxed_slice());
        if let Some(function) = functions[index].get() {
            return Ok(function);
        }
        let function = unsafe { (self.api.as_ref().resolve)(key.as_ptr()) }.ok_or(CallError::Unavailable { operation })?;
        functions[index].set(Some(function));
        Ok(function)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn connection_requires_initialized_host() {
        assert!(matches!(super::Sdk::connect(), Err(super::ConnectError::HostUnavailable)));
    }
}
