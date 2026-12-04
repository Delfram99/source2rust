#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]
//! Runtime primitives shared by Rust entry points.

pub use source2rust_host::panic_guard;
pub mod tasks;
