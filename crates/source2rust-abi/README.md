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

Plugin lifecycle runs `on_load(host, hot_reload)`, then `on_unload(hot_reload)`
even after a failed load. The host releases owned resources before calling
`on_finalize` to invalidate the plugin's host tables, then closes the library.
The `plugin!` macro supplies these ABI callbacks.

## Native extensions

Native extensions export `s2r_extension_entry(EXTENSION_ABI_VERSION)` and return
an `S2RExtensionApi` with matching size and version. Install `name.json` under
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

Extensions may request the host's `S2RNativeEngineApi001` for borrowed engine
globals and the SDK ABI fingerprint, or `S2RNativeConVarApi001` for plugin-owned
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

Experimental; use the same release as your Source2Rust server and SDK.
Minimum Rust version: 1.99.1. Supported plugin targets: Windows x64 MSVC and Linux x64.

## License

GPL-3.0-only. See the included `LICENSE`. Original upstream notices are preserved.
