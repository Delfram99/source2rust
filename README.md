# Source2Rust

An experimental [Metamod:Source](https://github.com/alliedmodders/metamod-source) plugin for playing around with Rust in Source 2 games.

If you want to write full-fledged plugins in Rust, use [Plugify](https://plugify.net/languages/rust/first-plugin).

## Status

This project is still in an early experimental stage. There are no useful server features, so there's nothing to use.

## Requirements

[Metamod:Source](https://github.com/alliedmodders/metamod-source/releases) 2.0.0.1481+.
Supports CS2.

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

## Repository layout

- `crates/` contains the server core, Metamod module and Rust libraries used by plugins. The `source2rust-sys` crate provides native bindings and Steamworks services.
- `extensions/` contains the bundled native extensions. The Rust entry point, C++ implementation and generated native tables for `sdk-cs2` live in `extensions/sdk-cs2/`.
- `tools/generate-sdk/` generates the Rust bindings in `crates/source2rust-sys/` and the matching C++ tables in `extensions/sdk-cs2/native/generated/`.

For a new bundled extension, add its `cdylib` crate at `extensions/<name>/` to
the workspace. Under `[package.metadata.source2rust-extension]`, set `manifest`
to a file in the crate or `generated-manifest` to one produced in `OUT_DIR`.
The build names the installed JSON file and library after the extension manifest's `name`.

## Credits

Parts of this project are based on code from [CS2Fixes](https://github.com/Source2ZE/CS2Fixes). Thanks to Source2ZE and its contributors for their work.

Parts of the event system and schema generator are based on [CounterStrikeSharp](https://github.com/roflmuffin/CounterStrikeSharp). The schema generator also uses work from [demofile-net](https://github.com/saul/demofile-net).

## License

Copyright (c) 2026 Delfram99. Licensed under [GPL-3.0-only](LICENSE).
Third-party components retain their own licenses; see [Third-Party Notices](THIRD_PARTY_NOTICES.md).
