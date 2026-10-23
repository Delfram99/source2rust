//! Builders for configuring SDK operations.
//!
//! | Builder | Apply it with | Purpose |
//! | --- | --- | --- |
//! | [`Damage`] | [`CBaseEntity::take_damage`] | Engine damage with attacker, inflictor, flags and impact data |
//! | [`Sound`] | [`Sound::emit`] | A sound event with pitch, volume and delay |
//! | [`Particle`] | [`Particle::emit`] | A particle effect with attachment and recipient options |
//!
//! # Damage
//!
//! Constructing [`Damage`] only prepares local values. Applying it enters the
//! engine damage path and existing damage listeners; game rules can reduce or
//! block the result. Player attackers are pawns, not controllers.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//! use schema::{enums::DamageTypes_t, wrappers::CBaseEntity};
//!
//! fn apply_blast(
//!     victim: &CBaseEntity,
//!     attacker: &CBaseEntity,
//!     projectile: &CBaseEntity,
//!     impact: Vector,
//!     force: Vector,
//! ) {
//!     let damage = Damage::new(25.0)
//!         .attacker(attacker)
//!         .inflictor(projectile)
//!         .damage_type(DamageTypes_t::DMG_BLAST)
//!         .position(impact)
//!         .force(force);
//!     victim.take_damage(&damage);
//! }
//! ```
//!
//! Supply finite impact data and an amount in the range accepted by
//! [`CBaseEntity::take_damage`]. Do not recursively apply damage unconditionally
//! from a damage Pre listener.
//!
//! # Sound
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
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
//! # Particles
//!
//! Precache the particle with `engine::precache_resource` from `on_load`, then emit it:
//! ```no_run
//! use source2rust_cs2::prelude::*;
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
use source2rust_sdk::players::Player;

/// Engine damage, with optional attacker, inflictor and weapon/ability.
/// Defaults to generic world damage, no flags, and zero force and position.
/// A missing inflictor uses the attacker or world; a missing attacker uses the inflictor.
/// Construction does not access the engine or allocate memory.
#[derive(Debug, Clone)]
#[must_use]
pub struct Damage<'a> {
    pub(crate) params: source2rust_abi::S2RDamageParams,
    pub(crate) attacker: Option<&'a CBaseEntity>,
    pub(crate) inflictor: Option<&'a CBaseEntity>,
    pub(crate) ability: Option<&'a CBaseEntity>,
}

impl<'a> Damage<'a> {
    /// Builds generic world damage with this amount; the engine is accessed only when applied.
    pub fn new(amount: f32) -> Self {
        Self {
            params: source2rust_abi::S2RDamageParams {
                damage: amount,
                ..Default::default()
            },
            attacker: None,
            inflictor: None,
            ability: None,
        }
    }

    /// Entity credited for the damage. For a player, pass their pawn.
    pub fn attacker(mut self, entity: &'a CBaseEntity) -> Self {
        self.attacker = Some(entity);
        self
    }

    /// Entity that caused the damage directly, such as a grenade projectile.
    pub fn inflictor(mut self, entity: &'a CBaseEntity) -> Self {
        self.inflictor = Some(entity);
        self
    }

    /// Weapon or ability responsible for the damage (`m_hAbility` in CS2).
    pub fn ability(mut self, entity: &'a CBaseEntity) -> Self {
        self.ability = Some(entity);
        self
    }

    /// Sets the engine damage-type bit mask.
    pub fn damage_type(mut self, damage_type: crate::schema::enums::DamageTypes_t) -> Self {
        self.params.damage_type = damage_type.0;
        self
    }

    /// Sets additional engine damage-processing flags.
    pub fn flags(mut self, flags: crate::schema::enums::TakeDamageFlags_t) -> Self {
        self.params.damage_flags = flags.0;
        self
    }

    /// Physics impulse, separate from the amount of damage.
    pub fn force(mut self, force: crate::schema::Vector) -> Self {
        self.params.force = [force.x, force.y, force.z];
        self
    }

    /// World-space position of the damage.
    pub fn position(mut self, position: crate::schema::Vector) -> Self {
        self.params.position = [position.x, position.y, position.z];
        self
    }
}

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
    /// Selects an engine resource/event name with this builder's default options.
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            pitch: 100,
            volume: 1.0,
            delay: 0.0,
        }
    }

    /// Sets pitch; 100 is the normal sound pitch.
    pub fn pitch(mut self, pitch: i32) -> Self {
        self.pitch = pitch;
        self
    }

    /// Sets volume; 1.0 is the default level.
    pub fn volume(mut self, volume: f32) -> Self {
        self.volume = volume;
        self
    }

    /// Delays playback by the given number of seconds.
    pub fn delay(mut self, delay: f32) -> Self {
        self.delay = delay;
        self
    }

    /// Consumes the builder and dispatches the configured effect from this entity.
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
    /// Selects an engine resource/event name with this builder's default options.
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            attachment: crate::schema::enums::ParticleAttachment_t::PATTACH_POINT_FOLLOW,
            attachment_point: 0,
            attachment_name: "",
            recipients: u64::MAX,
        }
    }

    /// Selects the engine particle attachment mode.
    pub fn attachment(mut self, attachment: crate::schema::enums::ParticleAttachment_t) -> Self {
        self.attachment = attachment;
        self
    }

    /// Selects a numeric attachment point and clears the attachment name.
    pub fn attachment_point(mut self, point: i8) -> Self {
        self.attachment_point = point;
        self.attachment_name = "";
        self
    }

    /// Selects a named attachment and clears the numeric point.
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

    /// Consumes the builder and dispatches the configured effect from this entity.
    #[track_caller]
    pub fn emit(self, entity: &CBaseEntity) {
        crate::engine::dispatch_particle(entity, &self);
    }
}
