//! In-memory admin records, groups, overrides and targeting immunity.
//!
//! # Use permissions in a plugin
//!
//! Check a named permission rather than comparing raw flag bits when server owners
//! should be able to override it:
//!
//! ```no_run
//! use source2rust_sdk::{admin::{self, AdminFlags}, players::Client};
//!
//! fn may_manage(player: Option<&Client>) -> bool {
//!     admin::check_override(player, "training.manage", AdminFlags::GENERIC)
//! }
//! ```
//!
//! `None` denotes the server console. Command registration can check access before
//! calling a handler. [`can_target`] is a separate check for immunity; having a kick
//! permission does not automatically allow targeting a more privileged player.
//!
//! # Populate the cache
//!
//! The core does not parse admin files or register admin commands. A provider plugin
//! fills the shared cache, including in `OnRebuildAdminCache`:
//!
//! ```no_run
//! use source2rust_sdk::admin::{AccessMode, AdminFlags, AdminId, GroupId};
//!
//! fn create_moderator_record() -> AdminId {
//!     let group = GroupId::find("moderators")
//!         .or_else(|| GroupId::create("moderators"))
//!         .expect("create moderators group");
//!     group.add_flags(AdminFlags::GENERIC | AdminFlags::KICK);
//!     group.set_immunity(10);
//!
//!     let admin = AdminId::create("Moderator");
//!     admin.set_flags(AdminFlags::empty(), AccessMode::Real);
//!     admin.inherit_group(group);
//!     // A provider binds a verified identity before assigning this record.
//!     admin
//! }
//! ```
//!
//! # Flags, groups and overrides
//!
//! - [`AdminFlag`] is one flag index; [`AdminFlags`] is a bit set. Default letters
//!   follow SourceMod (`a` through `t`, with `z` for root); mappings can be changed.
//! - Real flags belong to the admin record. Effective flags include inherited
//!   permissions. Group inheritance copies flags and maximum immunity once; later
//!   changes to a group do not automatically recompute existing admin records.
//! - Global overrides replace a command or command group's required flags.
//!   Group overrides grant or deny access for members of that group.
//! - Numeric immunity uses [`ImmunityMode`]; group-specific immunity is separate.
//!
//! # Cache lifetime
//!
//! All providers share the cache. Loading, unloading or reloading one plugin leaves
//! existing records in place until the next map or an explicit rebuild. To refresh
//! all providers mid-map, call [`dump_cache`] for `Overrides` and then `Groups`
//! with `rebuild` set to `true`.
//!
//! IDs are shared references, not owning Rust handles. Dropping an [`AdminId`] or
//! [`GroupId`] does not remove a record. Clearing Groups also clears Admins and
//! invalidates their IDs. Providers must rebuild assignments after a cache rebuild.
//! Temporary player assignments are released when replaced or disconnected.
//! All cache operations require the game thread; host failures panic in SDK wrappers.

mod records;

use source2rust_host::{admin as host, expect_api};

use crate::players::{Client, Player};

pub use source2rust_abi::RSAdminCachePart as AdminCachePart;

bitflags::bitflags! {
    /// SourceMod AdminFlag bit positions. Root is bit 14, custom flags start at bit 15.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
    pub struct AdminFlags: u32 {
        /// Reserved slot access; default flag letter `a`.
        const RESERVATION = 1 << 0;
        /// General admin access; default flag letter `b`.
        const GENERIC = 1 << 1;
        /// Kick permission; default flag letter `c`.
        const KICK = 1 << 2;
        /// Ban permission; default flag letter `d`.
        const BAN = source2rust_abi::ADMIN_FLAG_BAN;
        /// Unban permission; default flag letter `e`.
        const UNBAN = 1 << 4;
        /// Slay permission; default flag letter `f`.
        const SLAY = 1 << 5;
        /// Map change permission; default flag letter `g`.
        const CHANGEMAP = 1 << 6;
        /// ConVar modification permission; default flag letter `h`.
        const CONVARS = 1 << 7;
        /// Configuration execution permission; default flag letter `i`.
        const CONFIG = 1 << 8;
        /// Admin chat permission; default flag letter `j`.
        const CHAT = 1 << 9;
        /// Vote permission; default flag letter `k`.
        const VOTE = 1 << 10;
        /// Server password permission; default flag letter `l`.
        const PASSWORD = 1 << 11;
        /// Remote console permission; default flag letter `m`.
        const RCON = 1 << 12;
        /// Cheat-related permission; default flag letter `n`.
        const CHEATS = 1 << 13;
        /// Root access, bypassing ordinary flag requirements; default flag letter `z`.
        const ROOT = source2rust_abi::ADMIN_FLAG_ROOT;
        /// Provider-defined custom permission 1; default flag letter `o`.
        const CUSTOM1 = 1 << 15;
        /// Provider-defined custom permission 2; default flag letter `p`.
        const CUSTOM2 = 1 << 16;
        /// Provider-defined custom permission 3; default flag letter `q`.
        const CUSTOM3 = 1 << 17;
        /// Provider-defined custom permission 4; default flag letter `r`.
        const CUSTOM4 = 1 << 18;
        /// Provider-defined custom permission 5; default flag letter `s`.
        const CUSTOM5 = 1 << 19;
        /// Provider-defined custom permission 6; default flag letter `t`.
        const CUSTOM6 = 1 << 20;
    }
}

