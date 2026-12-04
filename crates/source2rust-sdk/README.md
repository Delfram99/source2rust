# source2rust-sdk

Shared Source 2 SDK for [Source2Rust](https://github.com/Delfram99/source2rust).

Game-independent plugin services: lifecycle, commands, clients, configuration,
translations, permissions, timers, async tasks and shared interfaces.
For CS2 plugins, depend on `source2rust-cs2` instead; it re-exports shared services.

## Create a plugin

Create a library crate and use this manifest:

```toml
[package]
name = "my-plugin"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
source2rust-sdk = "=0.0.1"

[profile.dev]
panic = "unwind"

[profile.release]
codegen-units = 1
lto = "thin"
panic = "unwind"
strip = "symbols"
```

In `src/lib.rs`:

```rust no_run
use source2rust_sdk::prelude::*;

plugin! {
    name: "My Plugin",
    version: env!("CARGO_PKG_VERSION"),
    author: "Plugin Author",
    description: "A minimal native plugin.",

    fn on_load(_hot_reload: bool) -> bool {
        info!("My Plugin loaded");
        true
    }

    fn on_unload(_hot_reload: bool) {}
}

#[console_command("my_ping", "Check that the plugin is running")]
fn ping(_player: Option<Client>, command: &CommandInfo) {
    command.reply("Pong!");
}
```

Build with `cargo build --release`. For CS2, copy the resulting `.dll` or `.so`
from `target/release` into `game/csgo/addons/source2rust/plugins/` on the server.
Run `my_ping` from the server console after startup.
The server must already have the matching Source2Rust Metamod module installed;
the Rust crate alone does not install a game server or the native module.
Building a Rust plugin does not require the C++ SDK submodules.

## API guide

The common SDK uses `Client` / `Player` abstractions, not a game's concrete player
controller. It does not contain CS2 schema, events, menus or gameplay bindings.
The existence of this shared layer does not imply that servers for other games
are already supported. Each game needs its own SDK and native host implementation.

| Task | Modules |
| --- | --- |
| Register commands and check permissions | `commands`, `admin` |
| Observe lifecycle callbacks or use event transport | `listeners`, `events` |
| Work with client identities | `players` |
| Send text and translations | `console`, `translations` |
| Load plugin settings or engine metadata | `configs`, `gamedata`, `convars` |
| Work with native key/value data | `keyvalues`, `entity_keyvalues` |
| Access dynamic schema fields and value types | `schema`, `math` |
| Read and write protobuf messages | `user_messages` |
| Schedule work and access engine services | `timers`, `tasks`, `engine` |
| Share a service between plugins | `interfaces` |
| Import the usual plugin types and macros | `prelude` |

Each module contains usage examples and links to its public types and functions.

## Compatibility and execution

This is an experimental API. Use the SDK and server installation from the same
Source2Rust release; do not assume compatibility with other releases or game builds.
Supported targets are `x86_64-pc-windows-msvc` and `x86_64-unknown-linux-gnu`.
The current minimum supported Rust version is 1.100.1.

Host operations belong on the game thread, in plugin callbacks. Use `tasks::run`
for background I/O. Inside those tasks, await `engine::next_frame_async` or
`engine::next_world_update_async` to run a closure on the game thread. The task
then resumes on its background executor. Do not keep raw engine pointers
across frames or map changes.

SDK operations generally return values directly. An API failure can panic;
generated callback boundaries catch unwinding panics and log them. This does not
recover from native crashes or undo side effects. Keep `panic = "unwind"` in your
plugin profiles. Plugin code can be mostly safe Rust, but the host and engine use
unsafe code internally.

## License

GPL-3.0-only. See `LICENSE` in this package. Upstream notices remain in the sources.
