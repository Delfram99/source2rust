/*
 * =============================================================================
 * SourceMod
 * Copyright (C) 2004-2015 AlliedModders LLC. All rights reserved.
 * =============================================================================
 *
 * This program is free software; you can redistribute it and/or modify it under
 * the terms of the GNU General Public License, version 3.0, as published by the
 * Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
 * FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License along with
 * this program. If not, see <http://www.gnu.org/licenses/>.
 *
 * As a special exception, AlliedModders LLC gives you permission to link the
 * code of this program (as well as its derivative works) to "Half-Life 2," the
 * "Source Engine," the "SourcePawn JIT," and any Game MODs that run on software
 * by the Valve Corporation. You must obey the GNU General Public License in
 * all respects for all other code used. Additionally, AlliedModders LLC grants
 * this exception to all derivative works. AlliedModders LLC defines further
 * exceptions, found in LICENSE.txt (as of this writing, version JULY-31-2007),
 * or <http://www.sourcemod.net/license.php>.
 */
// Target filtering rules adapted for Source2Rust from PlayerManager.cpp and commandfilters.inc:
// https://github.com/alliedmodders/sourcemod/tree/b34de51b8c7f92fc2a7242fc0195e2d64a69cefd

//! Player targeting for commands, using SourceMod filtering and immunity rules.
//!
//! # Supported selectors
//!
//! Patterns: a case-insensitive partial name, `#userid`, `#exact name`,
//! `#SteamID64`, `#STEAM_1:1:123`, `#[U:1:247]`, `@me`, `@aim`, `@all`, `@!me`,
//! `@ct`/`@cts`, `@t`/`@ts`, `@spec`, `@alive`, `@dead`, `@bots`, `@humans`/`@human`.
//! Selector keywords are case-insensitive. `#exact name` is case-sensitive.
//! In chat and the console, a Steam ID with colons counts as one argument even without quotes.
//! Quote names with spaces to preserve their whitespace.
//! Duplicate names are ambiguous,
//! even if immunity or other filters would leave only one eligible player.
//!
//! # Filters and immunity
//!
//! By default targets must be in game and pass admin immunity. `NO_IMMUNITY` skips
//! immunity explicitly, for example for a public command. HLTV is never selected.
//! `NO_MULTI` rejects group selectors even when only one player would match.
//! `CONNECTED` permits loading clients that already have a controller.
//! Steam IDs match authenticated players; `#userid` also works before authentication.
//!
//! # Command example
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[console_command("rs_target", "Show matching players")]
//! #[command_helper(min_args = 1, usage = "<name|#userid|#SteamID|@selector>")]
//! #[requires_permissions(AdminFlags::GENERIC)]
//! fn target(_player: Option<CCSPlayerController>, command: &CommandInfo) {
//!     let Some(targets) = command.targets(0, TargetFlags::empty()) else { return };
//!     for player in targets {
//!         command.reply(format!("#{}: {}", player.userid(), player.player_name()).as_str());
//!     }
//! }
//! ```

use std::borrow::Cow;
use std::fmt;

use smallvec::SmallVec;
use source2rust_host::{admin, entities, players as host, schema::SchemaObject};
use source2rust_sdk::players::Player;

use crate::{CCSPlayerController, commands::CommandInfo, expect_api, players, schema::wrappers::CBasePlayerPawn};

bitflags::bitflags! {
    /// Bit positions match SourceMod COMMAND_FILTER_* flags.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    pub struct TargetFlags: u32 {
        /// Require a living player pawn.
        const ALIVE = 1 << 0;
        /// Require a dead player.
        const DEAD = 1 << 1;
        /// Allow connected/loading clients with a controller instead of requiring in-game state.
        const CONNECTED = 1 << 2;
        /// Explicitly skip admin immunity checks.
        const NO_IMMUNITY = 1 << 3;
        /// Reject group selectors, even when they match only one player.
        const NO_MULTI = 1 << 4;
        /// Exclude fake clients/bots.
        const NO_BOTS = 1 << 5;
    }
}