/// Single flag index, matching SourceMod's AdminFlag enumeration.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdminFlag {
    /// Reserved slot access; default flag letter `a`.
    Reservation = 0,
    /// General admin access; default flag letter `b`.
    Generic = 1,
    /// Kick permission; default flag letter `c`.
    Kick = 2,
    /// Ban permission; default flag letter `d`.
    Ban = 3,
    /// Unban permission; default flag letter `e`.
    Unban = 4,
    /// Slay permission; default flag letter `f`.
    Slay = 5,
    /// Map change permission; default flag letter `g`.
    ChangeMap = 6,
    /// ConVar modification permission; default flag letter `h`.
    ConVars = 7,
    /// Configuration execution permission; default flag letter `i`.
    Config = 8,
    /// Admin chat permission; default flag letter `j`.
    Chat = 9,
    /// Vote permission; default flag letter `k`.
    Vote = 10,
    /// Server password permission; default flag letter `l`.
    Password = 11,
    /// Remote console permission; default flag letter `m`.
    Rcon = 12,
    /// Cheat-related permission; default flag letter `n`.
    Cheats = 13,
    /// Root access, bypassing ordinary flag requirements; default flag letter `z`.
    Root = 14,
    /// Provider-defined custom permission 1; default flag letter `o`.
    Custom1 = 15,
    /// Provider-defined custom permission 2; default flag letter `p`.
    Custom2 = 16,
    /// Provider-defined custom permission 3; default flag letter `q`.
    Custom3 = 17,
    /// Provider-defined custom permission 4; default flag letter `r`.
    Custom4 = 18,
    /// Provider-defined custom permission 5; default flag letter `s`.
    Custom5 = 19,
    /// Provider-defined custom permission 6; default flag letter `t`.
    Custom6 = 20,
}

impl AdminFlag {
    /// All supported flag indices in bit order.
    pub const ALL: [Self; 21] = [
        Self::Reservation,
        Self::Generic,
        Self::Kick,
        Self::Ban,
        Self::Unban,
        Self::Slay,
        Self::ChangeMap,
        Self::ConVars,
        Self::Config,
        Self::Chat,
        Self::Vote,
        Self::Password,
        Self::Rcon,
        Self::Cheats,
        Self::Root,
        Self::Custom1,
        Self::Custom2,
        Self::Custom3,
        Self::Custom4,
        Self::Custom5,
        Self::Custom6,
    ];
    /// Converts this flag index to a single-bit set.
    pub const fn flags(self) -> AdminFlags {
        AdminFlags::from_bits_retain(1 << self as u32)
    }

    /// SourceMod flag names, including "cvars" and "changemap".
    pub const fn name(self) -> &'static str {
        [
            "reservation",
            "generic",
            "kick",
            "ban",
            "unban",
            "slay",
            "changemap",
            "cvars",
            "config",
            "chat",
            "vote",
            "password",
            "rcon",
            "cheats",
            "root",
            "custom1",
            "custom2",
            "custom3",
            "custom4",
            "custom5",
            "custom6",
        ][self as usize]
    }

    /// Finds an exact SourceMod flag name; names are case-sensitive.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|flag| flag.name() == name)
    }
}

/// Selects directly assigned or effective admin flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessMode {
    /// Flags stored directly on the admin record.
    Real,
    /// Flags used for access, including flags copied from groups.
    Effective,
}

#[repr(u32)]
/// Whether an override addresses one command or a command group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverrideType {
    /// Override a command or named permission.
    Command = 1,
    /// Override a command group.
    CommandGroup = 2,
}

/// A group-specific permission decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverrideRule {
    /// Deny access through this group rule.
    Deny,
    /// Grant access through this group rule.
    Allow,
}

