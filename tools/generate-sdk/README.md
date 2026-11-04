# s2sdk bindings generator

`cargo sdk` generates `source2rust-sys` Rust bindings and matching C ABI adapters
compiled into `source2rust-sys-extension`. Plugins do not link another SDK or native allocator.
The existing host API version and safe SDK remain unchanged.

## Regenerate

Install libclang and a native C++ toolchain and initialize the SDK submodules.
In WSL, keep `CARGO_TARGET_DIR` on the Linux filesystem for native dependencies.
Run on Windows x64 and Linux x64 (WSL also works):

```text
cargo sdk
cargo sdk --check
```

Set `LIBCLANG_PATH` if libclang is outside its normal search path. Its version must
support the installed standard library; Windows MSVC 14.44 was checked with LLVM 21,
Linux with LLVM 14. The host platform, MSVC include paths and Clang resource headers
are detected automatically. `--target`, `--compile-commands` and repeated
`--clang-arg` options remain available for custom toolchains.

The generator prepares a fresh compilation database through the extension build script,
without compiling C++ or requiring existing bindings to be current. It
uses the shared native build configuration, rejects modified SDK files and
validates generated C++ before writing output. `--check` verifies committed output
without rewriting it. Unchanged generated files keep their timestamps.

Each target has four Rust modules under `src/generated/<platform>/`. Start with
`api.rs` for typed methods, `raw.rs` for pointer-based calls and `types.rs` for
native types and constants. `operations.rs` contains the resolver's ABI keys.
Generation formats the Rust code with the workspace's pinned `rustfmt`.

To update the pinned SDK:

```text
git -C external/s2sdk fetch origin cs2
git -C external/s2sdk checkout --detach origin/cs2
cargo sdk
```

Generation prints added, removed and changed declarations. Changes to supported
declarations, public signatures, type layouts or constants, and new unsupported
declarations stop generation before outputs are written. Review them, then use
`cargo sdk --accept-breaking` if intended.
SDK renames and signature changes may require changes in plugins using the raw API.
Regenerate on both platforms, run the checks below and smoke-test the server.
The extension build verifies hashes of SDK headers, adapter headers, safety exclusions and binding configuration.
After `protoc`, it checks the generated headers used by these bindings before compiling C++.
Keep both platforms' Rust, C++ and coverage files together in the same change.
Rebuild the extension after regeneration. If SDK or generated protobuf headers change,
rebuild the host and all native SDK providers together.
Rust plugins keep working when their used operations retain compatible contracts.
Only consumers of removed or incompatible operations need rebuilding.

## Extend

### Bindings owned by a plugin

Create a bindings crate alongside the plugin. Give it a unique extension ID and
select declarations from the pinned S2SDK. For example, `bindings/bindings.json`:

```json
{
  "extension": "acme-server-config",
  "headers": ["engine2/isource2serverconfig.h"],
  "types": ["ISource2ServerConfig"],
  "constants": ["INTERFACEVERSION_SERVERCONFIG"]
}
```

In `bindings/Cargo.toml`, point the library at the generated source:

```toml
[package]
name = "acme-bindings"
version = "0.1.0"
edition = "2024"

[lib]
path = "generated/src/lib.rs"

[dependencies]
source2rust-host.workspace = true
```

Use the same `source2rust-host` dependency as the plugin, including its source
and revision. The example inherits it from the plugin workspace. Add
`acme-bindings = { path = "bindings" }` to the plugin's dependencies.

From a Source2Rust checkout with its submodules, run this on each target platform:

```text
cargo sdk --plugin /path/to/my-plugin/bindings --build
cargo sdk --plugin /path/to/my-plugin/bindings --check
```

Commit `bindings/generated/` with the bindings crate. Its coverage reports form
the baseline for future ABI checks. Plugin builds use the generated Rust sources
through ordinary Cargo. Copy the **contents** of
`bindings/target/package/<platform>/extensions/` into the server's
`addons/source2rust/extensions/`, preserving the platform subdirectory. Restart
Source2Rust to discover the manifest. The first `acme_bindings::Sdk::connect()`
loads the named provider. Other plugins can use the same bindings crate and provider.

