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

## Credits

Parts of this project are based on code from [CS2Fixes](https://github.com/Source2ZE/CS2Fixes). Thanks to Source2ZE and its contributors for their work.

Parts of the event system and schema generator are based on [CounterStrikeSharp](https://github.com/roflmuffin/CounterStrikeSharp). The schema generator also uses work from [demofile-net](https://github.com/saul/demofile-net).

## License

Copyright (c) 2026 Delfram99. Licensed under [GPL-3.0-only](LICENSE).
Third-party components retain their own licenses; see [Third-Party Notices](THIRD_PARTY_NOTICES.md).
