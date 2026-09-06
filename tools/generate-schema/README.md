# Schema generator

Generates Rust schema descriptions from [GameTracking-CS2](https://github.com/SteamTracking/GameTracking-CS2/tree/master/DumpSource2/schemas).

```sh
cargo schema
```

Requires Rust and Git. Downloads or updates the dump in `build/GameTracking-CS2`.
Output: `crates/source2rust_sdk/src/schema/generated`.

- `--offline` uses the cached dump without updating it.
- `--input <path/to/DumpSource2/schemas>` reads a local dump from the full schemas directory.
- `--output <directory>` changes the output directory.
- `--check` verifies generated files without rewriting them.

See [NOTICE.md](NOTICE.md) for upstream sources and licenses.
