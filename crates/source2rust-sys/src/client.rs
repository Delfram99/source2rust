use core::fmt;
use core::marker::PhantomData;
use source2rust_host::host_epoch;
use std::cell::{Cell, OnceCell};
use std::rc::Rc;

mod object;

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
pub use generated::{api, raw};
pub use object::{AsNative, AsNativeMut, ConstObject, Object, Owned, Subscription};

/// Generated native objects. Calls retain the safety contracts of s2sdk.
pub mod prelude {
    pub use crate::api::*;
    pub use crate::{CallError, ConnectError, Sdk};
}

/// Failure to resolve a compatible operation, or an exception in its native implementation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CallError {
    Unavailable {
        operation: &'static str,
        reason: UnavailableReason,
    },
    NativeException,
    NullPointer {
        operation: &'static str,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnavailableReason {
    MissingOperation,
    IncompatibleAbi,
    MissingService,
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable { operation, reason } => write!(
                f,
                "SDK operation {operation}: {}",
                match reason {
                    UnavailableReason::MissingOperation => "not provided by the installed extension",
                    UnavailableReason::IncompatibleAbi => "incompatible native contract; rebuild against the installed SDK",
                    UnavailableReason::MissingService => "required native service is unavailable; check the server log",
                }
            ),
            Self::NativeException => f.write_str("s2sdk call raised a C++ exception"),
            Self::NullPointer { operation } => write!(f, "SDK operation {operation} returned a null pointer"),
        }
    }
}
impl std::error::Error for CallError {}

/// Failure to resolve an SDK virtual method or bind its native hook signature.
#[derive(Debug)]
pub enum NativeAccessError {
    Sdk(CallError),
    Host(source2rust_host::ApiError),
}

impl From<CallError> for NativeAccessError {
    fn from(error: CallError) -> Self {
        Self::Sdk(error)
    }
}
impl From<source2rust_host::ApiError> for NativeAccessError {
    fn from(error: source2rust_host::ApiError) -> Self {
        Self::Host(error)
    }
}
impl fmt::Display for NativeAccessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sdk(e) => e.fmt(f),
            Self::Host(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for NativeAccessError {}

type Function = unsafe extern "C" fn();
#[repr(C)]
struct Api {
    resolve: unsafe extern "C" fn(key: *const u8) -> Option<Function>,
}

#[repr(C)]
struct Diagnostics {
    status: unsafe extern "C" fn(*const core::ffi::c_char, *const u8) -> u32,
}

const CACHE_PAGE: usize = 64;
type Cached = Result<Function, UnavailableReason>;
type CachePage = [Cell<Option<Cached>>; CACHE_PAGE];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectError {
    HostUnavailable,
    ExtensionUnavailable,
    IncompatibleBindings,
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::HostUnavailable => "Source2Rust is not initialized on this thread",
            Self::ExtensionUnavailable => "the SDK extension could not load; check its installation and the server log",
            Self::IncompatibleBindings => "the SDK extension does not provide the required resolver interfaces",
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
    epoch: u64,
    api: core::ptr::NonNull<Api>,
    diagnostics: core::ptr::NonNull<Diagnostics>,
    functions: OnceCell<Box<[OnceCell<Box<CachePage>>]>>,
    _thread: PhantomData<Rc<()>>,
}

/// Low-level generated operations. Prefer the typed views in [`api`].
pub struct RawSdk<'sdk> {
    sdk: &'sdk Sdk,
}

impl Sdk {
    /// Accesses the raw pointer-based API without creating another connection or cache.
    pub fn raw(&self) -> RawSdk<'_> {
        RawSdk { sdk: self }
    }

    /// Loads the SDK extension. Each operation validates its own ABI on first use.
    pub fn connect() -> Result<Self, ConnectError> {
        let pointer = source2rust_host::query_host_interface(generated::INTERFACE_NAME)
            .map_err(|_| ConnectError::HostUnavailable)?
            .ok_or(ConnectError::ExtensionUnavailable)?;
        let diagnostics = source2rust_host::query_host_interface(DIAGNOSTICS_INTERFACE)
            .map_err(|_| ConnectError::HostUnavailable)?
            .ok_or(ConnectError::IncompatibleBindings)?;
        Ok(Self {
            epoch: host_epoch(),
            api: pointer.cast(),
            diagnostics: diagnostics.cast(),
            functions: OnceCell::new(),
            _thread: PhantomData,
        })
    }

    /// Checks a raw operation name before starting work that requires it.
    /// This only checks availability and ABI, not engine object validity.
    ///
    /// # Safety
    /// The host must still be loaded on this plugin's game thread.
    pub unsafe fn check(&self, operation: &'static str) -> Result<(), CallError> {
        let index = generated::OPERATIONS
            .binary_search_by_key(&operation, |entry| entry.0)
            .map_err(|_| CallError::Unavailable {
                operation,
                reason: UnavailableReason::MissingOperation,
            })?;
        let (_, index, key) = &generated::OPERATIONS[index];
        self.resolve(*index, key, operation).map(|_| ())
    }
    #[inline]
    fn resolve(&self, index: usize, key: &[u8; 32], operation: &'static str) -> Result<Function, CallError> {
        let pages = self.functions.get_or_init(|| {
            (0..generated::FUNCTION_COUNT.div_ceil(CACHE_PAGE))
                .map(|_| OnceCell::new())
                .collect()
        });
        let page = pages[index / CACHE_PAGE].get_or_init(|| Box::new(core::array::from_fn(|_| Cell::new(None))));
        let cached = &page[index % CACHE_PAGE];
        if let Some(result) = cached.get() {
            return result.map_err(|reason| CallError::Unavailable { operation, reason });
        }
        let result = unsafe { (self.api.as_ref().resolve)(key.as_ptr()) }.ok_or_else(|| {
            let name = std::ffi::CString::new(operation).expect("generated operation name");
            match unsafe { (self.diagnostics.as_ref().status)(name.as_ptr(), key.as_ptr()) } {
                2 => UnavailableReason::IncompatibleAbi,
                3 => UnavailableReason::MissingService,
                _ => UnavailableReason::MissingOperation,
            }
        });
        cached.set(Some(result));
        result.map_err(|reason| CallError::Unavailable { operation, reason })
    }
}
