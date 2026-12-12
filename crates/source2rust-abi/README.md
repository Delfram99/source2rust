# source2rust-abi

The C ABI shared by the Source2Rust host, plugins and native extensions.
This `no_std` crate defines the function tables, callback signatures and `#[repr(C)]`
types used to generate the C++ header with `cbindgen`.

For CS2 plugins, add [`source2rust-cs2`](https://crates.io/crates/source2rust-cs2).
The SDK selects the ABI crate and exports `rs_plugin_entry` through `plugin!`.

## Compatibility

Before calling `on_load`, the core checks that `RSPluginApi` has the expected size
and that its revision falls within `MIN_PLUGIN_API_VERSION..=API_VERSION`.
Plugins request interfaces using their own SDK revision. To support multiple
server releases, build with the oldest SDK that provides the APIs you need.

| Host change | Update in `src/constants.rs` |
| --- | --- |
| Append functions to a service table, preserving existing slots and behavior | Increment `API_VERSION`. |
| Remove, reserve, reorder or repurpose a slot, change a signature or break existing behavior | Increment `API_VERSION` and set `MIN_PLUGIN_API_VERSION` to the new revision. |
| Change Rust helpers or implementation details while preserving the ABI and behavior | Keep both revisions. |

Keep `version` and `struct_size` first in `RSPluginApi`. A lifecycle table layout
change requires a new minimum revision. Native extensions use a separate
`EXTENSION_ABI_VERSION`.

## Lifetimes

- `on_load` borrows the host table for the call. The SDK copies it for use until `on_finalize`.
- Even after a failed load, the core calls `on_unload`, releases plugin resources,
  calls `on_finalize` and closes the library.
- Callbacks must never unwind across the C ABI.

## Native extensions

Export `rs_extension_entry(EXTENSION_ABI_VERSION)` and return an `RSExtensionApi`
with the matching size and version. Install `example.json` in
`addons/source2rust/extensions/` with `win64/example.dll` or `linuxsteamrt64/example.so`
under the same directory.

```json
{"name":"example","interfaces":["ExampleApi.1"],"dependencies":[]}
```

The host reads manifests at startup. The first request loads the provider and
its dependencies. They stay loaded until shutdown.

- Roll back registrations if `on_load` fails. Return interface tables valid until `on_unload`.
- Register plugin-owned resources during plugin calls. Release them in `clear_plugin(owner)`.
- Report outstanding calls in `is_busy`. Stop callbacks and join threads in `on_unload`.

To package a workspace `cdylib` with `cargo xtask build`, declare the manifest
relative to the crate directory in `Cargo.toml`.

```toml
[package.metadata.source2rust-extension]
manifest = "extension.json"
```

For a build script that writes the manifest to `OUT_DIR`, use `generated-manifest`
in place of `manifest`.