/// One target fits inline; group results grow as needed. Handles remain checked on use.
pub type Targets = SmallVec<[CCSPlayerController; 1]>;

/// Why a command target could not be selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetError {
    /// No player matches the supplied identity or name.
    NoMatch,
    /// The selector or group filter has no eligible players.
    EmptyFilter,
    /// The name matches more than one player; use a user ID or exact name.
    Ambiguous,
    /// The selected player fails the alive filter.
    NotAlive,
    /// The selected player fails the dead filter.
    NotDead,
    /// The selected client has not entered the game.
    NotInGame,
    /// The caller cannot target this player under the immunity rules.
    Immune,
    /// The human-only filter rejected a bot.
    NotHuman,
}

impl TargetError {
    /// Replies in the command caller's language and original chat/console destination.
    pub fn reply(self, command: &CommandInfo<'_>) {
        command.reply(crate::translations::CORE.message(self.translation_key(), &[]));
    }

    /// Returns the core catalog key used to report this error to a command caller.
    pub const fn translation_key(self) -> &'static str {
        match self {
            Self::NoMatch => "target.no_match",
            Self::EmptyFilter => "target.empty_filter",
            Self::Ambiguous => "target.ambiguous",
            Self::NotAlive => "target.not_alive",
            Self::NotDead => "target.not_dead",
            Self::NotInGame => "target.not_in_game",
            Self::Immune => "target.immune",
            Self::NotHuman => "target.not_human",
        }
    }
}

impl fmt::Display for TargetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoMatch => "No matching player found.",
            Self::EmptyFilter => "No players match this filter.",
            Self::Ambiguous => "More than one player matches; use #userid or #exact name.",
            Self::NotAlive => "The target must be alive.",
            Self::NotDead => "The target must be dead.",
            Self::NotInGame => "The player is not in game.",
            Self::Immune => "You cannot target this player.",
            Self::NotHuman => "The target must be a human player.",
        })
    }
}

impl std::error::Error for TargetError {}

/// Resolves targets now, on the game thread. Bad input returns an error; use
/// `CommandInfo::targets` to reply automatically. No list is cached between calls.
pub fn process_target_string(pattern: &str, caller: Option<&CCSPlayerController>, mut flags: TargetFlags) -> Result<Targets, TargetError> {
    let (selector, multiple) = selector(pattern, &mut flags)?;
    let caller_slot = match caller {
        Some(player) => {
            let slot = player.checked_slot().map_err(|_| TargetError::NotInGame)?;
            if !expect_api(host::is_connected(slot), "targeting::caller") {
                return Err(TargetError::NotInGame);
            }
            slot
        }
        None => -1,
    };

    if matches!(selector, Selector::Me | Selector::Aim) {
        let caller = caller.ok_or(TargetError::NoMatch)?;
        let player = if matches!(selector, Selector::Me) {
            caller.clone()
        } else {
            if !expect_api(host::is_in_game(caller_slot), "targeting::aim_caller") {
                return Err(TargetError::NotInGame);
            }
            aim_target(caller).ok_or(TargetError::NoMatch)?
        };

        filter(&player, caller_slot, flags)?;
        return Ok(smallvec::smallvec![player]);
    }

    let mut targets = Targets::new();
    for player in players::iter() {
        if !selector.matches(&player, caller_slot) {
            continue;
        }

        if multiple {
            if filter(&player, caller_slot, flags).is_ok() {
                targets.push(player);
            }
            continue;
        }

        // Resolve name ambiguity before applying immunity and life-state filters.
        if !targets.is_empty() {
            return Err(TargetError::Ambiguous);
        }

        targets.push(player);
        if matches!(selector, Selector::UserId(_) | Selector::SteamId(_)) {
            break;
        }
    }

    if targets.is_empty() {
        return Err(if multiple { TargetError::EmptyFilter } else { TargetError::NoMatch });
    }
    if !multiple {
        filter(&targets[0], caller_slot, flags)?;
    }

    Ok(targets)
}

