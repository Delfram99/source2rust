# Source2Rust dependency fork

Source: `keyvalues-serde` 0.2.4 from crates.io, published from
https://codeberg.org/CosmicHarper/vdf-rs.

The upstream source is retained under its original MIT OR Apache-2.0 license.
Both license files are included. The SDK uses the `source2rust-keyvalues-serde`
package under the `keyvalues-serde` dependency alias. Local builds use its workspace
path; published SDK builds use the same fork from crates.io.

Changes:

Upstream's conversion through `f32` is documented in its source as intentional.
The float change here supports Rust configuration round trips; it does not change
the native engine's KeyValues types or claim identical floating-point behavior.

- Serialize and deserialize `f64` directly instead of converting through `f32`.
- Keep the original rejection of non-finite KV floats.
- Use an `f64` in the non-finite-float error to preserve diagnostic values.
- Limit the manifest to the library and its source-level tests.
- Include Serde's derive macros for the library documentation test.
- Document compound serializer states with explicit Serde links instead of inherited broken rustdoc anchors.
- Add standalone float regression tests under `tests/`.
- Set the fork's minimum Rust version to the tested Source2Rust toolchain (1.100.1).

Source2Rust checks typed configuration round trips before persisting files.
KV1 cannot distinguish an omitted field from an empty repeated-key sequence or
`None`. If that omission would restore a different default, saving is rejected
and the existing file remains intact. Use JSONC for such configurations.
