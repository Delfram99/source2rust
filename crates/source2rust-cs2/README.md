# source2rust-cs2

Write Counter-Strike 2 server plugins in Rust with typed game events, players, entities and schema access.
Install [Source2Rust](https://github.com/Delfram99/source2rust/releases) on the **server** and add
[`source2rust-cs2`](https://crates.io/crates/source2rust-cs2) to your **plugin**.
This crate includes the shared SDK, macros and generated CS2 bindings.

## 1. Install Source2Rust on the server

Start with a CS2 dedicated server on Linux x64 or Windows x64. Stop it before changing the server files.

1. If needed, download [Metamod:Source 2.0](https://github.com/alliedmodders/metamod-source/releases)
   (build 2.0.0.1481 or newer) for the server platform. Extract its `addons` folder into `game/csgo/`.
2. In `game/csgo/gameinfo.gi`, put `Game csgo/addons/metamod` first under
   `FileSystem` > `SearchPaths` if it is missing. Keep the existing entries below it.
   [Metamod installation guide](https://wiki.alliedmods.net/Installing_Metamod:Source#Source_2)
3. Open [Source2Rust releases](https://github.com/Delfram99/source2rust/releases) and download the
   matching archive under **Assets**. The GitHub source archives do not contain server binaries.

   | Server | Release asset |
   | --- | --- |
   | Linux x64 | `source2rust-<version>-git<build>-linux.tar.gz` |
   | Windows x64 | `source2rust-<version>-git<build>-windows.zip` |

4. Extract the entire archive into `game/csgo/`, merging the `addons` folders.
   Check for `game/csgo/addons/metamod/source2rust.vdf` and `game/csgo/addons/source2rust/`.
5. Start the server, run `meta list` in the **server console** and check that Source2Rust is loaded.

The first start creates `game/csgo/addons/source2rust/configs/core.jsonc` with the default settings.

On Linux, if the temporary directory is mounted with `noexec`, Source2Rust creates private
plugin copies next to `source2rust.so`. If that directory is read-only, set `TMPDIR` to a
writable directory on a filesystem that allows execution before starting the server.

## 2. Create a plugin

[Schema Example](https://github.com/Delfram99/source2rust/tree/main/example/schema-example)
greets players when they connect and adds a `!sethealth <hp>` chat command.
The command uses the generated `set_health` setter to change the caller's health.

On your development machine, install [Rust](https://rustup.rs/) 1.100.1 or newer
and a linker for your platform (GCC on Linux or MSVC Build Tools on Windows).
Cargo downloads the SDK and generated bindings.

```sh
cargo new --lib schema-example
cd schema-example
```

Replace `Cargo.toml` with the following manifest. For a server build such as `0.1.0.134`,
use SDK version `0.1.0`. The fourth number identifies the server build.

```toml
[package]
name = "schema-example"
version = "0.1.0"
edition = "2024"
rust-version = "1.100.1"
authors = ["Your Name"]
description = "A CS2 plugin example using typed player schema fields"
publish = false

[lib]
crate-type = ["cdylib"]

[dependencies]
source2rust-cs2 = "=0.1.0"
```

Replace `src/lib.rs` with the following code.

```rust no_run
use source2rust_cs2::prelude::*;

plugin! {
    name: "Schema Example",
    version: env!("CARGO_PKG_VERSION"),
    author: env!("CARGO_PKG_AUTHORS"),
    description: env!("CARGO_PKG_DESCRIPTION"),
}

#[game_event_handler]
fn on_player_connect_full(event: PlayerConnectFullEvent) {
    if let Some(player) = event.userid {
        console::print_to_chat(&player, "{green}Welcome to the server!{default}");
    }
}

#[console_command("rs_sethealth", "Set your current health")]
fn set_health(player: CCSPlayerController, command: &CommandInfo) {
    let args = command.arguments();
    if args.count() != 1 {
        return command.reply("Usage: !sethealth <hp>");
    }

    let Some(health) = args.get_i32(0).filter(|&hp| hp > 0) else {
        return command.reply("Enter a positive whole number of HP.");
    };

    let pawn = player.player_pawn();
    if !player.pawn_is_alive() || !pawn.is_valid() {
        return command.reply("Spawn before using this command.");
    }

    pawn.set_health(health);
    command.reply(format!("Health set to {health} HP."));
}
```

## 3. Build, load and test

Run `cargo build --release` in `schema-example/` on the same platform as the server.
On Linux, build with a glibc version no newer than the server's. We build the Linux
release on Debian 11 (glibc 2.31).

If `rustc --version` shows an older toolchain, run `rustup toolchain install 1.100.1`
and use `cargo +1.100.1 build --release` for this plugin.

Copy the library below into `game/csgo/addons/source2rust/plugins/` on the server.

| Build platform | Library | Server console command |
| --- | --- | --- |
| Linux x64 (GNU) | `target/release/libschema_example.so` | `rs plugins load libschema_example.so` |
| Windows x64 (MSVC) | `target/release/schema_example.dll` | `rs plugins load schema_example.dll` |

Run the matching load command on a running server. Plugins also load automatically at startup.
Once the load completes, run `rs plugins list` and check that **Schema Example** is marked `loaded`.

1. Join the server. You should see **Welcome to the server!** in green in chat.
2. After spawning, type `!sethealth 10` in chat or `rs_sethealth 10` in the **client console**.
3. Check that your HUD shows 10 HP and the command replies **Health set to 10 HP.**

After rebuilding, replace the library and run `rs plugins reload <ID>` in the server console
using the ID from `rs plugins list`.

## Next steps

- Browse the [CS2 API](https://docs.rs/source2rust-cs2) or see the [example plugins](https://github.com/Delfram99/source2rust/tree/main/example).
- Use `tasks::run` for background work and `engine::next_frame_async` to access the engine on the game thread.
  Keep Cargo's default `panic = "unwind"` so the SDK can catch panics in callbacks.
- For lower-level engine calls, add [`source2rust-sys`](https://crates.io/crates/source2rust-sys).
  The release includes the `sdk-cs2` extension. It loads on the first interface request.
- To support older servers, choose the oldest SDK with the APIs you need.
  Check [plugin compatibility](https://github.com/Delfram99/source2rust/blob/main/crates/source2rust-abi/README.md#compatibility)
  and keep the server binaries and gamedata from the same release.
