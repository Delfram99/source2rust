# source2rust-sys

Low-level S2SDK and Steamworks bindings for Source2Rust plugins.
Start with [`source2rust-cs2`](https://crates.io/crates/source2rust-cs2) and add
[`source2rust-sys`](https://crates.io/crates/source2rust-sys) when you need
native engine calls. The `cs2` feature is enabled by default.

## Example plugin

The `rs_recording` server command checks whether CS2 is recording a demo.
It uses the CS2 SDK to register the command and Sys to call `IVEngineServer2::IsRecordingDemo`.

The [server package](https://github.com/Delfram99/source2rust/blob/main/crates/source2rust-cs2/README.md#1-install-source2rust-on-the-server)
includes the `sdk-cs2` extension.

```sh
cargo install cargo-source2rust
cargo source2rust new demo-status
cd demo-status
cargo add source2rust-sys
```

Replace the contents of `src/lib.rs` with the following code.

```rust no_run
use source2rust_cs2::prelude::*;
use source2rust_sys::{Sdk, api::EngineServer};

plugin! {
    name: "Demo Status",
    version: env!("CARGO_PKG_VERSION"),
    author: "Example",
    description: "Reports whether the server is recording a demo.",
}

#[console_command("rs_recording", "Check demo recording status")]
#[command_helper(who_can_execute = ServerOnly)]
fn recording(_player: Option<CCSPlayerController>, command: &CommandInfo) {
    let sdk = match Sdk::connect() {
        Ok(sdk) => sdk,
        Err(error) => return command.reply(format!("Cannot connect to sdk-cs2: {error}")),
    };

    // SAFETY: The command runs on the game thread. The engine view stays in this call.
    let result = unsafe { EngineServer::get(&sdk).and_then(|engine| engine.is_recording()) };
    match result {
        Ok(true) => command.reply("Demo recording is active."),
        Ok(false) => command.reply("Demo recording is inactive."),
        Err(error) => command.reply(format!("Cannot read demo status: {error}")),
    }
}
```

Run `cargo build --release` in `demo-status/`. Copy `target/release/libdemo_status.so`
(Linux) or `target/release/demo_status.dll` (Windows) into
`game/csgo/addons/source2rust/plugins/` and restart the server.

Run `rs_recording` in the **server console**. It prints the recording status or
the error returned by Sys. The first connection loads `sdk-cs2` on demand.
Run `rs ext list` to check its state.

## Using the bindings

For frequent calls, reuse the `Sdk` handle on the game thread.
`api` provides typed views, `raw` exposes pointer-based calls and `types` contains
native storage and constants. Missing or incompatible operations return
`CallError::Unavailable`. See the [API reference](https://docs.rs/source2rust-sys)
and [Multi Addon Manager example](https://github.com/Delfram99/source2rust/tree/main/example/multi-addon-manager).

## Native lifetimes

- Keep native objects alive for every call. Cancel `Subscription` handles before
  destroying their owners. Unregister and drain unmanaged callbacks before unload.
- Network callbacks borrow messages for the call. Use `NetMessage::delete` once
  for each owned result of `allocate_message` or `copy_construct`.
- For protobuf `oneof`, maps, weak or extension fields, use `serialize` and `parse`.
  Reacquire nested views after mutation.

For additional interfaces, see the [custom bindings guide](https://github.com/Delfram99/source2rust/blob/main/tools/generate-sdk/README.md#bindings-owned-by-a-plugin).
