/*
 *  This file is part of CounterStrikeSharp.
 *  CounterStrikeSharp is free software: you can redistribute it and/or modify
 *  it under the terms of the GNU General Public License as published by
 *  the Free Software Foundation, either version 3 of the License, or
 *  (at your option) any later version.
 *
 *  CounterStrikeSharp is distributed in the hope that it will be useful,
 *  but WITHOUT ANY WARRANTY; without even the implied warranty of
 *  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 *  GNU General Public License for more details.
 *
 *  You should have received a copy of the GNU General Public License
 *  along with CounterStrikeSharp.  If not, see <https://www.gnu.org/licenses/>.
 */

// Adapted for Source2Rust.

/// Individual engine collision-content bits, combined into trace masks.
pub mod contents {
    /// No content bits.
    pub const EMPTY: u64 = 0;
    /// Engine collision layer `SOLID`.
    pub const SOLID: u64 = 1 << 0;
    /// Engine collision layer `HITBOX`.
    pub const HITBOX: u64 = 1 << 1;
    /// Engine collision layer `TRIGGER`.
    pub const TRIGGER: u64 = 1 << 2;
    /// Engine collision layer `SKY`.
    pub const SKY: u64 = 1 << 3;
    /// Engine collision layer `PLAYER_CLIP`.
    pub const PLAYER_CLIP: u64 = 1 << 4;
    /// Engine collision layer `NPC_CLIP`.
    pub const NPC_CLIP: u64 = 1 << 5;
    /// Engine collision layer `BLOCK_LOS`.
    pub const BLOCK_LOS: u64 = 1 << 6;
    /// Engine collision layer `BLOCK_LIGHT`.
    pub const BLOCK_LIGHT: u64 = 1 << 7;
    /// Engine collision layer `LADDER`.
    pub const LADDER: u64 = 1 << 8;
    /// Engine collision layer `PICKUP`.
    pub const PICKUP: u64 = 1 << 9;
    /// Engine collision layer `BLOCK_SOUND`.
    pub const BLOCK_SOUND: u64 = 1 << 10;
    /// Engine collision layer `NO_DRAW`.
    pub const NO_DRAW: u64 = 1 << 11;
    /// Engine collision layer `WINDOW`.
    pub const WINDOW: u64 = 1 << 12;
    /// Engine collision layer `PASS_BULLETS`.
    pub const PASS_BULLETS: u64 = 1 << 13;
    /// Engine collision layer `WORLD_GEOMETRY`.
    pub const WORLD_GEOMETRY: u64 = 1 << 14;
    /// Engine collision layer `WATER`.
    pub const WATER: u64 = 1 << 15;
    /// Engine collision layer `SLIME`.
    pub const SLIME: u64 = 1 << 16;
    /// Engine collision layer `TOUCH_ALL`.
    pub const TOUCH_ALL: u64 = 1 << 17;
    /// Engine collision layer `PLAYER`.
    pub const PLAYER: u64 = 1 << 18;
    /// Engine collision layer `NPC`.
    pub const NPC: u64 = 1 << 19;
    /// Engine collision layer `DEBRIS`.
    pub const DEBRIS: u64 = 1 << 20;
    /// Engine collision layer `PHYSICS_PROP`.
    pub const PHYSICS_PROP: u64 = 1 << 21;
    /// Engine collision layer `NAV_IGNORE`.
    pub const NAV_IGNORE: u64 = 1 << 22;
    /// Engine collision layer `NAV_LOCAL_IGNORE`.
    pub const NAV_LOCAL_IGNORE: u64 = 1 << 23;
    /// Engine collision layer `POST_PROCESSING_VOLUME`.
    pub const POST_PROCESSING_VOLUME: u64 = 1 << 24;
    /// Engine collision layer `UNUSED_LAYER3`.
    pub const UNUSED_LAYER3: u64 = 1 << 25;
    /// Engine collision layer `CARRIED_OBJECT`.
    pub const CARRIED_OBJECT: u64 = 1 << 26;
    /// Engine collision layer `PUSHAWAY`.
    pub const PUSHAWAY: u64 = 1 << 27;
    /// Engine collision layer `SERVER_ENTITY_ON_CLIENT`.
    pub const SERVER_ENTITY_ON_CLIENT: u64 = 1 << 28;
    /// Engine collision layer `CARRIED_WEAPON`.
    pub const CARRIED_WEAPON: u64 = 1 << 29;
    /// Engine collision layer `STATIC_LEVEL`.
    pub const STATIC_LEVEL: u64 = 1 << 30;
    /// Engine collision layer `CSGO_TEAM1`.
    pub const CSGO_TEAM1: u64 = 1 << 31;
    /// Engine collision layer `CSGO_TEAM2`.
    pub const CSGO_TEAM2: u64 = 1 << 32;
    /// Engine collision layer `CSGO_GRENADE_CLIP`.
    pub const CSGO_GRENADE_CLIP: u64 = 1 << 33;
    /// Engine collision layer `CSGO_DRONE_CLIP`.
    pub const CSGO_DRONE_CLIP: u64 = 1 << 34;
    /// Engine collision layer `CSGO_MOVEABLE`.
    pub const CSGO_MOVEABLE: u64 = 1 << 35;
    /// Engine collision layer `CSGO_OPAQUE`.
    pub const CSGO_OPAQUE: u64 = 1 << 36;
    /// Engine collision layer `CSGO_MONSTER`.
    pub const CSGO_MONSTER: u64 = 1 << 37;
    /// Engine collision layer `CSGO_UNUSED_LAYER`.
    pub const CSGO_UNUSED_LAYER: u64 = 1 << 38;
    /// Engine collision layer `CSGO_THROWN_GRENADE`.
    pub const CSGO_THROWN_GRENADE: u64 = 1 << 39;
}

