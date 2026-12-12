# source2rust-host

Rust wrappers for the Source2Rust host's C interfaces. This crate initializes
the host API, resolves interfaces and converts host errors into `ApiError`.

For CS2 plugins, add [`source2rust-cs2`](https://crates.io/crates/source2rust-cs2).
The SDK initializes the host before your load callback and releases it on unload.
Call engine APIs on the game thread while the plugin is active.
