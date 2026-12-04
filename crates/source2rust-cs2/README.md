# source2rust-cs2

Counter-Strike 2 SDK for [Source2Rust](https://github.com/Delfram99/source2rust).

Write native CS2 plugins with typed schema and event bindings, entity and player
APIs, commands, listeners, configuration, menus and shared plugin services.
This crate re-exports the common SDK, so one direct dependency is sufficient.

For native SDK operations outside the safe API, add the optional
[`source2rust-sys`](https://crates.io/crates/source2rust-sys) dependency. Its unsafe
bindings can be used alongside `prelude::*`.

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
source2rust-cs2 = "=0.0.1"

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
use source2rust_cs2::prelude::*;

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
fn ping(_player: Option<CCSPlayerController>, command: &CommandInfo) {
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

| Task | Modules |
| --- | --- |
| Browse classes and read or write typed entity fields | [`schema::wrappers`], [`schema`], [`players`] |
| Browse engine enums and their named values | [`schema::enums`] |
| Handle game events and engine lifecycle callbacks | `events`, `listeners` |
| Register commands, parse targets and check permissions | `commands`, `commands::targeting`, `admin` |
| Create entities and apply engine operations | `entities`, `builders`, `entity_keyvalues` |
| Handle entity outputs or protobuf messages | `entity_outputs`, `user_messages` |
| Hook entity inputs and weapon operations by entity or class | [`hooks`] |
| Work with geometry, collision and navigation | `math`, `trace`, `nav_mesh` |
| Send text and build player interfaces | `console`, `translations`, `menu`, `custom_hud` |
| Load settings and engine metadata | `configs`, `gamedata`, `convars`, `keyvalues` |
| Schedule work or return from a background task | `timers`, `tasks`, `engine` |
| Share a service between plugins | `interfaces` |
| Import the usual plugin types and macros | `prelude` |

Each module contains further API documentation and examples. Generated schema is
included in the package; users do not run the schema generator to build plugins.
Schema and events reflect a particular game snapshot, recorded in the generated
modules. A game update may require new bindings and server gamedata.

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