enum Selector<'a> {
    Me,
    Aim,
    All,
    NotMe,
    Team(u8),
    Bots,
    UserId(i32),
    SteamId(u64),
    ExactName(&'a str),
    Name(Cow<'a, str>),
}

impl Selector<'_> {
    fn matches(&self, player: &CCSPlayerController, caller_slot: i32) -> bool {
        match self {
            Selector::All => true,
            Selector::NotMe => player.slot() != caller_slot,
            Selector::Team(team) => player.team_num() == *team,
            Selector::Bots => expect_api(host::is_fake_client(player.slot()), "targeting::is_fake_client"),
            Selector::UserId(id) => expect_api(host::get_userid(player.slot()), "targeting::userid") == *id,
            Selector::SteamId(id) => expect_api(host::get_steamid(player.slot()), "targeting::steam_id") == *id,
            Selector::ExactName(name) => player.player_name() == *name,
            Selector::Name(name) => name_contains(&player.player_name(), name),
            Selector::Me | Selector::Aim => unreachable!(),
        }
    }
}

fn selector<'a>(pattern: &'a str, flags: &mut TargetFlags) -> Result<(Selector<'a>, bool), TargetError> {
    if pattern.trim().is_empty() {
        return Err(TargetError::NoMatch);
    }

    if let Some(identity) = pattern.strip_prefix('#') {
        return Ok((identity_selector(identity)?, false));
    }

    if !pattern.starts_with('@') {
        let folded = if pattern.is_ascii() && !pattern.bytes().any(|byte| byte.is_ascii_uppercase()) {
            Cow::Borrowed(pattern)
        } else {
            Cow::Owned(pattern.to_lowercase())
        };
        return Ok((Selector::Name(folded), false));
    }

    if pattern.eq_ignore_ascii_case("@me") {
        return Ok((Selector::Me, false));
    }
    if pattern.eq_ignore_ascii_case("@aim") {
        return Ok((Selector::Aim, false));
    }

    let selected = match pattern {
        value if value.eq_ignore_ascii_case("@all") => Selector::All,
        value if value.eq_ignore_ascii_case("@!me") => Selector::NotMe,
        value if value.eq_ignore_ascii_case("@ct") || value.eq_ignore_ascii_case("@cts") => Selector::Team(3),
        value if value.eq_ignore_ascii_case("@t") || value.eq_ignore_ascii_case("@ts") => Selector::Team(2),
        value if value.eq_ignore_ascii_case("@spec") => Selector::Team(1),
        value if value.eq_ignore_ascii_case("@bots") => {
            if flags.contains(TargetFlags::NO_BOTS) {
                return Err(TargetError::NotHuman);
            }
            Selector::Bots
        }
        value if value.eq_ignore_ascii_case("@humans") || value.eq_ignore_ascii_case("@human") => {
            *flags |= TargetFlags::NO_BOTS;
            Selector::All
        }
        value if value.eq_ignore_ascii_case("@alive") => {
            if flags.contains(TargetFlags::DEAD) {
                return Err(TargetError::NotDead);
            }
            *flags |= TargetFlags::ALIVE;
            Selector::All
        }
        value if value.eq_ignore_ascii_case("@dead") => {
            if flags.contains(TargetFlags::ALIVE) {
                return Err(TargetError::NotAlive);
            }
            *flags |= TargetFlags::DEAD;
            Selector::All
        }
        _ => return Err(TargetError::NoMatch),
    };

    if flags.contains(TargetFlags::NO_MULTI) {
        return Err(TargetError::NoMatch);
    }

    Ok((selected, true))
}

fn identity_selector(identity: &str) -> Result<Selector<'_>, TargetError> {
    if identity.is_empty() {
        return Err(TargetError::NoMatch);
    }

    if identity.bytes().all(|byte| byte.is_ascii_digit()) {
        let value = identity.parse::<u64>().map_err(|_| TargetError::NoMatch)?;
        if let Ok(userid) = i32::try_from(value) {
            return Ok(Selector::UserId(userid));
        }

        return valid_steam_id(value)
            .then_some(Selector::SteamId(value))
            .ok_or(TargetError::NoMatch);
    }

    if identity.starts_with("STEAM_") || identity.starts_with("[U:") || identity.starts_with("[U_") {
        return steam_id(identity).map(Selector::SteamId).ok_or(TargetError::NoMatch);
    }

    Ok(Selector::ExactName(identity))
}

