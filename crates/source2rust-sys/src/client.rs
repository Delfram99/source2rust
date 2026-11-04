use core::marker::PhantomData;
use std::cell::{Cell, OnceCell};
use std::rc::Rc;

mod error;
mod object;
mod subscription;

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

pub use error::{CallError, ConnectError, NativeAccessError, UnavailableReason};
pub use generated::{SDK_REVISION, api, raw, types};
pub use object::{AsNative, AsNativeMut, ConstObject, Object, Owned};
pub use subscription::Subscription;

/// Generated native objects. Calls retain the safety contracts of s2sdk.
pub mod prelude {
    pub use crate::api::*;
    pub use crate::{CallError, ConnectError, Sdk};
}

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
    /// Loads the SDK extension. Each operation validates its own ABI on first use.
    pub fn connect() -> Result<Self, ConnectError> {
        let pointer = source2rust_host::query_host_interface(generated::INTERFACE_NAME)
            .map_err(|_| ConnectError::HostUnavailable)?
            .ok_or(ConnectError::ExtensionUnavailable)?;

        let diagnostics = source2rust_host::query_host_interface(DIAGNOSTICS_INTERFACE)
            .map_err(|_| ConnectError::HostUnavailable)?
            .ok_or(ConnectError::IncompatibleBindings)?;

        Ok(Self {
            epoch: source2rust_host::host_epoch(),
            api: pointer.cast(),
            diagnostics: diagnostics.cast(),
            functions: OnceCell::new(),
            _thread: PhantomData,
        })
    }

    /// Accesses the raw pointer-based API without creating another connection or cache.
    pub fn raw(&self) -> RawSdk<'_> {
        RawSdk { sdk: self }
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

        self.resolve_operation(index).map(|_| ())
    }

    #[inline]
    fn resolve_operation(&self, index: usize) -> Result<Function, CallError> {
        let (operation, cache_index, key) = &generated::OPERATIONS[index];
        self.resolve(*cache_index, key, operation)
    }

    #[inline]
    fn resolve(&self, index: usize, key: &[u8; 32], operation: &'static str) -> Result<Function, CallError> {
        let pages = self.functions.get_or_init(|| {
            (0..generated::OPERATIONS.len().div_ceil(CACHE_PAGE))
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
