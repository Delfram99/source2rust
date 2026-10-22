# Event generator

Generates typed Rust events from GameTracking-CS2's `core.gameevents`, `game.gameevents` and `mod.gameevents`.

```sh
cargo events
```

Output: `crates/source2rust-cs2/src/events/generated.rs`.

Use `--offline` for cached definitions or `--input <directory>` for local files. `--check` verifies generated output without changing it.