```rust
use acme_bindings::{Sdk, api::Source2ServerConfig, types::INTERFACEVERSION_SERVERCONFIG};
use source2rust_cs2::engine::{Factory, InterfaceMatch};

// Called on the plugin's game thread while the server interface is live.
fn network_version() -> Result<i32, Box<dyn std::error::Error>> {
    let sdk = Sdk::connect()?;
    let factory = Factory::server()?;
    unsafe {
        let pointer = factory.query(INTERFACEVERSION_SERVERCONFIG, InterfaceMatch::Exact)?
            .ok_or("server config interface unavailable")?;
        let config = Source2ServerConfig::from_raw(&sdk, pointer.cast().as_ptr())
            .ok_or("null server config")?;
        Ok(config.network_version()?)
    }
}
```

Use a stable extension ID across releases. Rebuild the native provider against the
server's Source2Rust/S2SDK checkout when SDK headers or generated protobuf headers change. `coverage/<target>.json`
inside `generated/` lists the supported operations and reasons for omissions.
Plugin bindings use the same operation IDs, compatibility review, unsafe calls,
and listener cleanup as the bundled SDK. Engine-owned objects must outlive use.
Run `cargo test -p generate-sdk --test plugin_bindings -- --ignored` to exercise
generation, native packaging, the downstream Cargo build and the ABI review gate.

### Configure the generated surface

The generator emits two Rust surfaces over the same operation contracts: `sdk.raw()`
retains native pointers and ABI names, while `api` provides typed views, snake_case
methods and named overloads. Native methods remain unsafe. `ergonomic_api` in each
coverage report records the source API separately from binary operation IDs.
Changing a Rust name never changes the native operation contract.

Use `ergonomic.type_names` and `ergonomic.method_names` in `bindings.json` for
intentional public names. Ambiguous or overly long names stop generation and require
an explicit name; the ergonomic API does not append hashes to resolve collisions.
Type selectors can end in `*` to cover platform differences in template default
arguments. Each type must match at most one selector, and names must remain unique.
The generator checks native destruction traits before emitting `Owned` results;
`ergonomic.destructors` selects reviewed in-place destructor adapters where needed.
Never configure `delete`, `Release`, or an allocator-specific deallocator as an
in-place destructor. Unknown names and incompatible destructor signatures are rejected.

Edit `crates/source2rust-sys/bindings.json`:

- `headers`: SDK includes.
- `types`: qualified public class names; public bases are traversed automatically.
- `type_headers`: discover public record definitions in selected included headers.
  Private nested types and uninstantiated templates are not selected.
- `aliases`: names for concrete class-template specializations with type parameters.
- `collections`: named `vector`, `map` or `dict` specializations, including `decltype`
  of SDK fields. Generate checked indexing, traversal and native mutations using the
  SDK implementation; the caller still owns synchronization and engine invariants.
- `callbacks`: listener interface plus native `owner`, `register` and `unregister`
  methods. Generate the C++ implementation and Rust subscriptions without handwritten
  C++. Record/reference arguments cross as borrowed pointers; unsupported consuming
  parameters and record/reference results are rejected. Callback mappings participate
  in the subscription's ABI contract. Choose distinct methods that borrow the
  listener. Removal must succeed without throwing and finish any worker access to
  the listener before returning. Keep the native owner alive until removal.
- `subscriptions`: pairs an existing native registration with its cancellation
  operation. The native implementation must enforce plugin ownership, defer
  userdata release during dispatch and clean up outstanding tokens on plugin unload.
- `virtual_hooks`: emit compiler-derived virtual slots and typed `NativeFunction`
  builders for signatures supported by the host. It does not expand the host ABI.
- `functions` and `globals`: qualified free functions (all overloads) and variables.
- `enum_headers`: included headers whose public named and anonymous enum values
  are collected, even when no method uses that enum.
