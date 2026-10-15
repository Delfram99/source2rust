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
//!
//! Precache the particle with `engine::precache_resource` from `on_load`, then emit it:
//! ```no_run
//! use source2rust_sdk::prelude::*;
//! use schema::enums::ParticleAttachment_t;
//!
//! fn effect(player: &CCSPlayerController) {
//!     Particle::new("particles/example.vpcf")
//!         .attachment(ParticleAttachment_t::PATTACH_ABSORIGIN_FOLLOW)
//!         .to(player)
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
        entity.emit_sound(self.name, self.pitch, self.volume, self.delay);
    }
}

/// A precached particle attached to an entity. Defaults to point-follow attachment and all clients.
#[derive(Debug, Clone)]
#[must_use]
pub struct Particle<'a> {
    pub(crate) name: &'a str,
    pub(crate) attachment: crate::schema::enums::ParticleAttachment_t,
    pub(crate) attachment_point: i8,
    pub(crate) attachment_name: &'a str,
    pub(crate) recipients: u64,
}

impl<'a> Particle<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            attachment: crate::schema::enums::ParticleAttachment_t::PATTACH_POINT_FOLLOW,
            attachment_point: 0,
            attachment_name: "",
            recipients: u64::MAX,
        }
    }

    pub fn attachment(mut self, attachment: crate::schema::enums::ParticleAttachment_t) -> Self {
        self.attachment = attachment;
        self
    }

    pub fn attachment_point(mut self, point: i8) -> Self {
        self.attachment_point = point;
        self.attachment_name = "";
        self
    }

    pub fn attachment_name(mut self, name: &'a str) -> Self {
        self.attachment_name = name;
        self.attachment_point = 0;
        self
    }

    /// Recipient bitmask, matching user message recipients. Zero sends to nobody.
    pub fn recipients(mut self, recipients: u64) -> Self {
        self.recipients = recipients;
        self
    }

    /// Sends only to this player.
    #[track_caller]
    pub fn to(mut self, player: &crate::CCSPlayerController) -> Self {
        let slot = crate::expect_api(player.checked_slot(), "Particle::to");
        self.recipients = 1u64 << slot;
        self
    }

    #[track_caller]
    pub fn emit(self, entity: &CBaseEntity) {
        crate::engine::dispatch_particle(entity, &self);
    }
}
