# S2SDK bindings generator

`cargo sdk` generates Rust bindings and their native C++ adapters from S2SDK headers.
`bindings.json` selects `"game": "cs2"` (the default and currently supported game).
The native provider uses the matching Cargo feature; conflicting native compiler
settings are rejected. Provider interfaces and native ABI checks are game-specific.
Run it from the Source2Rust checkout with submodules initialized, the pinned Rust
toolchain (including `rustfmt`), libclang 23 and a C++20 compiler (GCC 12+, Clang or MSVC). Set `LIBCLANG_PATH`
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
with `--accept-breaking`. For both platforms, commit the
[Rust bindings](../../crates/source2rust-sys/src/generated),
[native tables](../../extensions/sdk-cs2/native/generated) and
[coverage reports](../../crates/source2rust-sys/coverage).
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
2. Select the SDK declarations in `bindings/bindings.json`.

   ```json
   {
     "game": "cs2",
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

3. Add `acme-bindings = { path = "bindings" }` to the plugin's dependencies.
   From the Source2Rust checkout, build once on each platform you ship.

   ```sh
   cargo sdk --plugin ../my-plugin --build
   cargo sdk --plugin ../my-plugin --check
   ```

4. Ship the contents of `my-plugin/target/package/<platform>/plugins/`, including
   `_bindings/` when present. Server owners extract this into `addons/source2rust/plugins/`.
   Keep this staging folder exclusive to one plugin. A successful build removes
   old gameplay libraries and superseded providers from it.
   Exact matches in bundled Sys use the installed `sdk-cs2` provider. Custom
   native libraries live under `_bindings/<platform>/`. Their identity depends
   on the generated native code, SDK, ABI and link inputs, so independent authors
   building the same native implementation share a single loaded provider.
   Explicit custom libraries, C++ aliases or service requirements select a custom
   build. A mixed selection ships together as one provider.

Keep `bindings/generated/` in the plugin repository. Passing the bindings crate
itself to `--plugin` is also supported for authors publishing a reusable crate.
In that mode `--build` stages only the native library if one is needed.
