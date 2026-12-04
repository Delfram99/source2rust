use core::ptr::NonNull;
use std::cell::{Cell, OnceCell};
use std::ffi::CString;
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
pub use generated::{SDK_GAME, SDK_REVISION, api, raw, types};
pub use object::{AsNative, AsNativeMut, ConstObject, Object, Owned, Value};
pub use subscription::{HookAction, Subscription};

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
type OperationCache = OnceCell<Box<[OnceCell<Box<CachePage>>]>>;

/// Generated s2sdk operations, available on the plugin's game thread.
/// Clones share the connection and its operation cache.
///
/// Calls are unsafe: the caller must keep the host and all referenced native
/// objects alive, obey the C++ method's preconditions and clean up any native
/// registrations before unloading. This handle does not keep the host loaded.
#[derive(Clone)]
pub struct Sdk {
    epoch: u64,
    api: NonNull<Api>,
    diagnostics: NonNull<Diagnostics>,
    functions: Rc<OperationCache>,
}

impl Sdk {
    /// Loads the SDK extension. Each operation validates its own ABI on first use.
    pub fn connect() -> Result<Self, ConnectError> {
        let pointer = source2rust_host::query_host_interface(generated::INTERFACE_NAME)
            .map_err(|_| ConnectError::HostUnavailable)?
            .ok_or(ConnectError::ExtensionUnavailable)?;

        let diagnostics = source2rust_host::query_host_interface(generated::DIAGNOSTICS_INTERFACE)
            .map_err(|_| ConnectError::HostUnavailable)?
            .ok_or(ConnectError::IncompatibleBindings)?;

        Ok(Self {
            epoch: source2rust_host::host_epoch(),
            api: pointer.cast(),
            diagnostics: diagnostics.cast(),
            functions: Rc::default(),
        })
    }

    /// Checks a path in [`raw`], for example `entity_system::global`.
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
        let (operation, native, key) = &generated::OPERATIONS[index];

        self.resolve(index, key, operation, native)
    }

    #[inline]
    fn resolve(&self, index: usize, key: &[u8; 32], operation: &'static str, native: &str) -> Result<Function, CallError> {
        let entry = self.cache_entry(index);
        let result = entry.get().unwrap_or_else(|| {
            let result = self.lookup(key, native);
            entry.set(Some(result));
            result
        });

        result.map_err(|reason| CallError::Unavailable { operation, reason })
    }

    fn cache_entry(&self, index: usize) -> &Cell<Option<Cached>> {
        let pages = self.functions.get_or_init(|| {
            (0..generated::OPERATIONS.len().div_ceil(CACHE_PAGE))
                .map(|_| OnceCell::new())
                .collect()
        });
        let page = pages[index / CACHE_PAGE].get_or_init(|| Box::new(core::array::from_fn(|_| Cell::new(None))));

        &page[index % CACHE_PAGE]
    }

    fn lookup(&self, key: &[u8; 32], native: &str) -> Cached {
        // SAFETY: The connected resolver borrows the operation key for this call.
        if let Some(function) = unsafe { (self.api.as_ref().resolve)(key.as_ptr()) } {
            return Ok(function);
        }

        let name = CString::new(native.replace("::", "_")).expect("generated operation name");
        // SAFETY: The matching diagnostics interface borrows both buffers only for the call.
        let status = unsafe { (self.diagnostics.as_ref().status)(name.as_ptr(), key.as_ptr()) };

        Err(match status {
            2 => UnavailableReason::IncompatibleAbi,
            3 => UnavailableReason::MissingService,
            _ => UnavailableReason::MissingOperation,
        })
    }
}
