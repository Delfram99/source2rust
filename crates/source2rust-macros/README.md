# source2rust-macros

Procedural macros used by the Source2Rust SDKs.

This is a support crate for [Source2Rust](https://github.com/Delfram99/source2rust).
Plugin authors should depend on `source2rust-cs2` (CS2) or `source2rust-sdk`
(shared services) rather than adding this crate directly.

Provides `plugin!`, command, listener, event, user-message, configuration and
shared-interface macros. Import these through `source2rust_cs2::prelude::*` or
`source2rust_sdk::prelude::*`; a direct macros-only dependency is insufficient.

Generated code resolves the SDK dependency from the consuming Cargo manifest,
including renamed dependencies. CS2 is selected when both facades are present.
Callbacks use the player and event types belonging to that SDK.

## Compatibility

Use the version selected by your SDK. The server must support that SDK's plugin API revision.
Minimum Rust version: 1.100.1. Supported plugin targets: Windows x64 MSVC and Linux x64.

## License

GPL-3.0-only. See the included `LICENSE`. Original upstream notices are preserved.
