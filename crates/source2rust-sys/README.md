# source2rust-sys

Optional unsafe access to s2sdk from Source2Rust plugins. Use it alongside
`source2rust_cs2::prelude::*`; the existing safe API needs no additional dependency.

The generated C++ adapters live in the optional `sdk` extension, using the engine's
native allocator. Building a plugin requires only Rust. The first `Sdk::connect()`
loads the extension through the stable `S2RSdkApi001` interface. Each operation
checks its own ABI on first use; later calls through that `Sdk` reuse its cached address.
Safe-only plugins do not load the extension. `cargo xtask build` packages it under
`addons/source2rust/extensions/` with its manifest. Keep the extension installed;
a missing or incompatible resolver makes `Sdk::connect()` fail. Keep an `Sdk` handle for repeated calls to reuse its cache.
The extension stays loaded until Source2Rust shuts down, after all plugins unload.

SDK revisions and unrelated declarations do not invalidate a plugin. An operation's
contract covers its C ABI, native argument/result storage and destruction traits, callback signatures and
referenced enum values. Missing or incompatible operations return
`CallError::Unavailable { operation, reason }` before entering C++ or writing outputs;
`Sdk::connect()` does not require every generated operation to be available.
Rebuild plugins that need those changed operations. `unsafe { sdk.check("IVEngineServer2_IsRecordingDemo") }`
can preflight a raw operation by name. Errors distinguish missing operations, incompatible
contracts and unavailable native services. Observer/listener initialization failures
are logged and do not disable unrelated SDK calls. Connections cache successful and
failed resolutions; reconnect after changing the installed extension.

This checks binary compatibility, not arbitrary semantic changes. Generated `const`
values remain compile-time SDK snapshots. Other source-compatible changes to ownership,
units or integer flag meanings require review and an explicit operation ABI revision.
Unsafe pointer casts and native object lifetime rules remain the caller's responsibility.

```toml
[dependencies]
source2rust-cs2 = "=0.0.1"
source2rust-sys = "=0.0.1"
```

Use `api` for typed native views, or import `source2rust_sys::prelude::*`.
The safe high-level API remains in `source2rust_cs2::prelude::*`.
For example, in a game-thread callback:

```rust no_run
use source2rust_sys::{Sdk, api::{EngineServer, PlayerSlot}};

unsafe fn player_status(slot: i32) -> Result<Option<(f32, bool)>, Box<dyn std::error::Error>> {
    let sdk = Sdk::connect()?;
    // The host and player remain live during these calls.
    unsafe {
        let server = EngineServer::get(&sdk)?;
        let slot = PlayerSlot::new(&sdk, slot)?;
        let recording = server.is_recording()?;
        let Some(net) = server.net_info(&slot)? else { return Ok(None) };
        Ok(Some((net.avg_latency()?, recording))) // Latency is in seconds, as in s2sdk.
    }
}
```

Methods use snake_case; overloads use descriptive argument-type suffixes instead
of hashes. Rustdoc includes the original C++ declaration, SDK names and searchable
aliases for raw operation names. Explicit adapter docs also name the SDK operation
they replace. Constructors take `&Sdk` because they invoke the checked C++ constructor.

`Object` and `ConstObject` are non-owning views; const views expose only const native
methods. Returned views borrow the connection and, for instance methods, the receiver.
Nullable native pointers return `Option`; required globals report `CallError::NullPointer`.
These bounds do not prevent the engine from destroying an object. Native calls remain
`unsafe`, including operations that retain pointers or callbacks beyond the call.

Constructors and record-returning methods produce `Owned` when the generator can
verify trivial destruction or resolve a nonthrowing in-place destructor. Its single
allocation stays pinned, and `Drop` runs the destructor before freeing storage.
Destructor availability is checked before construction. Reuse values in hot loops.
When destruction cannot be established, an `_into` method requires explicit output
storage and native cleanup. The host and all retained resources must outlive owned values.

Use generated `as_*` conversions for C++ base classes: pointer casts in Rust do not
adjust multiple-inheritance offsets. The full low-level API is available through
`sdk.raw()` and `raw::types`.

All SDK calls are unsafe. Follow each native operation's ownership contract, including game-thread
requirements, object lifetimes and network state notifications. Stop callbacks and
release owned resources before unloading. Raw registrations bypass the safe API's
automatic cleanup except the generated listener subscriptions and global ConVar adapter described below.

