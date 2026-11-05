# source2rust-sys

Unsafe Rust bindings to S2SDK for Source2Rust plugins. Use them alongside
`source2rust-cs2` when you need a native engine interface.

```toml
[dependencies]
source2rust-sys = "=0.0.1"
```

## Call the SDK

Install the `sdk` extension included in the Source2Rust server package. On the game
thread, `let sdk = Sdk::connect()?;` loads it on demand. Reuse the connection.

```rust no_run
use source2rust_sys::{CallError, Sdk, api::EngineServer};

// Call on the game thread while the engine server is alive.
unsafe fn is_recording(sdk: &Sdk) -> Result<bool, CallError> {
    unsafe { EngineServer::get(sdk)?.is_recording() }
}
```

Use `api::EntitySystem::global(&sdk)` for a borrowed view or
`raw::entity_system::global(&sdk)` for the native pointer. Raw calls are grouped by
type and take `&Sdk` first. `types` contains native storage and constants.
Rustdoc lists the original C++ declarations.
A missing or ABI-incompatible operation returns `CallError::Unavailable`.

## Lifetimes and cleanup

- Make native calls on the game thread. The engine can invalidate a borrowed
  `Object` or `ConstObject` while the Rust handle still exists.
- `Owned` keeps native values pinned and handles destruction on drop. Drop owned
  values while the host and any resources they use are still alive.
- Small, explicitly selected trivial types use `Value` without a heap allocation;
  their pointers are invalidated when the value moves.
- Keep listener `Subscription` handles in plugin state. Unsubscribe in the owning
  plugin's game-thread context before the native owner is destroyed. Keep callback
  data alive until release and contain Rust panics inside callbacks.

Generated `hook_*` methods support instance/vtable selection, Pre/Post and typed
arguments, including supported C++ values. Return `HookAction` as `i32`.
KHook may finish installation asynchronously when the vtable is already hooked.
Worker callbacks require synchronized data and cannot call game-thread APIs.
Steam subscriptions and call results use the engine's GameServer callbacks;
keep their `Subscription` until cancellation or unload.
Release received Steam messages with `release()` and inventory results with
`destroy_result()`. Raw callback pointers and resources retained by native code
must remain valid until the corresponding native operation releases them.

`ProtobufMessage` provides reflection, field access and wire serialization.
Obtain descriptor/field handles through `descriptor()`. Reflection rejects foreign
schemas with `oneof`, weak fields or maps, and foreign extension fields;
wire serialization remains available.
Writing a foreign message can invalidate its other nested views; reacquire them afterwards.
Use index `-1` for singular fields; a repeated-field write at `count()` appends.
Only messages returned by `new` may be freed with `delete`.

For an interface missing from the bundled bindings, see the
[plugin bindings guide](../../tools/generate-sdk/README.md#bindings-owned-by-a-plugin).
