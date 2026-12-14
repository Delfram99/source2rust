# source2rust-cs2

Rust SDK for Counter-Strike 2 server plugins with typed game events, players, entities and schema access.

## 1. Install Source2Rust on the server

Stop your CS2 dedicated server before installation.

1. If needed, download [Metamod:Source 2.0](https://github.com/alliedmodders/metamod-source/releases)
   (build 2.0.0.1481 or newer) for the server platform. Extract its `addons` folder into `game/csgo/`.
2. In `game/csgo/gameinfo.gi`, put `Game csgo/addons/metamod` first under
   `FileSystem` > `SearchPaths` if it is missing. Keep the existing entries below it.
   [Metamod installation guide](https://wiki.alliedmods.net/Installing_Metamod:Source#Source_2)
3. Download the archive for your server from [Source2Rust releases](https://github.com/Delfram99/source2rust/releases) under **Assets**.

   | Server | Release asset |
   | --- | --- |
   | Linux x64 | `source2rust-<version>-git<build>-linux.tar.gz` |
   | Windows x64 | `source2rust-<version>-git<build>-windows.zip` |

4. Extract the archive into `game/csgo/`, merging the `addons` folders.
5. Start the server and run `meta list` in the server console to verify that Source2Rust loaded.

## 2. Create a plugin

Use [Rust](https://rustup.rs/) 1.100.1 or newer and [`cargo-source2rust`](https://crates.io/crates/cargo-source2rust).

```sh
cargo install cargo-source2rust
cargo source2rust new schema-example
cd schema-example
```

[Build the starter project](#3-build-load-and-test) or replace `src/lib.rs` with this
[example](https://github.com/Delfram99/source2rust/tree/main/example/schema-example) to add `!sethealth <hp>`.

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

Build for the server's operating system. On Linux, use a glibc version no newer than the server's.

```sh
cargo build --release
```

Copy the library into `game/csgo/addons/source2rust/plugins/` on the server.

| Build platform | Library | Server console command |
| --- | --- | --- |
| Linux x64 (GNU) | `target/release/libschema_example.so` | `rs plugins load libschema_example.so` |
| Windows x64 (MSVC) | `target/release/schema_example.dll` | `rs plugins load schema_example.dll` |

Start the server or run the load command above. Check `rs plugins list` for the plugin ID.
After replacing the library, run `rs plugins reload <ID>`.

To test the example, spawn and type `!sethealth 10` in chat. Your HUD should show 10 HP.

[CS2 API](https://docs.rs/source2rust-cs2) - [Example plugins](https://github.com/Delfram99/source2rust/tree/main/example) - [Native bindings](https://crates.io/crates/source2rust-sys)
