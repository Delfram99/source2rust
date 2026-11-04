#![doc = include_str!("../README.md")]

const DIAGNOSTICS_INTERFACE: &core::ffi::CStr = c"S2RSdkDiagnostics001";

include!("client.rs");

#[cfg(test)]
mod tests;
