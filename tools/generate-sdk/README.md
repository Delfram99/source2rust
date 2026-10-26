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
The extension build verifies hashes of SDK headers, adapter headers and binding configuration.
Keep both platforms' Rust, C++ and coverage files together in the same change.
Rebuild the extension after regeneration and the host when SDK headers change.
Rust plugins keep working when their used operations retain compatible contracts.
Only consumers of removed or incompatible operations need rebuilding.

## Extend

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
  in the subscription's ABI contract.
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
- `exclude`: declarations intentionally omitted, with an explanation.
- `adapters`: unsupported declarations mapped to concrete C ABI-compatible functions
  in `source2rust-sys/native/adapters.hpp`; each target must generate successfully.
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
An ID covers the target, native call signature, generated adapter, storage size and
alignment of argument/result types, callbacks and referenced enum values. It excludes
SDK revision, whole headers, table indices and Rust overload names. Added or removed
unrelated operations therefore do not change existing IDs. Opaque record internals
are interpreted by current C++; their methods are not included in the storage contract.
The report records IDs in `operation_contracts`; `contract` is a generation digest
for diagnostics, not a connection requirement. The host and extension still check
matching SDK headers because both execute native SDK code.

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

The generator test compiles and runs a C++ shared library with generated Rust
bindings. It exercises overloads, templates, multiple inheritance, native object
lifetimes, fields, callbacks and exception containment. It also runs the same compiled
Rust executable against an updated C++ library, verifying compatible additions and
rejection of changed storage, enums, callbacks, removed operations and explicit ABI revisions.
Run it on both platforms.
Changes to the configured engine surface additionally need a real server smoke test.
