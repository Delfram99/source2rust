# source2rust-runtime

Runtime support for Source2Rust plugins.

This is a support crate for [Source2Rust](https://github.com/Delfram99/source2rust).
Plugin authors should depend on `source2rust-cs2` (CS2) or `source2rust-sdk`
(shared services) rather than adding this crate directly.

Implements panic guards and background task execution used by generated plugin
entry points. Ordinary plugins use `tasks` and `engine` through their SDK. The
runtime arranges task cancellation during plugin teardown; background code must
return to the game thread before accessing engine APIs.

Panic isolation requires unwinding. It does not isolate memory corruption or
native engine faults. Keep this crate aligned with the other Source2Rust crates.

## Compatibility

Use the version selected by your SDK. The server must support that SDK's plugin API revision.
Minimum Rust version: 1.100.1. Supported plugin targets: Windows x64 MSVC and Linux x64.

## License

GPL-3.0-only. See the included `LICENSE`. Original upstream notices are preserved.
