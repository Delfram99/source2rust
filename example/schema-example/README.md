# Schema Example

This [`source2rust-cs2`](https://crates.io/crates/source2rust-cs2) example greets players on connection and updates the caller's health through the generated `set_health` schema accessor. [Plugin source](src/lib.rs)

## Run it

[Install Source2Rust](../../crates/source2rust-cs2/README.md) and build for the server's platform from the repository root.

```sh
cargo build --locked --release -p schema-example
```

Copy `target/release/libschema_example.so` (Linux) or `target/release/schema_example.dll` (Windows) into `game/csgo/addons/source2rust/plugins/`. Load the plugin before joining. After spawning, type `!sethealth 10` in chat or `rs_sethealth 10` in the client console to set your health to 10 HP.

## License

Copyright (C) 2026 Delfram99. Licensed under [GPL-3.0-only](LICENSE).
