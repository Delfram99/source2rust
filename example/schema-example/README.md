# Schema Example

A small CS2 plugin that greets each player in green when they connect. After spawning, type `!sethealth 10` in chat or `rs_sethealth 10` in the client console to set your health to 10 HP. The command accepts a positive whole number and updates the caller's pawn through the generated `set_health` schema accessor. [Plugin source](src/lib.rs)

## Run it

From the repository root, build for the server's platform.

```sh
cargo build --locked --release -p schema-example
```

Copy `target/release/libschema_example.so` (Linux) or `target/release/schema_example.dll` (Windows) into `game/csgo/addons/source2rust/plugins/`. Load the plugin before joining to see both handlers in action.
