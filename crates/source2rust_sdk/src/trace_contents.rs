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

pub mod contents {
    pub const EMPTY: u64 = 0;
    pub const SOLID: u64 = 1 << 0;
    pub const HITBOX: u64 = 1 << 1;
    pub const TRIGGER: u64 = 1 << 2;
    pub const SKY: u64 = 1 << 3;
    pub const PLAYER_CLIP: u64 = 1 << 4;
    pub const NPC_CLIP: u64 = 1 << 5;
    pub const BLOCK_LOS: u64 = 1 << 6;
    pub const BLOCK_LIGHT: u64 = 1 << 7;
    pub const LADDER: u64 = 1 << 8;
    pub const PICKUP: u64 = 1 << 9;
    pub const BLOCK_SOUND: u64 = 1 << 10;
    pub const NO_DRAW: u64 = 1 << 11;
    pub const WINDOW: u64 = 1 << 12;
    pub const PASS_BULLETS: u64 = 1 << 13;
    pub const WORLD_GEOMETRY: u64 = 1 << 14;
    pub const WATER: u64 = 1 << 15;
    pub const SLIME: u64 = 1 << 16;
    pub const TOUCH_ALL: u64 = 1 << 17;
    pub const PLAYER: u64 = 1 << 18;
    pub const NPC: u64 = 1 << 19;
    pub const DEBRIS: u64 = 1 << 20;
    pub const PHYSICS_PROP: u64 = 1 << 21;
    pub const NAV_IGNORE: u64 = 1 << 22;
    pub const NAV_LOCAL_IGNORE: u64 = 1 << 23;
    pub const POST_PROCESSING_VOLUME: u64 = 1 << 24;
    pub const UNUSED_LAYER3: u64 = 1 << 25;
    pub const CARRIED_OBJECT: u64 = 1 << 26;
    pub const PUSHAWAY: u64 = 1 << 27;
    pub const SERVER_ENTITY_ON_CLIENT: u64 = 1 << 28;
    pub const CARRIED_WEAPON: u64 = 1 << 29;
    pub const STATIC_LEVEL: u64 = 1 << 30;
    pub const CSGO_TEAM1: u64 = 1 << 31;
    pub const CSGO_TEAM2: u64 = 1 << 32;
    pub const CSGO_GRENADE_CLIP: u64 = 1 << 33;
    pub const CSGO_DRONE_CLIP: u64 = 1 << 34;
    pub const CSGO_MOVEABLE: u64 = 1 << 35;
    pub const CSGO_OPAQUE: u64 = 1 << 36;
    pub const CSGO_MONSTER: u64 = 1 << 37;
    pub const CSGO_UNUSED_LAYER: u64 = 1 << 38;
    pub const CSGO_THROWN_GRENADE: u64 = 1 << 39;
}

pub mod masks {
    use super::contents;

    pub const ALL: u64 = u64::MAX;
    pub const SOLID: u64 = contents::SOLID | contents::WINDOW | contents::PLAYER | contents::NPC | contents::PASS_BULLETS;
    pub const PLAYER_SOLID: u64 =
        contents::SOLID | contents::PLAYER_CLIP | contents::WINDOW | contents::PLAYER | contents::NPC | contents::PASS_BULLETS;
    pub const NPC_SOLID: u64 =
        contents::SOLID | contents::NPC_CLIP | contents::WINDOW | contents::PLAYER | contents::NPC | contents::PASS_BULLETS;
    pub const NPC_FLUID: u64 = contents::SOLID | contents::NPC_CLIP | contents::WINDOW | contents::PLAYER | contents::NPC;
    pub const WATER: u64 = contents::WATER | contents::SLIME;
    pub const SHOT: u64 = contents::SOLID | contents::PLAYER | contents::NPC | contents::WINDOW | contents::DEBRIS | contents::HITBOX;
    pub const SHOT_BRUSH_ONLY: u64 = contents::SOLID | contents::WINDOW | contents::DEBRIS;
    pub const SHOT_HULL: u64 =
        contents::SOLID | contents::PLAYER | contents::NPC | contents::WINDOW | contents::DEBRIS | contents::PASS_BULLETS;
    pub const SHOT_PORTAL: u64 = contents::SOLID | contents::WINDOW | contents::PLAYER | contents::NPC;
    pub const SOLID_BRUSH_ONLY: u64 = contents::SOLID | contents::WINDOW | contents::PASS_BULLETS;
    pub const PLAYER_SOLID_BRUSH_ONLY: u64 = contents::SOLID | contents::WINDOW | contents::PLAYER_CLIP | contents::PASS_BULLETS;
    pub const NPC_SOLID_BRUSH_ONLY: u64 = contents::SOLID | contents::WINDOW | contents::NPC_CLIP | contents::PASS_BULLETS;
}
