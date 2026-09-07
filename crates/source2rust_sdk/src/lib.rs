#![forbid(unsafe_code)]

pub mod listeners;
pub mod players;
pub mod schema;

pub use players::CCSPlayerController;
pub use source2rust_host::ApiError;
pub use source2rust_macros::{error, info, listener, plugin, register_listener, warn};

#[doc(hidden)]
pub use source2rust_abi as __abi;
#[doc(hidden)]
pub use source2rust_host as __host;
#[doc(hidden)]
pub use source2rust_runtime as __runtime;

pub mod prelude {
    pub use crate::CCSPlayerController;
    pub use crate::schema::wrappers;
    pub use crate::{ApiError, error, info, listener, listeners, plugin, register_listener, schema, warn};
}