- `constants`: qualified scalar constants or object-like macros; a trailing `*`
  selects a name prefix. Clang evaluates integer, bool, f32/f64 and narrow string
  values. Strings become `&CStr`; interior NULs, function-like macros and unsupported
  expressions are rejected. Use `globals` for native record constants.
- `linked`: out-of-line functions whose implementations are linked into the host.
- `exclude`: declarations intentionally omitted, with an explanation. For global
  variables, a qualified name selects one variable. A bare name matches across namespaces.
- `unsafe_allow`: exact declarations from coverage to enable despite a shared safety
  exclusion. For example, `["IResourceSystem::QueueFrameUpdateCallback void (const ResourceSystemQueuedCallback_t &)"]`
  enables that overload. Keep the callback and its data alive until its final invocation
  returns, including during unload. Local `exclude` rules still apply.
- `adapters`: unsupported declarations mapped to concrete C ABI-compatible functions
  in `source2rust-sys/native/adapters.hpp`; each target must generate successfully.
- `requirements`: native services required by an operation. A missing service disables
  that operation; it does not prevent the extension from loading.
- `unavailable`: specific explanations for declarations that cannot be implemented
  against the pinned SDK.

Inline and virtual methods, constructors, destructors, public fields, enum values,
base conversions and compatible function pointers are generated. Record values
are passed through pointers, preserving native construction and destruction.
Configured types with owned results also get their accessible, nontrivial implicit
destructor. Private, deleted and deliberately excluded destructors stay unavailable.
Never hand-reproduce a vtable or C++ member-pointer representation in Rust.

Read `coverage/<platform>.json` after generation. Unsupported declarations are
reported with a reason, not silently treated as usable. Templates with non-type
parameters, function templates, variadics and unavailable symbols
need concrete specializations or dedicated adapters. Adding `linked` does not
supply an implementation: linking and a server load must still pass.
Public fields containing private types use `decltype` and opaque storage without
exposing the private declarations. Coverage marks explicit adapters as `adapted`,
including which functions replace the original declaration.

The stable `S2RSdkApi001` interface resolves individual operations by SHA-256 IDs.
An ID covers the target, native call signature, storage size and alignment of
argument/result types, destruction traits of constructed values, structural callback
mappings and referenced enum values. Generated C++ formatting is excluded.
Method/field receivers and base conversions use opaque identity; storage sizes remain
required for value results and ordinary pointer arguments, which can point into
caller-owned storage. It excludes
SDK revision, whole headers, table indices and Rust overload names. Added or removed
unrelated operations therefore do not change existing IDs. Opaque record internals
are interpreted by current C++; their methods are not included in the storage contract.
The report records IDs in `operation_contracts`; `contract` is a generation digest
for diagnostics, not a connection requirement. The host and extension still check
matching SDK headers from the manifest's include directories, including the
protobuf runtime, as well as the C++ headers produced by `protoc`. Rebuild and
deploy the host and native providers together when this fingerprint changes.

The v1 operation ID format is frozen at `56745174`. Plugins built with an older
experimental Sys need one rebuild. The digest is SHA-256 of the compact UTF-8
JSON tuple in `emit::contracts`, including its field order and null values.
`tests/operation-contracts-v1.json` pins reference IDs for both target triples.
Keep these vectors independent of regeneration, including `--accept-breaking`.

Free functions and global accessors use absolute C++ names in v1 descriptors
(`::Read`, `::demo::Read`). Earlier unqualified IDs could refer to different
symbols and are retired. Rebuild plugins that call those operations. Array
parameters use the pointer type from the C++ function prototype. Array fields
and references to arrays retain their bounds.

For incompatible ownership or behavior changes that retain the same signature,
increment `abi_revisions` for the affected generated operation name in `bindings.json`:

```json
"abi_revisions": { "SomeType_SomeMethod": 1 }
```

Keep that revision in subsequent generations. Unknown names are rejected. Changes to
constants still require review: Rust constants are inlined, so no resolver can infer
which integer flags a compiled plugin used. Mark affected operation contracts when
an old value would become unsafe or acquire a different meaning. `unsafe` code that
bypasses generated operations is outside this compatibility check.

