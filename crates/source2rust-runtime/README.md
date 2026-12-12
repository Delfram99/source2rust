# source2rust-runtime

Manages background tasks, cancellation during plugin unload and panic handling
at Source2Rust callback boundaries.

For CS2 plugins, add [`source2rust-cs2`](https://crates.io/crates/source2rust-cs2).
Use `tasks::run` for background I/O and await `engine::next_frame_async` to run a
closure on the game thread. Keep `panic = "unwind"` so callbacks can catch Rust panics.
