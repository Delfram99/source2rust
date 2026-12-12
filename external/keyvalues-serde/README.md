# source2rust-keyvalues-serde

Read and write Valve KeyValues (VDF text v1) with Serde.
This Source2Rust fork of [`keyvalues-serde` 0.2.4](https://codeberg.org/CosmicHarper/vdf-rs)
preserves finite `f64` values during configuration round trips.
Native engine getters are unchanged. [Changes and provenance](https://github.com/Delfram99/source2rust/blob/main/external/keyvalues-serde/SOURCE2RUST.md)

For plugin settings, [`source2rust-cs2`](https://crates.io/crates/source2rust-cs2)
already provides KV1 support through `configs`. For standalone use, add
[`source2rust-keyvalues-serde`](https://crates.io/crates/source2rust-keyvalues-serde)
under its original import name.

```toml
[dependencies]
keyvalues-serde = { package = "source2rust-keyvalues-serde", version = "0.0.1" }
serde = { version = "1", features = ["derive"] }
```

```rust
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
struct Settings {
    scale: f64,
}

fn main() -> keyvalues_serde::Result<()> {
    let settings = Settings { scale: 1.2345678901234567 };
    let text = keyvalues_serde::to_string_with_key(&settings, "Settings")?;
    let loaded: Settings = keyvalues_serde::from_str(&text)?;
    assert_eq!(loaded.scale, settings.scale);
    Ok(())
}
```

VDF represents sequences as repeated keys. Serialization omits `None` and empty
sequences, so optional elements can lose their position. Nested sequences,
byte buffers, unit types and enum variants with data are unsupported.

## License

The original vdf-rs authors' work and this fork are available under either the
[MIT license](https://github.com/Delfram99/source2rust/blob/main/external/keyvalues-serde/LICENSE-MIT)
or the [Apache License 2.0](https://github.com/Delfram99/source2rust/blob/main/external/keyvalues-serde/LICENSE-APACHE)
at your option. Both license files are included in the crate.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
