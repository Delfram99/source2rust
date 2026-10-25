# s2sdk bindings generator

`cargo sdk` generates `source2rust-sys` Rust bindings and matching C ABI adapters
compiled into the native host. Plugins do not link another SDK or native allocator.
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

The generator prepares a fresh compilation database through the host build script,
without compiling the host's C++ or requiring existing bindings to be current. It
uses the host's include paths and definitions, rejects modified SDK files and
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
Older reports without a public API snapshot also require this review once.
SDK renames and signature changes may require changes in plugins using the raw API.
Regenerate on both platforms, run the checks below and smoke-test the server.
Each native build verifies hashes of SDK headers, adapter headers and binding configuration.
Keep both platforms' Rust, C++ and coverage files together in the same change.
Rebuild the host and plugins using `source2rust-sys` together when their contract
changes. Safe-only plugins do not depend on this raw binding fingerprint.

## Extend

Edit `crates/source2rust-sys/bindings.json`:

- `headers`: SDK includes.
- `types`: qualified public class names; public bases are traversed automatically.
- `aliases`: names for concrete class-template specializations with type parameters.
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

The interface fingerprint covers the target, SDK inputs, adapter headers and generated contract.
Different fingerprints fail `Sdk::connect()` before table access. It checks the
plugin/host binding match, not compatibility of the SDK with a new game update.

## Verify

```text
cargo test -p generate-sdk -p source2rust-host -p source2rust-sys
cargo clippy -p generate-sdk -p source2rust-host -p source2rust-sys --all-targets -- -D warnings
cargo doc -p source2rust-sys --no-deps
cargo build --release -p source2rust
```

The generator test compiles and runs a C++ shared library with generated Rust
bindings. It exercises overloads, templates, multiple inheritance, native object
lifetimes, fields, callbacks and exception containment. Run it on both platforms.
Changes to the configured engine surface additionally need a real server smoke test.
