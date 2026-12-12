# source2rust-macros

Procedural macros for plugin registration, commands, events, listeners,
configuration and shared interfaces.

For CS2 plugins, add [`source2rust-cs2`](https://crates.io/crates/source2rust-cs2)
and import `source2rust_cs2::prelude::*`. It includes `plugin!`, `#[console_command]`
and `#[game_event_handler]`. [First plugin example](https://github.com/Delfram99/source2rust/blob/main/crates/source2rust-cs2/README.md)

The macros resolve the SDK from your Cargo dependencies, including renamed crates.
If both SDKs are direct dependencies, generated callbacks use the CS2 types.