/// SourceMod immunity modes: levels disabled, higher level, equal or higher,
/// and equal or higher except when both levels are zero.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImmunityMode {
    /// Disable numeric level comparisons; group immunity still applies.
    None = 0,
    /// Protect targets with a strictly higher immunity level.
    Higher = 1,
    /// Protect targets with an equal or higher immunity level.
    EqualOrHigher = 2,
    /// Protect equal or higher levels unless both levels are zero.
    EqualOrHigherExceptZero = 3,
}

/// A shared cache record, not an owning handle. Call `remove` to delete it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AdminId(u64);

/// A shared group record. Clearing the group cache invalidates its IDs and all admin IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GroupId(u64);

/// Registers a provider authentication method; returns whether registration succeeded.
#[track_caller]
pub fn create_auth_method(name: &str) -> bool {
    expect_api(host::create_auth_method(name), "admin.create_auth_method")
}

/// Clearing Groups also clears Admins. Rebuild dispatches OnRebuildAdminCache synchronously.
#[track_caller]
pub fn dump_cache(part: AdminCachePart, rebuild: bool) {
    expect_api(host::dump_cache(part as u32, rebuild), "admin.dump_cache");
}

/// Replaces the global required flags for a command or command group.
#[track_caller]
pub fn set_override(name: &str, kind: OverrideType, flags: AdminFlags) {
    expect_api(host::set_override(name, kind as u32, flags.bits()), "admin.set_override");
}

/// Returns a global flag override, or `None` when no override exists.
#[track_caller]
pub fn get_override(name: &str, kind: OverrideType) -> Option<AdminFlags> {
    expect_api(host::get_override(name, kind as u32), "admin.get_override").map(AdminFlags::from_bits_retain)
}

/// Removes a global override so registered/default requirements apply again.
#[track_caller]
pub fn unset_override(name: &str, kind: OverrideType) {
    expect_api(host::unset_override(name, kind as u32), "admin.unset_override");
}

/// Returns the current numeric-immunity comparison policy.
#[track_caller]
pub fn immunity_mode() -> ImmunityMode {
    match expect_api(host::immunity_mode(), "admin.immunity_mode") {
        0 => ImmunityMode::None,
        1 => ImmunityMode::Higher,
        2 => ImmunityMode::EqualOrHigher,
        _ => ImmunityMode::EqualOrHigherExceptZero,
    }
}

/// Changes the numeric-immunity policy used by target checks.
#[track_caller]
pub fn set_immunity_mode(mode: ImmunityMode) {
    expect_api(host::set_immunity_mode(mode as u32), "admin.set_immunity_mode");
}

/// Changes the letter mapping used when parsing flag strings.
#[track_caller]
pub fn set_flag_char(flag: AdminFlag, letter: u8) {
    expect_api(host::set_flag_char(flag as u32, letter), "admin.set_flag_char");
}

/// Looks up the flag currently mapped to this byte.
#[track_caller]
pub fn find_flag(letter: u8) -> Option<AdminFlag> {
    AdminFlag::ALL
        .get(expect_api(host::find_flag(letter), "admin.find_flag") as usize)
        .copied()
}

/// Returns the byte mapped to this flag, or `None` if unmapped.
#[track_caller]
pub fn flag_char(flag: AdminFlag) -> Option<u8> {
    let letter = expect_api(host::flag_char(flag as u32), "admin.flag_char");
    (letter != 0).then_some(letter)
}

/// Reads valid letters up to the first unknown letter, like SourceMod ReadFlagString.
#[track_caller]
pub fn read_flags(text: &str) -> AdminFlags {
    read_flags_with_length(text).0
}

/// Also returns the number of bytes consumed, so a provider can reject malformed input.
#[track_caller]
pub fn read_flags_with_length(text: &str) -> (AdminFlags, usize) {
    let (flags, consumed) = expect_api(host::read_flags(text), "admin.read_flags");
    (AdminFlags::from_bits_retain(flags), consumed)
}

/// Returns the valid player's assigned admin record, if any.
#[track_caller]
pub fn get_player_admin(player: &impl Player) -> Option<AdminId> {
    AdminId::from_raw(expect_api(
        player.checked_slot().and_then(host::get_player_admin),
        "admin.get_player_admin",
    ))
}

/// Temporary records are removed when the assignment is replaced or the player disconnects.
#[track_caller]
pub fn set_player_admin(player: &impl Player, admin: Option<AdminId>, temporary: bool) {
    expect_api(
        player
            .checked_slot()
            .and_then(|slot| host::set_player_admin(slot, admin.map_or(0, |id| id.0), temporary)),
        "admin.set_player_admin",
    );
}

