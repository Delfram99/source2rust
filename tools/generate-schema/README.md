# Schema generator

Generates Rust schema descriptions and typed wrappers from [GameTracking-CS2](https://github.com/SteamTracking/GameTracking-CS2/tree/master/DumpSource2/schemas).

```sh
cargo schema
```

Requires Rust and Git. Downloads or updates the dump in `build/GameTracking-CS2`.
Output: `crates/source2rust-cs2/src/schema/generated`.

`classes` contains field descriptions, `wrappers` contains inherited accessors, and `enums` contains typed enum values and descriptions.
Supports numbers, booleans, strings, math types, handles, objects, arrays and collections. Field offsets are resolved by the game.
Accessors have `try_*` variants that return `Result`; ordinary accessors panic on errors, which plugin callbacks catch and log.

- `--offline` uses the cached dump without updating it.
- `--input <path/to/DumpSource2/schemas>` reads a local dump from the full schemas directory.
- `--output <directory>` changes the output directory.
- `--check` verifies generated files without rewriting them.

See [NOTICE.md](NOTICE.md) for upstream sources and licenses.
