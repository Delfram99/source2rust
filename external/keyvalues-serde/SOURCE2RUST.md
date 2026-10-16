# Local dependency patch

Source: `keyvalues-serde` 0.2.4 from crates.io, published from
https://codeberg.org/CosmicHarper/vdf-rs.

The upstream source is retained under its original MIT OR Apache-2.0 license.
Both license files are included. The SDK uses this local path dependency so the
fix also applies when a plugin is built outside the Source2Rust workspace.

Changes:

- Serialize and deserialize `f64` directly instead of converting through `f32`.
- Keep the original rejection of non-finite KV floats.
- Use an `f64` in the non-finite-float error to preserve diagnostic values.
- Limit the manifest to the library and its source-level tests.
- Include Serde's derive macros for the library documentation test.

Source2Rust checks typed configuration round trips before persisting files.
KV1 cannot distinguish an omitted field from an empty repeated-key sequence or
`None`. If that omission would restore a different default, saving is rejected
and the existing file remains intact. Use JSONC for such configurations.