In the raw API, record values cross the boundary through pointers. Methods returning a record
construct it in caller-provided, aligned, uninitialized storage; keep nontrivial
objects pinned and invoke their native destructor before releasing that storage.
Generated types have no Rust `Drop`, `Copy`, `Send` or `Sync` implementation.
C++ exceptions are caught at the bridge and returned as `CallError::NativeException`; native
side effects before the exception are not rolled back.
Rust callbacks must not unwind across the FFI boundary. There is no exception
recovery for invalid pointers, access violations or engine assertions.

The configured surface and explicit exclusions are in `bindings.json` in the
repository. Generated coverage reports list supported and unsupported declarations.
This crate does not claim to expose every declaration in s2sdk yet.
The type count includes opaque argument and result types; their presence in `types`
does not imply that their constructors, methods or fields have bindings.
It currently covers server/client interfaces, networking, schema, entities,
ConVars, commands, files, resources, KeyValues3, math and selected container specializations. Private C++ members,
uninstantiated templates and declarations without a linked implementation require
additional work; `unsafe` cannot make an absent engine symbol callable.

Explicit adapters have the `source2rust_sdk_adapters_` prefix. They provide the
SDK's 11 schema type specializations, all 16 ConVar value types, vector predicates
with userdata, and text variants of printf-style methods. Format text in Rust;
percent signs are sent literally. `SetAs` retains the SDK restriction against
changing a ConVar from its change callback; defer the write to the next frame.
For raw storage, destroy `CUtlString` with its adapter destructor and `CCommand` with
`CCommand_destroy`. The ergonomic `Owned` wrapper handles this automatically.
`CKV3MemberName_FromText` borrows its text. Reference-counted `Release` methods
may delete their object: do not use them to free values constructed in Rust storage.

Vector callbacks are synchronous and borrow their arguments for that call only.
Generated `*_Subscribe` adapters implement native listener interfaces with Rust
function pointers and userdata. Store the returned `Subscription` in plugin state,
alongside the `Sdk` or on its own. Drop attempts cancellation. Explicit
`unsubscribe(&mut self)` retains the token on error and returns `Ok(false)` if already
removed. The host clears remaining registrations before finalizing the plugin.
After finalization, dropping the handle skips native cancellation.
A successful registration transfers userdata to its release callback; failure leaves
it with the caller. Release waits for active callbacks. Keep the native owner alive
until removal, catch Rust panics inside FFI callbacks, and register and drop subscriptions
in the owning plugin's game-thread context.
Dispatch enters the owning plugin context directly; the extension's plugin cleanup removes
registrations. Callbacks begin after registration succeeds.
Notifications replayed inside native registration are skipped; read existing objects
through SDK queries. Worker calls do not enter Rust. The configured interfaces are `IConVarListener` and
`INetworkMessageProcessingPreFilter`; the latter must be removed before its channel dies.

Virtual methods with scalar/pointer signatures also provide `<method>_function(scope)`:
the extension derives their vtable slots through KHook. These return the existing
`NativeFunction` with Pre/Post hooks, instance/vtable scope and automatic plugin cleanup.
Record arguments/results remain supported by ordinary generated calls, but are not
silently treated as scalar hook signatures. Complex hooks and worker-thread dispatch
are not provided by this API.

`network_observer_subscribe` observes calls to `CServerSideClientBase::SendNetMessage`
and `INetworkMessageProcessingPreFilter::FilterMessage` on any thread. Register on the
game thread with a live client; it watches all clients using that client's concrete
vtables, whose module must remain loaded until Metamod shuts down. Register other concrete client types
separately if needed. Observations describe calls, not confirmed delivery or acceptance.
They cannot modify or block traffic. Native hook installation is asynchronous.

Set `payload=false` for metadata only, and `message_id=-1` for all message IDs or a
specific ID to filter before serialization. Subscribers sharing concrete vtables use
one pair of hooks and one immutable snapshot per native call. The shared hooks remain
until extension shutdown; unloading a plugin removes its callbacks and queued data.

The extension copies the message name and optional protobuf wire payload before the native call
returns. Callbacks run in the owning plugin's game-thread context, with slot, user ID,
SteamID captured from that connection, message ID,
direction, buffer type (`BUF_DEFAULT` for incoming), monotonic timestamp in nanoseconds,
worker-thread origin and a cumulative dropped count. Callback pointers are borrowed
only for that invocation; copy any data you retain. The payload pointer may be null
when its length is zero. Slot numbers can be reused after
disconnect: use the captured user ID and SteamID instead of resolving identity from
the current slot occupant. These are engine snapshots, not persistent identifiers across
server restarts. The queue never retains client, channel or message pointers.

