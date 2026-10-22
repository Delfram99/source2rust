# source2rust-abi

C-compatible contracts between the native host and Rust plugins.

This is a support crate for [Source2Rust](https://github.com/Delfram99/source2rust).
Plugin authors should depend on `source2rust-cs2` (CS2) or `source2rust-sdk`
(shared services) rather than adding this crate directly.

Contains version constants, function tables, callback signatures and `repr(C)`
value types. This library is `no_std`; its build script generates a C++ header
using the bundled `cbindgen.toml`, without requiring game SDK submodules.

These contracts are versioned with Source2Rust. Raw pointers and callback lifetimes
are governed by the host API; the C layout alone does not make a call safe.

## Compatibility

Experimental; use the same release as your Source2Rust server and SDK.
Minimum Rust version: 1.99.1. Supported plugin targets: Windows x64 MSVC and Linux x64.

## License

GPL-3.0-only. See the included `LICENSE`. Original upstream notices are preserved.
