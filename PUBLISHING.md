# SDK release preparation

This document describes preparation only. `cargo package-sdk` creates and verifies
local archives; it does not upload anything. Never publish as part of this check.

## Package set

Publish these packages from the same source revision. The current release is
`0.0.1`; it is experimental, not a promise of a stable API or ABI.

| Order | Package | Purpose |
| --- | --- | --- |
| 1 | source2rust-keyvalues-serde | MIT/Apache-2.0 fork retaining the finite f64 fix |
| 2 | source2rust-abi | C-compatible host contracts |
| 3 | source2rust-macros | Procedural macros |
| 4 | source2rust-host | FFI wrappers |
| 5 | source2rust-runtime | Task and callback runtime |
| 6 | source2rust-sdk | Game-independent SDK |
| 7 | source2rust-cs2 | CS2 bindings and plugin API |

`source2rust-core`, the native `source2rust` package, generators and `xtask` remain
`publish = false`. The SDK archives contain generated bindings, so neither C++
submodules nor network downloads of schema data are required to build a plugin.
The server module, gamedata, translations and assets are distributed separately.

Internal dependencies use exact versions to avoid mixing experimental ABI and
macro implementations. Update the workspace version, dependency requirements,
plugin examples in the package READMEs, and the fork version together for a release.
The native ABI version is a separate contract; do not change it merely for publishing.

## Local checks (no upload)

Use the pinned toolchain from `rust-toolchain.toml`. Run on Windows x64 and Linux x64:

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo doc -p source2rust-abi -p source2rust-macros -p source2rust-host -p source2rust-runtime -p source2rust-sdk -p source2rust-cs2 -p source2rust-keyvalues-serde --no-deps --locked
cargo package-sdk --locked
```

Set `RUSTDOCFLAGS=-D warnings` for the documentation check. The package metadata
limits docs.rs builds to supported targets. The actual hosted docs.rs build can
only be checked after publication; it must have a toolchain meeting the declared MSRV.

Use `cargo package-sdk --allow-dirty` for pre-commit inspection only. For a release,
require a clean checkout. Avoid `--no-verify`: Cargo must build the extracted
archives. Selecting the whole package set lets Cargo verify mutually dependent,
as-yet-unpublished crates using its local package staging registry.

Archives are under `target/package/`. Inspect them with an archive viewer or use
`cargo package -p source2rust-cs2 --list`. They must include source, README,
licenses, necessary build inputs and self-contained tests. Do not include server
binaries, local configs, private keys, game assets or C++ dependencies.

The server translation consistency test belongs to `xtask/tests`, because its
fixtures are server distribution files outside the SDK archive. It still runs in
`cargo test --workspace`.

Package verification does not prove engine behavior. Run the Linux smoke suite
and Windows game checks against the matching native server build. See
[the smoke plugin](examples/smoke_plugin/README.md), including the known Linux
protobuf shutdown crash. Do not describe a release as passing the complete server
lifecycle while that failure remains unresolved.

## Before any upload

- Review the full diff and package contents, then commit and tag the intended release.
- Check availability and ownership of all seven crate names; a search does not reserve them.
- Ensure the repository, README links and corresponding source revision are publicly accessible.
- Keep the project's GPL license and all preserved upstream license/attribution files.
- Review the dependency lockfile and advisories using the project's existing dependency policy.
- Obtain explicit authorization to publish. No token is needed for local preparation.

When publication is authorized, publish in the order above and wait for each
version to become available in the registry before publishing its dependents.
Run `cargo publish --dry-run -p <package>` immediately before each real upload.
A single dependent-crate dry run before its dependencies exist on crates.io may fail;
that is why local preparation selects the entire package set.

Crates.io versions are immutable. Inspect the exact archives before uploading,
and keep credentials out of repository files and CI logs. Publishing the SDK does
not deploy or update any game server.

References: [Cargo publishing](https://doc.rust-lang.org/cargo/reference/publishing.html),
[package verification](https://doc.rust-lang.org/cargo/commands/cargo-package.html),
[docs.rs metadata](https://docs.rs/about/metadata).