Choose limits of 1–65,536 events and 256 bytes–64 MiB of queued event data. Payloads
over 1 MiB, full queues, producer contention and serialization failures increment
`network_observer_dropped`; serialization happens outside queue locks and enqueue never waits for the consumer. At most 256 events
are delivered per frame. The generated `Subscription` unregisters on drop; plugin unload
also cancels forgotten subscriptions and discards pending events. Userdata release waits
for the current Rust callback, including self-unsubscription, and native hook state remains
alive until KHook finishes removal. These are passive diagnostics with bounded loss, not
a lossless packet capture facility.

Schema fields, bases, enums and type specializations expose native metadata through
generated accessors. Collection manipulators retain the SDK's action and pointer
contracts. `EntityClassMap`, `SerializerClassDict` and `NetworkVarOverrides` provide
typed container operations without reproducing their layouts in Rust; invalid indices
return `NativeException`. Borrowed element pointers expire on native mutation.
The registry, string-table interfaces and native message descriptors can be traversed
in Rust. Allocate messages through the engine and pair them with
`INetworkMessages::DeallocateNetMessageAbstract`, never a Rust allocator.
`IProtobufBinding::ToString` takes the complete `CNetMessage` pointer, not `AsProto()`.
`bf_read`/`bf_write` expose bitstream access and native message serialization. They
borrow caller-owned buffers; keep them aligned as required by the SDK and alive
until the reader/writer is finished.

Global ConVar callbacks use `ICvar_InstallGlobalChangeCallback` and
`ICvar_RemoveGlobalChangeCallback` adapters on the host's `g_pCVar`. A nonzero token
transfers userdata to the host; its release callback runs after removal or plugin
cleanup, after active invocations finish. A zero token or exception leaves ownership
with the caller. Registration and removal require the owning plugin's game-thread
context. The callback receives `(data, ref, slot, new_value, old_value, user_info)`;
all engine pointers are borrowed for that callback only.

`IFileSystem` and `IResourceSystem` are borrowed from `g_pFullFileSystem` and
`g_pResourceSystem`. Close file handles with `IFileSystem_Close`. Initialize search
handles with `FileFindHandle_Create` before `FindFirst`/`FindFirstEx` and close them
with `FindClose`. Release memory mappings with `IMemoryMappedFile_Release`. Destroy
owned resource manifests with `DestroyResourceManifest`; resources obtained from
a manifest remain borrowed. Never destroy engine interfaces in caller storage.

For raw KeyValues3, use pinned storage and call `KeyValues3_destroy` exactly once.
Its copy constructor copies the value; pointers to members, strings and array
items are borrowed and may become invalid after mutation or destruction.
`ToString` may return null for nonnumeric values without `KV3_TO_STRING_RETURN_NON_NUMERICS`.
`SetStringExternal` and `SetToBinaryBlobExternal` borrow their input. With
`free_mem=true`, a nonempty blob transfers ownership and must use the SDK allocator,
never a Rust allocation.
Buffer adapters construct and destroy `CBufferString` and `CUtlBuffer` with the
host allocator. `KeyValues_Delete` releases legacy KeyValues returned by the filesystem.

Manifest input names must survive `CreateResourceManifest`; callback code and
userdata must survive completion. Finish pending loads and remove registrations
before unloading a plugin. `QueueFrameUpdateCallback` is excluded because the SDK
provides no cancellation or drain operation. Variadic filesystem warning callbacks
also require a dedicated adapter and are listed as unsupported.

Enum values, selected object-like macros and constexpr values are in `types`:
for example `types::FCVAR_CHEAT`, `types::KV3_INVALID_MEMBER` and
`types::FILESYSTEM_INTERFACE_VERSION` (a `&CStr`). Values and platform integer
widths come from Clang. Native record constants such as `vec4_origin` and
`g_KV3Encoding_Text` use borrowed const getters on `Sdk`.

See the [plugin bindings guide](../../tools/generate-sdk/README.md#bindings-owned-by-a-plugin)
to generate a Rust crate and a native provider for additional S2SDK interfaces.
