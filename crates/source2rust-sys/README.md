# source2rust-sys

Unsafe S2SDK bindings for Source2Rust plugins. Use alongside `source2rust-cs2`.

```toml
[dependencies]
source2rust-sys = "=0.0.1"
```

Install the bundled `sdk` extension. Call `Sdk::connect()?` on the game thread
to load it on demand, then reuse the connection.

```rust no_run
use source2rust_sys::{CallError, Sdk, api::EngineServer};

// Call on the game thread while the engine server is alive.
unsafe fn is_recording(sdk: &Sdk) -> Result<bool, CallError> {
    unsafe { EngineServer::get(sdk)?.is_recording() }
}
```

`api` provides typed views, `raw` exposes pointer-based calls, and `types` contains
native storage and constants. Rustdoc includes C++ names and safety contracts.
Enum constants are grouped, for example `api::hit_group::HEAD`, and retain their native integer types.
Missing or incompatible operations return `CallError::Unavailable`.

Keep native objects alive and follow their ownership and threading rules.
Retain `Subscription` handles until cancellation; cancel before their native owner
is destroyed. Unmanaged callbacks must be unregistered and drained before unload.

Foreign protobuf reflection excludes `oneof`, maps, weak and extension fields.
Use `serialize`/`parse` for those schemas; reacquire nested views after mutation.

Missing an interface? See the [plugin bindings guide](../../tools/generate-sdk/README.md#bindings-owned-by-a-plugin).
