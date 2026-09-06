#![deny(unsafe_code)]

mod error;
#[allow(unsafe_code)]
mod host;
#[allow(unsafe_code)]
pub mod schema;

pub use error::ApiError;
pub use host::{clear_host, init_host};
