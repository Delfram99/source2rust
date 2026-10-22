#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]
//! Runtime primitives shared by Rust entry points.

pub mod panic_guard;
pub mod tasks;