/// Common combinations of collision-content bits for trace filtering.
pub mod masks {
    use super::contents;

    /// All content bits.
    pub const ALL: u64 = u64::MAX;
    /// Combined `SOLID` trace mask; its definition lists the included content layers.
    pub const SOLID: u64 = contents::SOLID | contents::WINDOW | contents::PLAYER | contents::NPC | contents::PASS_BULLETS;
    /// Combined `PLAYER_SOLID` trace mask; its definition lists the included content layers.
    pub const PLAYER_SOLID: u64 =
        contents::SOLID | contents::PLAYER_CLIP | contents::WINDOW | contents::PLAYER | contents::NPC | contents::PASS_BULLETS;
    /// Combined `NPC_SOLID` trace mask; its definition lists the included content layers.
    pub const NPC_SOLID: u64 =
        contents::SOLID | contents::NPC_CLIP | contents::WINDOW | contents::PLAYER | contents::NPC | contents::PASS_BULLETS;
    /// Combined `NPC_FLUID` trace mask; its definition lists the included content layers.
    pub const NPC_FLUID: u64 = contents::SOLID | contents::NPC_CLIP | contents::WINDOW | contents::PLAYER | contents::NPC;
    /// Combined `WATER` trace mask; its definition lists the included content layers.
    pub const WATER: u64 = contents::WATER | contents::SLIME;
    /// Combined `SHOT` trace mask; its definition lists the included content layers.
    pub const SHOT: u64 = contents::SOLID | contents::PLAYER | contents::NPC | contents::WINDOW | contents::DEBRIS | contents::HITBOX;
    /// Combined `SHOT_BRUSH_ONLY` trace mask; its definition lists the included content layers.
    pub const SHOT_BRUSH_ONLY: u64 = contents::SOLID | contents::WINDOW | contents::DEBRIS;
    /// Combined `SHOT_HULL` trace mask; its definition lists the included content layers.
    pub const SHOT_HULL: u64 =
        contents::SOLID | contents::PLAYER | contents::NPC | contents::WINDOW | contents::DEBRIS | contents::PASS_BULLETS;
    /// Combined `SHOT_PORTAL` trace mask; its definition lists the included content layers.
    pub const SHOT_PORTAL: u64 = contents::SOLID | contents::WINDOW | contents::PLAYER | contents::NPC;
    /// Combined `SOLID_BRUSH_ONLY` trace mask; its definition lists the included content layers.
    pub const SOLID_BRUSH_ONLY: u64 = contents::SOLID | contents::WINDOW | contents::PASS_BULLETS;
    /// Combined `PLAYER_SOLID_BRUSH_ONLY` trace mask; its definition lists the included content layers.
    pub const PLAYER_SOLID_BRUSH_ONLY: u64 = contents::SOLID | contents::WINDOW | contents::PLAYER_CLIP | contents::PASS_BULLETS;
    /// Combined `NPC_SOLID_BRUSH_ONLY` trace mask; its definition lists the included content layers.
    pub const NPC_SOLID_BRUSH_ONLY: u64 = contents::SOLID | contents::WINDOW | contents::NPC_CLIP | contents::PASS_BULLETS;
}
