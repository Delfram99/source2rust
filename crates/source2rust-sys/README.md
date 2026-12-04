# source2rust-sys

Unsafe S2SDK bindings for Source2Rust plugins. CS2 is the default game.

```toml
[dependencies]
source2rust-sys = { version = "=0.0.1", default-features = false, features = ["cs2"] }
```

Choose one game at compile time. Only `cs2` is currently supported; Dota 2 and
Deadlock bindings will be added to this crate as separate features. Disabled game
bindings are excluded from compilation. `SDK_GAME` identifies the selected game.

Install the matching `sdk-cs2` extension. Call `Sdk::connect()?` on the game thread
to load it on demand, then reuse the connection. In `rs plugins list`, `[Sys]`
beside a plugin name means it obtained a bundled or custom Sys resolver.
An unloaded plugin keeps its last observed marker until the next load.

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
Call `NetMessage::delete` once for each owned result of `allocate_message` or
`copy_construct`. Network callbacks borrow their messages for the duration of the call.

For additional interfaces, see the [plugin bindings guide](https://github.com/Delfram99/source2rust/blob/main/tools/generate-sdk/README.md#bindings-owned-by-a-plugin).
