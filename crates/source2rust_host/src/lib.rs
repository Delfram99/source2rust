#![deny(unsafe_code)]

mod error;
pub mod events;
#[allow(unsafe_code)]
mod host;
#[allow(unsafe_code)]
pub mod players;
#[allow(unsafe_code)]
pub mod schema;

pub use error::ApiError;
pub use host::{clear_host, init_host, is_initialized, log, string_from_c_ptr, with_c_str};

#[doc(hidden)]
pub use inventory as __inventory;
