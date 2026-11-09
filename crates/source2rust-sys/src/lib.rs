#![doc = include_str!("../README.md")]

#[cfg(not(feature = "cs2"))]
compile_error!("select exactly one game feature; currently supported: cs2");

#[cfg(feature = "cs2")]
include!("client.rs");

#[cfg(all(test, feature = "cs2"))]
mod tests;