fn valid_steam_id(value: u64) -> bool {
    (1..=4).contains(&(value >> 56)) && (value >> 52) & 15 == 1 && (value >> 32) & 0xfffff <= 4 && value as u32 != 0
}

fn steam_id(value: &str) -> Option<u64> {
    let (universe, account) = if let Some(value) = value.strip_prefix("STEAM_") {
        let mut parts = value.split([':', '_']);
        let universe = parts.next()?.parse::<u64>().ok()?.max(1);
        let parity = parts.next()?.parse::<u32>().ok()?;
        let half = parts.next()?.parse::<u32>().ok()?;

        if parity > 1 || parts.next().is_some() {
            return None;
        }

        (universe, half.checked_mul(2)?.checked_add(parity)?)
    } else {
        let value = value.strip_prefix("[U")?.strip_suffix(']')?;
        let mut parts = value.get(1..)?.split([':', '_']);
        let universe = parts.next()?.parse::<u64>().ok()?;
        let account = parts.next()?.parse::<u32>().ok()?;

        if parts.next().is_some() {
            return None;
        }

        (universe, account)
    };

    if !(1..=4).contains(&universe) || account == 0 {
        return None;
    }

    Some((universe << 56) | (1 << 52) | (1 << 32) | u64::from(account))
}

fn name_contains(name: &str, folded: &str) -> bool {
    if name.is_ascii() {
        name.as_bytes()
            .windows(folded.len())
            .any(|part| part.eq_ignore_ascii_case(folded.as_bytes()))
    } else {
        name.to_lowercase().contains(folded)
    }
}

// Callers and candidates are validated once before filtering. These synchronous reads
// do not run plugin callbacks; slot-based host calls avoid repeatedly resolving controllers.
fn filter(player: &CCSPlayerController, caller_slot: i32, flags: TargetFlags) -> Result<(), TargetError> {
    let slot = player.slot();
    if !flags.contains(TargetFlags::CONNECTED) && !expect_api(host::is_in_game(slot), "targeting::is_in_game") {
        return Err(TargetError::NotInGame);
    }

    if player.is_hltv() || (flags.contains(TargetFlags::NO_BOTS) && expect_api(host::is_fake_client(slot), "targeting::is_fake_client")) {
        return Err(TargetError::NotHuman);
    }

    if caller_slot != -1
        && !flags.contains(TargetFlags::NO_IMMUNITY)
        && !expect_api(admin::can_target(caller_slot, slot), "targeting::can_target")
    {
        return Err(TargetError::Immune);
    }

    if flags.intersects(TargetFlags::ALIVE | TargetFlags::DEAD) {
        let life = expect_api(host::get_pawn_handle(slot), "targeting::pawn")
            .map(|handle| CBasePlayerPawn::new(SchemaObject::from_entity(handle)).life_state());
        if flags.contains(TargetFlags::ALIVE) && life != Some(0) {
            return Err(TargetError::NotAlive);
        }
        if flags.contains(TargetFlags::DEAD) && !life.is_some_and(|state| state != 0) {
            return Err(TargetError::NotDead);
        }
    }

    Ok(())
}

fn aim_target(caller: &CCSPlayerController) -> Option<CCSPlayerController> {
    let handle = expect_api(host::find_picker_entity(caller.schema()), "targeting::aim")?;
    let object = SchemaObject::from_entity(handle);
    let controller = if object.is_valid(c"CBasePlayerPawn") {
        expect_api(object.get_handle(c"CBasePlayerPawn", c"m_hController"), "targeting::aim_controller")
    } else if object.is_valid(c"CCSPlayerController") {
        handle
    } else {
        return None;
    };

    let index = expect_api(entities::ent_handle_to_index(controller), "targeting::aim_index");
    CCSPlayerController::from_slot(index - 1)
        .filter(|player| player.handle() == controller && expect_api(host::is_connected(player.slot()), "targeting::aim_connected"))
}
