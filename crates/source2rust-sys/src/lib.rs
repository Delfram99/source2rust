#![doc = include_str!("../README.md")]

use core::fmt;
use core::marker::PhantomData;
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

/// A native adapter caught a C++ exception. A record result was not constructed;
/// other side effects and writes through arguments are not rolled back.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeException;

impl fmt::Display for NativeException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("s2sdk call raised a C++ exception")
    }
}

impl std::error::Error for NativeException {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectError {
    HostUnavailable,
    IncompatibleBindings,
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::HostUnavailable => "Source2Rust is not initialized on this thread",
            Self::IncompatibleBindings => "the host does not provide this s2sdk binding contract",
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
    functions: core::ptr::NonNull<generated::Functions>,
    _thread: PhantomData<Rc<()>>,
}

impl Sdk {
    /// Connects only when the host has the exact generated SDK contract.
    pub fn connect() -> Result<Self, ConnectError> {
        let pointer = source2rust_host::query_host_interface(generated::INTERFACE_NAME)
            .map_err(|_| ConnectError::HostUnavailable)?
            .ok_or(ConnectError::IncompatibleBindings)?;
        Ok(Self {
            functions: pointer.cast(),
            _thread: PhantomData,
        })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn connection_requires_initialized_host() {
        assert!(matches!(super::Sdk::connect(), Err(super::ConnectError::HostUnavailable)));
    }
}
