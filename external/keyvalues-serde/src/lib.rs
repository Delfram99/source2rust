// Modified for Source2Rust, 2026: Document the Source2Rust fork and its package name via README.md.
// Based on keyvalues-serde 0.2.4; original MIT OR Apache-2.0 license retained.
// See SOURCE2RUST.md for provenance and changes.

#![doc = include_str!("../README.md")]
#![allow(unknown_lints)]
#![allow(clippy::result_large_err)]
// TODO: resolve this ^^

pub mod de;
pub mod error;
pub mod ser;
mod tokens;

pub use keyvalues_parser as parser;

#[doc(inline)]
pub use de::{
    from_reader, from_reader_with_key, from_str, from_str_raw, from_str_raw_with_key,
    from_str_with_key, from_vdf, from_vdf_with_key, Deserializer,
};
#[doc(inline)]
pub use error::{Error, Result};
#[doc(inline)]
pub use ser::{to_string, to_string_with_key, to_writer, to_writer_with_key, Serializer};
