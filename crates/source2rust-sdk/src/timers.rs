//! Timers use elapsed game time. Pauses, server hibernation and map loading do not consume their delay.
//! Timers created during hibernation start counting down when the server wakes up.
//! Plugin unload always removes its timers, including persistent ones.
//!
//! Without flags, a timer runs once and survives map changes. Use `REPEAT` to repeat
//! and `STOP_ON_MAPCHANGE` to cancel when the map ends. Combine flags with `|`.
//! Delays are finite, nonnegative seconds. Expiration is checked on game frames,
//! so a delay is not an exact wall-clock deadline. [`crate::tasks::sleep`] uses
//! Tokio's clock on a background task instead and cannot access the engine directly.
//!
//! # One-shot timers
//!
//! Run once, keeping the remaining delay if the map changes:
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! add_timer!(5.0, || info!("Five seconds passed"));
//! ```
//!
//! Run once on the current map. A map change before five seconds cancels it:
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! add_timer!(5.0, || info!("Current map"), TimerFlags::STOP_ON_MAPCHANGE);
//! ```
//!
//! # Repeating and cancellation
//!
//! Repeat on the current map, or keep repeating across map changes:
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! let map_timer = timers::add_timer!(
//!     1.0,
//!     || info!("Current map tick"),
//!     TimerFlags::REPEAT | TimerFlags::STOP_ON_MAPCHANGE,
//! );
//! let persistent_timer = add_timer!(10.0, || info!("Persistent tick"), TimerFlags::REPEAT);
//!
//! // Change the next delay and subsequent interval to two seconds.
//! map_timer.reschedule(2.0);
//! // Cancel immediately, without waiting for a map change or plugin unload.
//! persistent_timer.cancel();
//! ```
//!
//! # Captured data
//!
//! Capture owned data with `move`. A zero delay runs on the next game frame:
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! let message = String::from("Next frame");
//! add_timer!(0.0, move || info!("{message}"));
//! ```
//!
//! Callbacks run on the game thread. When retaining player/entity identity, save a
//! full handle and resolve it again inside the callback, rather than assuming a
//! slot or raw pointer still denotes the same object. Timer handles do not own the
//! registration: dropping one leaves the timer active. A callback panic is logged
//! and stops that timer, including a repeating timer.

use source2rust_abi::{TIMER_FLAG_REPEAT, TIMER_FLAG_STOP_ON_MAP_CHANGE};

use crate::expect_api;

pub use source2rust_host::timers::TimerHandle;
pub use source2rust_macros::add_timer;

bitflags::bitflags! {
    /// Timer repetition and map-change lifetime options. Plugin unload always cancels timers.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
    pub struct TimerFlags: u32 {
        /// Repeats until cancelled, stopped by a map change, or the plugin unloads.
        const REPEAT = TIMER_FLAG_REPEAT;
        /// Cancels the timer when its map ends.
        const STOP_ON_MAPCHANGE = TIMER_FLAG_STOP_ON_MAP_CHANGE;
    }
}

/// Creates a timer with explicit flags. Use `add_timer!` to omit the flags argument.
/// Dropping its handle leaves the timer running; a callback panic stops the timer.
#[track_caller]
pub fn add_timer(interval: f64, mut callback: impl FnMut() + 'static, flags: TimerFlags) -> TimerHandle {
    expect_api(
        source2rust_host::timers::create_timer(interval, flags.bits(), move || {
            callback();
            true
        }),
        "add_timer",
    )
}
