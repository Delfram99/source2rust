# Source2Rust

[![cargo-source2rust on crates.io](https://img.shields.io/crates/v/cargo-source2rust.svg?label=cargo-source2rust)](https://crates.io/crates/cargo-source2rust)
[![source2rust-cs2 on crates.io](https://img.shields.io/crates/v/source2rust-cs2.svg?label=source2rust-cs2)](https://crates.io/crates/source2rust-cs2)
[![source2rust-sys on crates.io](https://img.shields.io/crates/v/source2rust-sys.svg?label=source2rust-sys)](https://crates.io/crates/source2rust-sys)
[![Latest server release](https://img.shields.io/github/v/release/Delfram99/source2rust?label=server)](https://github.com/Delfram99/source2rust/releases/latest)

Source2Rust is an **experimental** [Metamod:Source](https://github.com/alliedmodders/metamod-source) plugin for writing Source 2 server plugins mostly in "safe" Rust.

The plugin API was designed exclusively for Rust, with a focus on ease of use. You can turn a function into a command or event handler with a single attribute, access entity properties through typed methods, and reload plugins without restarting the server. With the default `panic = "unwind"` setting, the SDK catches and logs panics in plugin callbacks so the server can keep running.

When you need lower-level access, [`source2rust-sys`](crates/source2rust-sys/README.md#example-plugin) lets you call selected S2SDK methods directly from the same plugin.

Plugins compile to native libraries and run directly in the server process without an embedded virtual machine or garbage collector.

LLM tools were used during development, and the code they generated was reviewed and revised.

On both Windows and Linux, I combined automated unit and integration tests with extensive in-game testing on dedicated CS2 servers. Even so, some bugs may have slipped through.

Currently supports **Counter-Strike 2** on Linux x64 and Windows x64.

[Download the server package](https://github.com/Delfram99/source2rust/releases) - [Install and write your first plugin](crates/source2rust-cs2/README.md) - [CS2 SDK on crates.io](https://crates.io/crates/source2rust-cs2)

## Create a plugin

Scaffold a CS2 plugin project with [`cargo-source2rust`](crates/cargo-source2rust/).

```sh
cargo install cargo-source2rust
cargo source2rust new my-plugin
cd my-plugin
cargo build --release
```

## Example plugin

**src/lib.rs**

```rust
use source2rust_cs2::prelude::*;

plugin! {
    name: "Round Recap",
    version: env!("CARGO_PKG_VERSION"),
    author: "Example",
    description: "Share round stats in chat and announce the MVP.",

    fn on_load(hot_reload: bool) -> bool { // Optional
        register_command!("rs_stats", "Share your round stats with everyone in chat", stats);
        register_event!(RoundMvpEvent, on_round_mvp);

        info!("Round Recap loaded (hot_reload={hot_reload})");
        true
    }

    fn on_unload(hot_reload: bool) { // Optional
        info!("Round Recap unloaded (hot_reload={hot_reload})");
    }
}

// #[console_command("rs_stats", "Share your round stats with everyone in chat")]
fn stats(player: CCSPlayerController, _command: &CommandInfo) {
    announce_stats("Round stats", &player);
}

// #[game_event_handler]
fn on_round_mvp(event: RoundMvpEvent, _info: GameEventInfo<'_>) {
    if let Some(mvp) = event.userid {
        announce_stats("Round MVP", &mvp);
    }
}

fn announce_stats(title: &str, player: &CCSPlayerController) {
    let stats = player.action_tracking_services();
    if !stats.is_valid() {
        return;
    }

    let name = player.player_name();
    let kills = stats.num_round_kills();
    let headshots = stats.num_round_kills_headshots();
    let damage = stats.total_round_damage_dealt();

    console::print_to_chat_all(format!(
        "{{green}}{title}{{default}} - {name} | Kills: {kills} | Headshots: {headshots} | Damage: {damage:.0}"
    ));
}
```

<details>
<summary><strong>Build and install Round Recap</strong></summary>

[Install Source2Rust on the server](crates/source2rust-cs2/README.md#1-install-source2rust-on-the-server) and [`cargo-source2rust`](#create-a-plugin) on your development machine.

```sh
cargo source2rust new round-recap
cd round-recap
```

1. Replace the contents of `src/lib.rs` with the Rust code above.
2. Run `cargo build --release` on the same platform as the server.
3. Copy `libround_recap.so` (Linux) or `round_recap.dll` (Windows) from `target/release/` to `game/csgo/addons/source2rust/plugins/`.
4. Start the server, join a team and try `!stats` in chat or `rs_stats` in the client console.

</details>

### More examples

- [Schema Example](example/schema-example/) greets players in chat and uses a typed schema setter to change the caller's health with `!sethealth <hp>`.
- [Multi Addon Manager](example/multi-addon-manager/) combines the CS2 SDK with Sys to download and mount Workshop addons.

## Why (A)I built this

I first thought about writing server plugins in Rust back in the CS:GO days, but getting it all working would have taken more time than I could spare. With today's tools and resources, it finally felt practical to give it a try.

I originally built this for a CS2 project of my own. There are already plenty of good frameworks out there, and I never set out to replace any of them. I just wanted a simple way to write native plugins with Cargo and the Rust crates I already use.

It turned out better than I expected, so I figured I'd share it in case someone else finds it useful. This is something I work on in my spare time, so updates and fixes may take a while.

## Architecture

The Rust core and the C++ engine layer communicate through a thin, versioned C ABI. The `source2rust-abi` crate defines the shared `#[repr(C)]` structs and `extern "C"` function pointers. At build time, `cbindgen` generates the C++ header from these definitions.

The `plugin!` macro exports `rs_plugin_entry()`, which returns the plugin's lifecycle table (`RSPluginApi`). The core checks the API revision and table size before passing the host API (`RSHostApi`) to `on_load`. The plugin requests interfaces by name using the API revision it was built against.

For example, when a plugin calls `engine::get_current_map()`, C++ returns a pointer to the null-terminated map name (`const char*`). The SDK copies the name into an owned Rust `String`. For `OnMapStart`, C++ passes the name as a `const char*` argument. The Rust handler borrows it as `&str` for the duration of the callback.

### CS2 SDK and native bindings

For CS2 plugins, add [`source2rust-cs2`](https://crates.io/crates/source2rust-cs2). It includes the shared SDK, macros and typed CS2 bindings.

For lower-level access, add [`source2rust-sys`](https://crates.io/crates/source2rust-sys) alongside it. Its bindings cover a subset of S2SDK, including the entity system, schema, networking and filesystem interfaces. It also exposes selected Steamworks APIs for game servers and Steam Workshop.

The core loads the bundled `sdk-cs2` extension only when a plugin first requests one of its interfaces.

I haven't settled on a final design for the native bindings yet. I'm wondering whether it would make sense to split `sdk-cs2` into smaller extensions so the server could load just the ones its plugins need.

## Features

[Rust API reference](https://docs.rs/source2rust-cs2) - [Benchmarks](BENCHMARKS.md)

### Commands, permissions and ConVars

- [x] **Console commands** - register commands for the server console, connected clients, or both. Inspect arguments and reply to the caller in the channel they used.
- [x] **Chat commands** - configure visible and silent prefixes. With the defaults, `!map` and `/map` invoke a registered `rs_map` command.
- [x] **Command hooks** - intercept a command before execution to allow or block it, or observe it after execution. Register and remove handlers at runtime.
- [x] **Player targeting** - select by partial name, exact name, user ID, Steam ID, or selectors such as `@me`, `@aim`, `@ct`, `@alive`, and `@bots`. Check immunity and report ambiguous matches.
- [x] **Admin permissions** - based on [SourceMod's admin system](https://github.com/alliedmodders/sourcemod). Bind identities to admin records, assign flags, inherit group permissions, override access to individual commands, and set immunity for groups or players.
- [x] **Admin activity** - kick or ban players, report admin actions, and control which recipients can see the acting admin's name.
- [x] **Server ConVars** - create, find, read, and set boolean, integer, float, string, and vector variables. Set numeric bounds and flags, and subscribe to value changes.
- [x] **Client ConVars** - query a client's setting or send one or more replicated values to a specific client.

### Server state, events and listeners

- [x] **Maps and server state** - read the map name and Workshop ID, validate or reload a map, execute server commands, and inspect server addresses, capacity, and pause state.
- [x] **Game clock and match state** - read game time, tick count, tick interval, and frame time. Access game rules, team managers, scores, player counts, and rounds played, or end a round with a reason and delay.
- [x] **Typed game events** - the SDK snapshot defines 273 event types, including `PlayerDeathEvent`, `PlayerSpawnEvent`, and `RoundStartEvent`. Use `#[game_event_handler]` to select an event by its Rust type. [Event types](https://docs.rs/source2rust-cs2/latest/source2rust_cs2/events/index.html)
- [x] **Event editing and delivery** - read and write live scalar fields and entity handles in a pre-hook, suppress a broadcast, or observe an event after dispatch. Create events and fire them globally or to one client.
- [x] **Engine listeners** - register typed callbacks for 52 engine notifications, including server startup, activation, hibernation, map start and end, Steam API activation, and admin cache rebuilds. [Listener catalogue and signatures](https://docs.rs/source2rust-cs2/latest/source2rust_cs2/listeners/index.html#listener-catalog)
- [x] **Connection lifecycle** - accept or reject a connection, observe Steam authentication, and handle entry into the server, activation, settings changes, and disconnects.
- [x] **Frame and input callbacks** - run code on a game frame, before a world update, or after a pawn's think step. Observe button transitions or inspect and edit incoming movement commands.

### Players, weapons and damage

- [x] **Player identity** - enumerate connected players, look them up by slot, and read their user ID, Steam ID, language, authentication state, and bot status.
- [x] **Controllers and pawns** - resolve the current pawn, switch teams, respawn or teleport a player, set view angles, and find the entity under the crosshair.
- [x] **Inventory** - give named items, equip or switch weapons, drop or remove a weapon, and strip a player's inventory.
- [x] **Weapon rules** - inspect weapon type, category, and gear slot. Hook item acquisition, weapon eligibility, or equipping a weapon.
- [x] **Damage** - apply damage with an attacker, inflictor, type, flags, force, and impact position. Inspect, change, or block damage before processing and observe the result afterward.
- [x] **Voice** - observe voice activity, set player voice flags, and override whether a particular listener can hear a particular speaker.
- [x] **Connection statistics** - read incoming and outgoing packet loss, choke, traffic, and packet rates, plus latency, connection duration, and timeout information.

### Entities, schema and the game world

- [x] **Entity lifetime** - enumerate live entities, find them by class or name, convert between indices and serial handles, spawn with KV3 keyvalues, and remove entities.
- [x] **Entity properties** - teleport entities and change their model, owner, ground entity, gravity, movement type, or collision group.
- [x] **Entity I/O** - send or queue named inputs with a caller, activator, and value. Hook inputs by entity or class, and filter output hooks by class and output name, including wildcards.
- [x] **Entity listeners** - observe creation, spawning, deletion, parent changes, and the start, continuation, or end of contact between entities.
- [x] **Typed schema** - navigate from controllers to pawns and nested objects, read or set supported fields, and use named engine enum values. Setters notify the engine when a networked field changes.
- [x] **Dynamic schema and collections** - look up fields at runtime, inspect class and enum metadata, and read or edit supported arrays and vectors. Checked `try_*` accessors return errors to the plugin.
- [x] **Vectors and angles** - calculate distances, dot and cross products, normalize directions, interpolate positions, and convert between directions and view angles.
- [x] **Collision queries** - cast rays, sweep hulls with collision masks, query point contents, and test overlap against an entity. Inspect hit entities, hitboxes, positions, and surface normals.
- [x] **Navigation mesh** - enumerate nav areas, find the nearest area, inspect bounds and slope, and test whether a point or box lies within an area.

### Resources, effects and player interfaces

- [x] **Resource loading** - precache a resource, check its precache state, and add resources while the engine builds the game session manifest.
- [x] **Sound** - emit or stop sounds on an entity, choose recipients, and set volume, pitch, and delay.
- [x] **Particles** - attach an effect to an entity by attachment name or index and choose which players receive it.
- [x] **Player messages** - print to one player or broadcast to all, using chat, console, or the center of the screen. Format chat with color tags and center messages with HTML.
- [x] **Menus** - build paginated center-screen menus with selectable or disabled items, keyboard navigation, and back and close callbacks.
- [x] **Panorama HUD** - display a compiled layout, set CSS classes and dialog variables globally or per player, capture a player's input, and handle button clicks. Clients need the layout and its assets.
- [x] **Translations** - broadcasts and command replies use each player's automatically detected CS2 language (`cl_language`). Core phrases are available in all 29 CS2 interface languages. Phrase catalogs support numbered placeholders and fall back to the server language, then English, for missing translations.

### Network messages and visibility

- [x] **Protobuf messages** - create user messages by name or ID. Read and write scalar and repeated fields, including strings, vectors, angles, and colors.
- [x] **Recipient filters** - send a message to selected players, edit the recipient set, and choose reliable delivery.
- [x] **Message hooks** - observe outgoing messages or edit and block them before dispatch. Receive client-to-server user message notifications.
- [x] **Direct sends and signon** - intercept a send to an individual connection and inspect its destination during signon. Disconnect by connection handle before a player controller exists. [Direct-send example](https://docs.rs/source2rust-cs2/latest/source2rust_cs2/user_messages/index.html#direct-sends-to-one-client)
- [x] **Entity visibility** - inspect or edit the outgoing set of entities for each client in `OnCheckTransmit`.

### Scheduling, configuration and plugin services

- [x] **Game-time timers** - schedule one-shot or repeating callbacks, cancel by handle, or stop a timer on map change. Pauses and map loading do not consume its delay.
- [x] **Frame and tick scheduling** - queue work for the next frame, the next world update, or a specific tick. Async tasks can await these operations to access the engine on the game thread.
- [x] **Background tasks** - run async or blocking work through the plugin's Tokio executor. Await or cancel a task, sleep independently of game time, or set a timeout.
- [x] **Plugin settings** - declare typed defaults with `#[plugin_config]`, load JSON, JSONC, or KV1 files, create missing settings from an example or defaults, reload them, and save changes atomically.
- [x] **Native KeyValues** - traverse, edit, or copy KV1 trees. Construct KV3 entity spawn parameters with typed values, entity handles, and transforms.
- [x] **Logging** - write info, warning, and error messages to the configured logs or a named plugin log. Observe logged admin actions and filter game log lines.
- [x] **Plugin registration** - declare metadata, load and unload callbacks, dependencies, and an optional localized chat prefix with `plugin!`.
- [x] **Callback cleanup** - the SDK catches and logs unwinding Rust panics at callback boundaries. On unload it releases registered handlers and timers, cancels pending async work, and waits for running blocking tasks.
- [x] **Reloading** - list, load, unload, or reload a plugin from the server console. Enable file-change reloads during development. The core loads a private copy of each library so the installed file can be replaced.
- [x] **Failed reloads** - the core validates replacement libraries before swapping them. If a replacement fails during plugin startup, the core attempts to load the previous binary again.
- [x] **Shared plugin APIs** - publish or consume a versioned Rust interface with `#[plugin_interface]`. Declare required providers in `plugin!` to keep them loaded, or look up optional services as needed.

### Gamedata, native calls and Sys

- [x] **Gamedata** - load platform-specific offsets, signatures, library names, and keys from JSONC or KV gamedata. Resolve exported symbols or scan for byte patterns with wildcards.
- [x] **Native calls and hooks** - prepare calls by address or virtual method and register pre- or post-hooks. Supported signatures accept scalar and pointer arguments and results.
- [x] **Bundled Sys bindings** - connect to the on-demand `sdk-cs2` extension from `source2rust-sys`. Use typed views or raw bindings for supported S2SDK operations, including engine interfaces, network string tables, and protocol messages. [Sys API reference](https://docs.rs/source2rust-sys)

## Building

- Rust 1.100.1 via rustup.
- Windows x64: MSVC Build Tools with C++20 support and Windows SDK.
- Linux x64: GCC 12+ or Clang with C++20 support and libstdc++ development files.

Build on Windows or Linux:

```sh
git clone --recurse-submodules https://github.com/Delfram99/source2rust.git
cd source2rust
cargo xtask build --release
```

For a debug build, run `cargo xtask build` without `--release`.

Both builds write the installable server files to `build/package/cs2/addons/` in the repository.

To build the Rust API reference locally, run `cargo doc-sdk` and open `target/docs-api/doc/source2rust_cs2/index.html`.

## Contributing

If you have an idea for making plugins easier to write, I'd love to hear it. Feel free to open an issue, or send a pull request if you have a fix or improvement to share.

## Credits

Parts of this project are based on code from [CS2Fixes](https://github.com/Source2ZE/CS2Fixes). Thanks to Source2ZE and its contributors for their work.

Parts of the event system and schema generator are based on [CounterStrikeSharp](https://github.com/roflmuffin/CounterStrikeSharp). The schema generator also uses work from [demofile-net](https://github.com/saul/demofile-net).

Thanks also to the contributors behind Metamod:Source, SourceMod, and the other projects listed in the [Third-Party Notices](THIRD_PARTY_NOTICES.md).

## License

Copyright (c) 2026 Delfram99. Licensed under [GPL-3.0-only](LICENSE).
Third-party components retain their original licenses. See [Third-Party Notices](THIRD_PARTY_NOTICES.md) for details.
