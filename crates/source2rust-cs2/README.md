# source2rust-cs2

Counter-Strike 2 SDK for [Source2Rust](https://github.com/Delfram99/source2rust).

Write native CS2 plugins with typed schema and event bindings, entity and player
APIs, commands, listeners, configuration, menus and shared plugin services.
This crate re-exports the common SDK, so one direct dependency is sufficient.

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
panic = "unwind"
```

In `src/lib.rs`:

```rust no_run
use source2rust_cs2::prelude::*;

plugin! {
    name: "My Plugin",
    version: env!("CARGO_PKG_VERSION"),
    author: "Plugin Author",
    description: "A minimal native plugin.",

    fn on_load() -> bool {
        info!("My Plugin loaded");
        true
    }

    fn on_unload() {}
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

- `schema::wrappers` and `players`: typed entities and player controllers.
- `events`, `listeners`, `commands`: callback registration and target selection.
- `entities`, `trace`, `nav_mesh`: engine operations and spatial queries.
- `console`, `translations`, `menu`, `custom_hud`: presentation and localization.
- `configs`, `gamedata`, `convars`: configuration and engine metadata.
- `timers`, `tasks`, `engine`: scheduling and game-thread callbacks.
- `admin`, `interfaces`: access checks and contracts between plugins.

Each module contains further API documentation and examples. Generated schema is
included in the package; users do not run the schema generator to build plugins.
Schema and events reflect a particular game snapshot, recorded in the generated
modules. A game update may require new bindings and server gamedata.

## Compatibility and execution

This is an experimental API. Use the SDK and server installation from the same
Source2Rust release; do not assume compatibility with other releases or game builds.
Supported targets are `x86_64-pc-windows-msvc` and `x86_64-unknown-linux-gnu`.
The current minimum supported Rust version is 1.99.1.

Host operations belong on the game thread, in plugin callbacks. Use `tasks::run`
for background I/O and `engine::next_frame` or `engine::next_world_update` to return
to the game thread before calling the engine. Do not keep raw engine pointers
across frames or map changes.

SDK operations generally return values directly. An API failure can panic;
generated callback boundaries catch unwinding panics and log them. This does not
recover from native crashes or undo side effects. Keep `panic = "unwind"` in your
plugin profiles. Plugin code can be mostly safe Rust, but the host and engine use
unsafe code internally.

## License

GPL-3.0-only. See `LICENSE` in this package. Upstream notices remain in the sources.
