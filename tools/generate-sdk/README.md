# S2SDK bindings generator

`cargo sdk` generates Rust bindings and their native C++ adapters from S2SDK headers.
`bindings.json` selects `"game": "cs2"` (the default and currently supported game).
The native provider uses the matching Cargo feature; conflicting native compiler
settings are rejected. Provider interfaces and native ABI checks are game-specific.
Run it from the Source2Rust checkout with submodules initialized, the pinned Rust
toolchain (including `rustfmt`), libclang and a C++20 compiler (GCC 12+, Clang or MSVC). Set `LIBCLANG_PATH`
if libclang is outside its default search path. When running the generator binary
from another directory, `--root <checkout>` selects the workspace and its `rustfmt.toml`.

## Update the bundled bindings

Run these commands on **Windows x64 and Linux x64** (WSL works) after updating
`external/s2sdk` or editing the [binding configuration](../../crates/source2rust-sys/bindings.json).

```sh
cargo sdk
cargo sdk --check
cargo test -p generate-sdk -p source2rust-sys
```

`--check` verifies the generated files without rewriting them. If generation
reports a breaking change, review the affected declarations before rerunning
with `--accept-breaking`. Commit the generated Rust, C++ and
[coverage reports](../../crates/source2rust-sys/coverage) for both platforms.
After an SDK update, rebuild and deploy the host and native providers together.

Rust field accessors omit `m_` and recognized type prefixes: `m_flFraction` becomes
`fraction` / `set_fraction`. Name conflicts keep the original accessor names.
Raw names, C++ doc aliases and ABI contracts stay unchanged.
Named enums expose grouped constants such as `api::hit_group::HEAD`, keeping their
native integer types. Use `ergonomic.enum_modules` to resolve ambiguous module names.

## Bindings owned by a plugin

1. Create a library crate named `acme-bindings` in your plugin's `bindings/`
   directory. In its `Cargo.toml`, put `path = "generated/src/lib.rs"` under `[lib]`
   and depend on the same `source2rust-host` version and source as your plugin.
2. Select the SDK declarations in `bindings/bindings.json`. Use a unique extension ID.

   ```json
   {
     "game": "cs2",
     "extension": "acme-steam",
     "headers": ["steam/steam_gameserver.h"],
     "types": ["ISteamGameServer"],
     "functions": ["SteamGameServer"],
     "sdk_libraries": { "windows": ["steam_api64.lib"], "linux": ["libsteam_api.so"] }
   }
   ```

   `sdk_libraries` is optional. List files in linker order, relative to S2SDK's
   `lib/public/win64/` or `lib/linux64/`. For a non-inline, non-virtual function
   supplied by a library, also list its qualified name in `linked`.
   To name an overload, map its exact C++ declaration from the coverage report to
   a Rust method name in `ergonomic.method_names`. A trailing `*` matches a prefix
   that must identify exactly one operation on each target.
   `typed_virtual_hooks: true` generates native `hook_*` adapters for supported
   virtual methods; `steam_callbacks: true` adds subscriptions/call results for
   selected Steam callback structs. Coverage lists unsupported signatures.

3. From the Source2Rust checkout, generate the bindings and build the provider
   on each platform you support.

   ```sh
   cargo sdk --plugin ../my-plugin/bindings --build
   cargo sdk --plugin ../my-plugin/bindings --check
   ```

4. Add `acme-bindings = { path = "bindings" }` to the plugin's dependencies and
   commit `bindings/generated/`. Copy the contents of
   `bindings/target/package/<platform>/extensions/` into the server's
   `addons/source2rust/extensions/`, keeping the directory structure.
   Restart Source2Rust to discover the manifest. The first
   `acme_bindings::Sdk::connect()` loads the provider.
