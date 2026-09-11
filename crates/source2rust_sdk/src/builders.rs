//! Builders for configuring SDK operations.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! fn play_sound(player: &CCSPlayerController) {
//!     Sound::new("Weapon_AK47.Single")
//!         .volume(0.8)
//!         .pitch(110)
//!         .delay(0.1)
//!         .emit(&player.pawn());
//! }
//! ```

use crate::schema::wrappers::CBaseEntity;

/// Defaults to pitch 100, volume 1.0 and no delay.
#[derive(Debug, Clone)]
#[must_use]
pub struct Sound<'a> {
    name: &'a str,
    pitch: i32,
    volume: f32,
    delay: f32,
}

impl<'a> Sound<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            pitch: 100,
            volume: 1.0,
            delay: 0.0,
        }
    }

    pub fn pitch(mut self, pitch: i32) -> Self {
        self.pitch = pitch;
        self
    }

    pub fn volume(mut self, volume: f32) -> Self {
        self.volume = volume;
        self
    }

    /// Delays playback by the given number of seconds.
    pub fn delay(mut self, delay: f32) -> Self {
        self.delay = delay;
        self
    }

    #[track_caller]
    pub fn emit(self, entity: &CBaseEntity) {
        entity.emit_sound_params(self.name, self.pitch, self.volume, self.delay);
    }
}
