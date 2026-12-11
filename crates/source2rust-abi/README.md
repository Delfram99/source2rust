# source2rust-abi

C-compatible contracts between the native host and Rust plugins.

This is a support crate for [Source2Rust](https://github.com/Delfram99/source2rust).
Plugin authors should depend on `source2rust-cs2` (CS2) or `source2rust-sdk`
(shared services) rather than adding this crate directly.

Contains version constants, function tables, callback signatures and `repr(C)`
value types. This library is `no_std`; its build script generates a C++ header
using the bundled `cbindgen.toml`, without requiring game SDK submodules.

These contracts are versioned with Source2Rust. Raw pointers and callback lifetimes
are governed by the host API; the C layout alone does not make a call safe.

The `plugin!` macro exports `rs_plugin_entry()`, which returns a pointer to the
plugin's `RSPluginApi` table. The core validates its header before calling
`on_load(host, hot_reload)`. The host pointer is borrowed for this call only.
The SDK copies the table so it can use its callbacks until `on_finalize`.

The core calls `on_unload(hot_reload)` even after a failed load. It then releases
owned resources, calls `on_finalize` and closes the library.

## Native extensions

Native extensions export `rs_extension_entry(EXTENSION_ABI_VERSION)` and return
an `RSExtensionApi` with matching size and version. Install `name.json` under
`addons/source2rust/extensions/` and its library as `win64/name.dll` or
`linuxsteamrt64/name.so` beneath that directory:

```json
{"name":"example","interfaces":["ExampleApi.1"],"dependencies":[]}
```

Manifests are discovered at host startup without loading libraries. A plugin's
interface request loads its provider and dependencies once. Unknown interfaces,
conflicting providers, missing dependencies, cycles and incompatible ABIs are
rejected. Invalid manifests and conflicting interfaces do not disable unrelated
extensions. Extensions stay loaded until host shutdown; hot reload applies to plugins.

`on_load` receives a borrowed host table and must roll back its own work on failure.
`get_interface` returns tables valid until `on_unload`. `is_busy` must report any
native call or callback that prevents unloading. `clear_plugin(owner)` releases
extension-owned resources before the plugin's host resources and library are released. Lifecycle
callbacks run without an active plugin; create plugin-owned host registrations
only from calls made by that plugin. At shutdown, extensions stop callbacks and
join their threads in `on_unload`, in reverse dependency order after all plugins.
No callback may unwind across the C ABI.

Extensions may request the host's `RSNativeEngineApi001` for borrowed engine
globals and the SDK ABI fingerprint, or `RSNativeConVarApi001` for plugin-owned
raw ConVar subscriptions. These services are independent of any extension.
An extension that does not use native engine types needs neither service.

To bundle a workspace `cdylib` with `cargo xtask build`, add this Cargo metadata:

```toml
[package.metadata.source2rust-extension]
manifest = "extension.json"
```

The path is relative to that crate. For generated manifests, use
`generated-manifest = "extension.json"` instead and write the file into `OUT_DIR`
from its build script. `xtask` discovers these crates and packages their actual
Cargo library artifacts. No loader or packager changes are needed. Independently
built DLL/SO extensions can also be installed with their manifest directly.

## Compatibility

`RSPluginApi.version` identifies the SDK's API revision. The core accepts revisions
from `MIN_PLUGIN_API_VERSION` through `API_VERSION`, inclusive. The plugin sees the
server's actual revision in `RSHostApi.version` and requests each interface using
its own SDK revision. To support several server releases, build with the oldest
SDK that provides the functions you need.

| Change to the host | Version to update |
| --- | --- |
| Add a function at the end of a service table, preserving all existing slots and their behavior | Increment `API_VERSION`. Older plugins can still use the original prefix. |
| Remove, reorder or repurpose a slot, change a signature, replace a function with `reserved`, or break its behavior | Increment `API_VERSION` and set `MIN_PLUGIN_API_VERSION` to that revision. The loader rejects older plugins before `on_load`. |
| Change a Rust helper or an internal implementation while preserving the native ABI and behavior | Keep both numbers. |

Set both version bounds in `src/constants.rs`. The loader requires an exact size
match for `RSPluginApi`. Keep its `version` and `struct_size` fields first and
raise the minimum revision if the lifecycle table layout changes.

The native extension lifecycle uses its own `EXTENSION_ABI_VERSION`.
Supported plugin targets are Windows x64 MSVC and Linux x64.
Minimum Rust version is 1.100.1.

## License

GPL-3.0-only. See the included `LICENSE`. Original upstream notices are preserved.
