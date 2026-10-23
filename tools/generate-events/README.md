# Event generator

Generates typed Rust events from GameTracking-CS2's `core.gameevents`, `game.gameevents` and `mod.gameevents`.

```sh
cargo events
```

Output: `crates/source2rust-cs2/src/events/generated.rs`.

Use `--offline` for cached definitions or `--input <directory>` for local files. `--check` verifies generated output without changing it.

## Generated documentation

Each event has a typed handler example and field documentation. The parser retains
event descriptions and trailing field comments, then merges extensions in the same
`core`, `game`, `mod` order as field types. A type change drops an older description
unless the overriding definition supplies a new one.

The documentation distinguishes numeric payloads, resolved controllers and pawns,
optional entity references, and borrowed pointers. Missing descriptions remain
explicitly unspecified; the generator does not infer units or enum values from a
field name. A small set of clarifications in `src/docs.rs` adapts known engine
terminology to the Rust API. Examples are checked by `cargo test --doc -p source2rust-cs2`.

Descriptions come from Valve's event definitions, distributed through
[GameTracking-CS2](https://github.com/SteamTracking/GameTracking-CS2):

- [core.gameevents](https://github.com/SteamTracking/GameTracking-CS2/blob/master/game/core/pak01_dir/resource/core.gameevents)
- [game.gameevents](https://github.com/SteamTracking/GameTracking-CS2/blob/master/game/csgo/pak01_dir/resource/game.gameevents)
- [mod.gameevents](https://github.com/SteamTracking/GameTracking-CS2/blob/master/game/csgo/pak01_dir/resource/mod.gameevents)

Source event definitions and descriptions are copyright Valve, L.L.C.; their notices
remain in the cached source files. The generated Rust header retains attribution.
Some definitions describe client-side or legacy features and do not imply that a
dedicated CS2 server emits the event.
