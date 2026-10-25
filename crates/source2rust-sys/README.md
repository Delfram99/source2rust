# source2rust-sys

Optional unsafe access to s2sdk from Source2Rust plugins. Use it alongside
`source2rust_cs2::prelude::*`; the existing safe API needs no additional dependency.

The generated C++ adapters run inside the host, using its SDK and native allocator.
Building a plugin requires only Rust. `Sdk::connect()` checks the exact binding
contract and reports an incompatible or older host before any native call.

```toml
[dependencies]
source2rust-cs2 = "=0.0.1"
source2rust-sys = "=0.0.1"
```

For example, read the engine's native server interface in a game-thread callback:

```rust no_run
use source2rust_sys::Sdk;

fn server_capacity() -> Result<Option<i32>, Box<dyn std::error::Error>> {
    let sdk = Sdk::connect()?;
    // The host is live throughout this callback. These engine objects are borrowed.
    unsafe {
        let service = sdk.g_pNetworkServerService_get()?;
        if service.is_null() { return Ok(None); }
        let server = sdk.INetworkServerService_GetIGameServer(service)?;
        if server.is_null() { return Ok(None); }
        let interface = sdk.CNetworkGameServerBase_as_INetworkGameServer(server)?;
        Ok(Some(sdk.INetworkGameServer_GetMaxClients(interface)?))
    }
}
```

Use the generated `*_as_*` conversions for C++ base classes: a pointer cast in
Rust does not adjust multiple-inheritance offsets. Fields use `*_get`/`*_set`
accessors; overloads have a signature suffix. C++ record types live in `types`.

All SDK calls are unsafe. Pointers are borrowed unless the operation explicitly
constructs an object. Follow the original C++ contract, including game-thread
requirements, object lifetimes and network state notifications. Stop callbacks and
release owned resources before unloading. Raw registrations bypass the safe API's
automatic cleanup except the global ConVar subscription adapter described below.

Record values cross the boundary through pointers. Methods returning a record
construct it in caller-provided, aligned, uninitialized storage; keep nontrivial
objects pinned and invoke their native destructor before releasing that storage.
Generated types have no Rust `Drop`, `Copy`, `Send` or `Sync` implementation.
C++ exceptions are caught at the bridge and returned as `NativeException`; native
side effects before the exception are not rolled back.
Rust callbacks must not unwind across the FFI boundary. There is no exception
recovery for invalid pointers, access violations or engine assertions.

The configured surface and explicit exclusions are in `bindings.json` in the
repository. Generated coverage reports list supported and unsupported declarations.
This crate does not claim to expose every declaration in s2sdk yet.
The type count includes opaque argument and result types; their presence in `types`
does not imply that their constructors, methods or fields have bindings.
It currently covers server/client interfaces, networking, schema, entities,
ConVars, commands, math and selected container specializations. Private C++ members,
uninstantiated templates and declarations without a linked implementation require
additional work; `unsafe` cannot make an absent engine symbol callable.

Explicit adapters have the `source2rust_sdk_adapters_` prefix. They provide the
SDK's 11 schema type specializations, all 16 ConVar value types, vector predicates
with userdata, and text variants of printf-style methods. Format text in Rust;
percent signs are sent literally. `SetAs` retains the SDK restriction against
changing a ConVar from its change callback; defer the write to the next frame.
Destroy owned `CUtlString` values with its adapter destructor and `CCommand` with `CCommand_destroy`.
`CKV3MemberName_FromText` borrows its text. Reference-counted `Release` methods
may delete their object: do not use them to free values constructed in Rust storage.

Vector callbacks are synchronous and borrow their arguments for that call only.
Global ConVar callbacks use `ICvar_InstallGlobalChangeCallback` and
`ICvar_RemoveGlobalChangeCallback` adapters on the host's `g_pCVar`. A nonzero token
transfers userdata to the host; its release callback runs after removal or plugin
cleanup, after active invocations finish. A zero token or exception leaves ownership
with the caller. Registration and removal require the owning plugin's game-thread
context. The callback receives `(data, ref, slot, new_value, old_value, user_info)`;
all engine pointers are borrowed for that callback only.

Within the configured surface, the 12 unsupported declarations are two deleted constructors, seven without a linked
implementation, two persistent serializer registrations without an unregister API,
and one variadic schema method whose argument protocol is absent from the SDK.
Their exact names and reasons remain in the coverage reports.

See the repository's `tools/generate-sdk/README.md` to extend or regenerate bindings.
