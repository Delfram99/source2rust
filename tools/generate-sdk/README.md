# s2sdk bindings generator

`cargo sdk` generates `source2rust-sys` Rust bindings and matching C ABI adapters
compiled into the native host. Plugins do not link another SDK or native allocator.
The existing host API version and safe SDK remain unchanged.

## Regenerate

Install libclang and a native C++ toolchain, initialize the SDK submodules, then
build the host once to obtain `target/<profile>/build/source2rust-*/out/compile_commands.json`.
Run the generator separately on Windows x64 and Linux x64:

```text
cargo sdk --target linux --compile-commands <compile_commands.json>
cargo sdk --target windows --compile-commands <compile_commands.json>
```

Set `LIBCLANG_PATH` if libclang is outside its normal search path. Its version must
support the installed standard library; Windows MSVC 14.44 was checked with LLVM 21,
Linux with LLVM 14. Add any toolchain include paths using repeated
`--clang-arg <argument>` options. Windows also needs `-fms-extensions` and
`-fms-compatibility` when not supplied by the toolchain.

The compilation database supplies the host's include paths and preprocessor
definitions. Use the same SDK checkout and native ABI settings. The generator
rejects changed SDK files and validates generated C++ before writing output.
`--check` verifies committed output without rewriting it.

After an SDK update, regenerate using the existing database before rebuilding
the host. If build flags or include paths changed, start a native build to refresh
the database; it is written before the stale-bindings check stops compilation.
Each native build verifies hashes of SDK headers, adapter headers and binding configuration.
Keep both platforms' Rust, C++ and coverage files together in the same change.

## Extend

Edit `crates/source2rust-sys/bindings.json`:

- `headers`: SDK includes.
- `types`: qualified public class names; public bases are traversed automatically.
- `aliases`: names for concrete class-template specializations with type parameters.
- `functions` and `globals`: qualified free functions (all overloads) and variables.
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
cargo build --release -p source2rust
```

The generator test compiles and runs a C++ shared library with generated Rust
bindings. It exercises overloads, templates, multiple inheritance, native object
lifetimes, fields, callbacks and exception containment. Run it on both platforms.
Changes to the configured engine surface additionally need a real server smoke test.