/// Whether the player has an admin record; this does not test any specific permission.
#[track_caller]
pub fn is_admin(player: &impl Player) -> bool {
    get_player_admin(player).is_some()
}

/// Returns the player's effective flag bits.
#[track_caller]
pub fn get_flags(player: &impl Player) -> AdminFlags {
    AdminFlags::from_bits_retain(expect_api(
        player.checked_slot().and_then(|slot| host::player_flags(slot, true)),
        "admin.get_flags",
    ))
}

/// Returns the player's directly assigned flag bits.
#[track_caller]
pub fn get_real_flags(player: &impl Player) -> AdminFlags {
    AdminFlags::from_bits_retain(expect_api(
        player.checked_slot().and_then(|slot| host::player_flags(slot, false)),
        "admin.get_real_flags",
    ))
}

/// Like SetUserFlagBits, creates a temporary record if necessary and sets effective flags.
#[track_caller]
pub fn set_flags(player: &impl Player, flags: AdminFlags) {
    expect_api(
        player.checked_slot().and_then(|slot| host::set_player_flags(slot, flags.bits())),
        "admin.set_flags",
    );
}

/// Adds effective player flags, creating a temporary admin record if necessary.
#[track_caller]
pub fn add_flags(player: &impl Player, flags: AdminFlags) {
    expect_api(
        player
            .checked_slot()
            .and_then(|slot| host::change_player_flags(slot, flags.bits(), true)),
        "admin.add_flags",
    );
}

/// Removes effective player flags.
#[track_caller]
pub fn remove_flags(player: &impl Player, flags: AdminFlags) {
    expect_api(
        player
            .checked_slot()
            .and_then(|slot| host::change_player_flags(slot, flags.bits(), false)),
        "admin.remove_flags",
    );
}

/// Tests all required bits, with root bypass. This does not evaluate named overrides.
#[track_caller]
pub fn check_flags(player: &impl Player, required: AdminFlags) -> bool {
    let flags = get_flags(player);
    flags.contains(AdminFlags::ROOT) || flags.contains(required)
}

/// Tests any requested bit, with root bypass; an empty requirement is false without root.
#[track_caller]
pub fn check_any_flag(player: &impl Player, required: AdminFlags) -> bool {
    let flags = get_flags(player);
    flags.contains(AdminFlags::ROOT) || flags.intersects(required)
}

/// Checks registered command requirements, global overrides and inherited group rules.
#[track_caller]
pub fn check_access_for<P: Player>(player: Option<&P>, command: &str, default_flags: AdminFlags) -> bool {
    access(player, command, default_flags, false)
}

/// Checks a custom permission without using registered command requirements.
#[track_caller]
pub fn check_override_for<P: Player>(player: Option<&P>, name: &str, default_flags: AdminFlags) -> bool {
    access(player, name, default_flags, true)
}

#[track_caller]
fn access<P: Player>(player: Option<&P>, name: &str, flags: AdminFlags, override_only: bool) -> bool {
    let slot = expect_api(player.map_or(Ok(-1), Player::checked_slot), "admin.check_access");
    expect_api(host::check_access(slot, name, flags.bits(), override_only), "admin.check_access")
}

/// Checks numeric and group immunity for two valid players; `None` is the server console.
#[track_caller]
pub fn can_target<P: Player>(source: Option<&P>, target: &P) -> bool {
    let source = expect_api(source.map_or(Ok(-1), Player::checked_slot), "admin.can_target");
    expect_api(
        target.checked_slot().and_then(|target| host::can_target(source, target)),
        "admin.can_target",
    )
}

/// Rechecks verified Steam identities; explicit existing assignments take precedence.
#[track_caller]
pub fn recheck_player(player: &impl Player) -> bool {
    expect_api(player.checked_slot().and_then(host::recheck_player), "admin.recheck_player")
}

/// Rechecks connected players against verified identities, preserving explicit assignments.
#[track_caller]
pub fn recheck_players() {
    expect_api(host::recheck_players(), "admin.recheck_players");
}

/// Checks command access for a schema-independent client; None denotes the server.
#[track_caller]
pub fn check_access(player: Option<&Client>, command: &str, default_flags: AdminFlags) -> bool {
    check_access_for(player, command, default_flags)
}

/// Checks a custom permission for a schema-independent client.
#[track_caller]
pub fn check_override(player: Option<&Client>, name: &str, default_flags: AdminFlags) -> bool {
    check_override_for(player, name, default_flags)
}