## Verify

```text
cargo test -p generate-sdk -p source2rust-host -p source2rust-sys
cargo clippy -p generate-sdk -p source2rust-host -p source2rust-sys --all-targets -- -D warnings
cargo doc -p source2rust-sys --no-deps
cargo build --release -p source2rust -p source2rust-sys-extension
```

On Linux, `cargo test -p generate-sdk --test protobuf_abi -- --ignored` checks that
rebuilding a provider after a protobuf enum changes requires fresh bindings.

The generator test compiles and runs a C++ shared library with generated Rust
bindings. It exercises overloads, templates, multiple inheritance, native object
lifetimes, fields, callbacks and exception containment. It builds a Rust client DLL/SO
once and runs the same host and client against an updated C++ library, verifying compatible additions and
rejection of changed storage, enums, callbacks, removed operations and explicit ABI revisions.
It also verifies destruction-trait changes, stable opaque-receiver contracts,
formatting independence, missing-service diagnostics, lazy resolution caching and
explicit cancellation retries. Run it on both platforms.
Changes to the configured engine surface additionally need a real server smoke test.

## Server lifecycle regression protocol

Keep fixture plugins outside this repository. Record the game build (`version`),
Metamod build (`meta version`), SDK commit, host/extension commits, OS and complete
server log with each run. An operation hash validates the bridge, not the engine
binary: test the actual supported game/SDK/Metamod combination after updates.

For a fixture, use a generated ConVar listener, a generated network prefilter with
explicit cancellation, and network observers with full payload, metadata-only and
message-ID filtering. Every callback and release must record its thread, owner,
token and an increasing count; catch panics at each Rust FFI entry point.
Have one callback cancel itself and another create a host timer, so cleanup tests
both reentrancy and the active plugin context.

1. Start an isolated dedicated server with five bots and run normal SDK operations.
   All configured operations succeed. A deliberately unavailable service rejects
   its operations while unrelated ones still work.
2. Run simultaneous incoming/outgoing traffic from four native producer threads
   using a live retained client and immutable valid messages. Use several observers
   on the same vtables. Full-payload observers receive identical copied bytes;
   metadata-only observers receive no payload; filters receive only the requested
   ID. Every Rust callback runs on the game thread with the original connection IDs.
3. Use event limits of one and normal capacity, and a byte limit smaller than a
   payload. Overflow increments dropped counts. Metadata-only subscribers still
   receive a large message rejected by payload subscribers. No unbounded queue growth.
4. Cancel a subscription explicitly, retry cancellation, and cancel inside a callback.
   Release runs exactly once, after that callback returns. Registration failure does
   not take ownership of userdata. Cancel native prefilters before channel shutdown.
5. While producers continue, reload/unload the observer plugin repeatedly, including
   immediate unload/load. No old callback runs after unload; release runs once per
   successful registration. Stop and join producer threads before their owner dies.
6. Disconnect clients, reuse slots and change maps with queued observations. Retained
   events keep captured identities; no callback dereferences a destroyed client.
7. Stop producers, unload Source2Rust through Metamod, verify the SDK-extension mapping
   is actually gone (Linux `/proc/<pid>/maps`; Windows module enumeration), then load
   it again and rerun generated listeners and observers. Do not count a successful
   loader-close alone as proof of unmapping. Finally stop the server; require exit 0.

Retain commands, callback/release counts, mapping checks and assertions as the test
report. A skipped real-unmapping check must be reported separately from a passing
plugin-reload test. Engine owner lifetimes remain unsafe contracts; generic polling
or a queued hook is not proof that an engine object is still alive.

The lifecycle rules follow the [Rust FFI guidance](https://doc.rust-lang.org/nomicon/ffi.html)
and its [warning against relying on Drop for safety](https://doc.rust-lang.org/nomicon/leaking.html).
The bounded main-thread delivery pattern also appears in
[Node-API thread-safe functions](https://nodejs.org/api/n-api.html#asynchronous-thread-safe-function-calls);
it is a design reference, not a dependency or copied implementation.
