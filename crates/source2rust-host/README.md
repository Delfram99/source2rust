# source2rust-host

Low-level Rust access to Source2Rust host interfaces.

This is a support crate for [Source2Rust](https://github.com/Delfram99/source2rust).
Plugin authors should depend on `source2rust-cs2` (CS2) or `source2rust-sdk`
(shared services) rather than adding this crate directly.

Contains FFI wrappers, API initialization and error conversion. Calls normally
require host initialization on the current game thread. Initialization, callback
lifetimes and cleanup are managed by the plugin macros and runtime. Do not
manually initialize the host in ordinary plugin code.

The public game SDK provides the intended typed interface. Optional host functions
report an unavailable-function error when the native host does not provide them.

## Compatibility

Use the version selected by your SDK. The server must support that SDK's plugin API revision.
Minimum Rust version: 1.100.1. Supported plugin targets: Windows x64 MSVC and Linux x64.

## License

GPL-3.0-only. See the included `LICENSE`. Original upstream notices are preserved.
