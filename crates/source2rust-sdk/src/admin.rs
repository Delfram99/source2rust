//! In-memory admin records, groups, command overrides and targeting immunity.
//!
//! Providers populate this cache in `OnRebuildAdminCache`. The core does not read
//! admin files or register administrative commands. `None` denotes the server console
//! in access checks. Cache IDs become invalid when their cache part is cleared.

use crate::players::{Client, Player};
pub use source2rust_abi::S2RAdminCachePart as AdminCachePart;
use source2rust_host::{admin as host, expect_api};

bitflags::bitflags! {
    /// SourceMod AdminFlag bit positions. Root is bit 14, custom flags start at bit 15.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
    pub struct AdminFlags: u32 {
        const RESERVATION = 1 << 0;
        const GENERIC = 1 << 1;
        const KICK = 1 << 2;
        const BAN = source2rust_abi::ADMIN_FLAG_BAN;
        const UNBAN = 1 << 4;
        const SLAY = 1 << 5;
        const CHANGEMAP = 1 << 6;
        const CONVARS = 1 << 7;
        const CONFIG = 1 << 8;
        const CHAT = 1 << 9;
        const VOTE = 1 << 10;
        const PASSWORD = 1 << 11;
        const RCON = 1 << 12;
        const CHEATS = 1 << 13;
        const ROOT = source2rust_abi::ADMIN_FLAG_ROOT;
        const CUSTOM1 = 1 << 15;
        const CUSTOM2 = 1 << 16;
        const CUSTOM3 = 1 << 17;
        const CUSTOM4 = 1 << 18;
        const CUSTOM5 = 1 << 19;
        const CUSTOM6 = 1 << 20;
    }
}

/// Single flag index, matching SourceMod's AdminFlag enumeration.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdminFlag {
    Reservation = 0,
    Generic = 1,
    Kick = 2,
    Ban = 3,
    Unban = 4,
    Slay = 5,
    ChangeMap = 6,
    ConVars = 7,
    Config = 8,
    Chat = 9,
    Vote = 10,
    Password = 11,
    Rcon = 12,
    Cheats = 13,
    Root = 14,
    Custom1 = 15,
    Custom2 = 16,
    Custom3 = 17,
    Custom4 = 18,
    Custom5 = 19,
    Custom6 = 20,
}
impl AdminFlag {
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

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|flag| flag.name() == name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessMode {
    Real,
    Effective,
}
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverrideType {
    Command = 1,
    CommandGroup = 2,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverrideRule {
    Deny,
    Allow,
}
/// SourceMod immunity modes: levels disabled, higher level, equal or higher,
/// and equal or higher except when both levels are zero.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImmunityMode {
    None = 0,
    Higher = 1,
    EqualOrHigher = 2,
    EqualOrHigherExceptZero = 3,
}

/// A shared cache record, not an owning handle. Call `remove` to delete it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AdminId(u64);
/// A shared group record. Clearing the group cache invalidates its IDs and all admin IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GroupId(u64);

impl AdminId {
    fn from_raw(value: u64) -> Option<Self> {
        (value != 0).then_some(Self(value))
    }

    #[track_caller]
    pub fn create(name: &str) -> Self {
        Self::from_raw(expect_api(host::create_admin(name), "admin.create")).expect("admin.create: cache allocation failed")
    }
    #[track_caller]
    pub fn find(method: &str, identity: &str) -> Option<Self> {
        Self::from_raw(expect_api(host::find_admin(method, identity), "admin.find"))
    }
    #[track_caller]
    pub fn remove(self) -> bool {
        expect_api(host::remove_admin(self.0), "admin.remove")
    }
    #[track_caller]
    pub fn name(self) -> Option<String> {
        expect_api(host::admin_name(self.0), "admin.name")
    }
    #[track_caller]
    pub fn bind_identity(self, method: &str, identity: &str) -> bool {
        expect_api(host::bind_identity(self.0, method, identity), "admin.bind_identity")
    }
    /// Password storage for authentication providers; this does not check a player's password.
    /// None or an empty string removes the password.
    #[track_caller]
    pub fn set_password(self, password: Option<&str>) {
        expect_api(host::set_admin_password(self.0, password), "admin.set_password");
    }
    #[track_caller]
    pub fn password(self) -> Option<String> {
        expect_api(host::admin_password(self.0), "admin.password")
    }
    #[track_caller]
    pub fn flags(self, mode: AccessMode) -> AdminFlags {
        AdminFlags::from_bits_retain(expect_api(host::admin_flags(self.0, mode == AccessMode::Effective), "admin.flags"))
    }
    #[track_caller]
    pub fn has_flag(self, flag: AdminFlag, mode: AccessMode) -> bool {
        let flags = self.flags(mode);
        (mode == AccessMode::Effective && flags.contains(AdminFlags::ROOT)) || flags.contains(flag.flags())
    }
    /// Setting real flags also replaces effective flags, as in SourceMod.
    #[track_caller]
    pub fn set_flags(self, flags: AdminFlags, mode: AccessMode) {
        expect_api(
            host::set_admin_flags(self.0, flags.bits(), mode == AccessMode::Effective),
            "admin.set_flags",
        );
    }
    /// Changes both real and effective bits, as in SourceMod SetAdminFlag.
    #[track_caller]
    pub fn set_flag(self, flag: AdminFlag, enabled: bool) {
        expect_api(host::change_admin_flags(self.0, flag.flags().bits(), enabled), "admin.set_flag");
    }
    #[track_caller]
    pub fn immunity(self) -> u32 {
        expect_api(host::admin_immunity(self.0), "admin.immunity")
    }
    /// Returns the previous immunity level.
    #[track_caller]
    pub fn set_immunity(self, value: u32) -> u32 {
        expect_api(host::set_admin_immunity(self.0, value), "admin.set_immunity")
    }
    /// Copies flags and maximum immunity once. Returns false for duplicate inheritance.
    #[track_caller]
    pub fn inherit_group(self, group: GroupId) -> bool {
        expect_api(host::inherit_group(self.0, group.0), "admin.inherit_group")
    }
    #[track_caller]
    pub fn group_count(self) -> usize {
        expect_api(host::admin_group_count(self.0), "admin.group_count")
    }
    #[track_caller]
    pub fn group(self, index: usize) -> Option<GroupId> {
        GroupId::from_raw(expect_api(host::admin_group(self.0, index), "admin.group"))
    }
    /// A missing target admin means a player without an admin record.
    #[track_caller]
    pub fn can_target<P: Player>(self, target: Option<AdminId>) -> bool {
        expect_api(
            host::can_admin_target(self.0, target.map_or(0, |value| value.0)),
            "admin.can_target",
        )
    }
}

impl GroupId {
    fn from_raw(value: u64) -> Option<Self> {
        (value != 0).then_some(Self(value))
    }
    /// Returns None if this case-sensitive group name already exists.
    #[track_caller]
    pub fn create(name: &str) -> Option<Self> {
        Self::from_raw(expect_api(host::create_group(name), "admin.create_group"))
    }
    #[track_caller]
    pub fn find(name: &str) -> Option<Self> {
        Self::from_raw(expect_api(host::find_group(name), "admin.find_group"))
    }
    #[track_caller]
    pub fn name(self) -> Option<String> {
        expect_api(host::group_name(self.0), "admin.group_name")
    }
    #[track_caller]
    pub fn flags(self) -> AdminFlags {
        AdminFlags::from_bits_retain(expect_api(host::group_flags(self.0), "admin.group_flags"))
    }

    /// Group flags are literal; root does not imply other group bits.
    #[track_caller]
    pub fn has_flag(self, flag: AdminFlag) -> bool {
        self.flags().contains(flag.flags())
    }
    #[track_caller]
    pub fn set_flag(self, flag: AdminFlag, enabled: bool) {
        expect_api(
            host::change_group_flags(self.0, flag.flags().bits(), enabled),
            "admin.group_set_flag",
        );
    }
    #[track_caller]
    pub fn add_flags(self, flags: AdminFlags) {
        expect_api(host::change_group_flags(self.0, flags.bits(), true), "admin.group_add_flags");
    }
    #[track_caller]
    pub fn remove_flags(self, flags: AdminFlags) {
        expect_api(host::change_group_flags(self.0, flags.bits(), false), "admin.group_remove_flags");
    }
    #[track_caller]
    pub fn immunity(self) -> u32 {
        expect_api(host::group_immunity(self.0), "admin.group_immunity")
    }
    #[track_caller]
    pub fn set_immunity(self, value: u32) -> u32 {
        expect_api(host::set_group_immunity(self.0, value), "admin.group_set_immunity")
    }
    /// Members of this group are immune to members of the supplied group.
    #[track_caller]
    pub fn add_immunity_from(self, other: GroupId) {
        expect_api(host::add_group_immunity(self.0, other.0), "admin.add_group_immunity");
    }
    #[track_caller]
    pub fn immunity_count(self) -> usize {
        expect_api(host::group_immunity_count(self.0), "admin.group_immunity_count")
    }
    #[track_caller]
    pub fn immunity_from(self, index: usize) -> Option<GroupId> {
        Self::from_raw(expect_api(host::group_immunity_at(self.0, index), "admin.group_immunity_at"))
    }
    #[track_caller]
    pub fn set_override(self, name: &str, kind: OverrideType, rule: OverrideRule) {
        expect_api(
            host::set_group_override(self.0, name, kind as u32, rule == OverrideRule::Allow),
            "admin.set_group_override",
        );
    }
    #[track_caller]
    pub fn get_override(self, name: &str, kind: OverrideType) -> Option<OverrideRule> {
        expect_api(host::group_override(self.0, name, kind as u32), "admin.group_override")
            .map(|allow| if allow { OverrideRule::Allow } else { OverrideRule::Deny })
    }
}

#[track_caller]
pub fn create_auth_method(name: &str) -> bool {
    expect_api(host::create_auth_method(name), "admin.create_auth_method")
}
/// Clearing Groups also clears Admins. Rebuild dispatches OnRebuildAdminCache synchronously.
#[track_caller]
pub fn dump_cache(part: AdminCachePart, rebuild: bool) {
    expect_api(host::dump_cache(part as u32, rebuild), "admin.dump_cache");
}
#[track_caller]
pub fn set_override(name: &str, kind: OverrideType, flags: AdminFlags) {
    expect_api(host::set_override(name, kind as u32, flags.bits()), "admin.set_override");
}
#[track_caller]
pub fn get_override(name: &str, kind: OverrideType) -> Option<AdminFlags> {
    expect_api(host::get_override(name, kind as u32), "admin.get_override").map(AdminFlags::from_bits_retain)
}
#[track_caller]
pub fn unset_override(name: &str, kind: OverrideType) {
    expect_api(host::unset_override(name, kind as u32), "admin.unset_override");
}
#[track_caller]
pub fn immunity_mode() -> ImmunityMode {
    match expect_api(host::immunity_mode(), "admin.immunity_mode") {
        0 => ImmunityMode::None,
        1 => ImmunityMode::Higher,
        2 => ImmunityMode::EqualOrHigher,
        _ => ImmunityMode::EqualOrHigherExceptZero,
    }
}
#[track_caller]
pub fn set_immunity_mode(mode: ImmunityMode) {
    expect_api(host::set_immunity_mode(mode as u32), "admin.set_immunity_mode");
}
#[track_caller]
pub fn set_flag_char(flag: AdminFlag, letter: u8) {
    expect_api(host::set_flag_char(flag as u32, letter), "admin.set_flag_char");
}
#[track_caller]
pub fn find_flag(letter: u8) -> Option<AdminFlag> {
    AdminFlag::ALL
        .get(expect_api(host::find_flag(letter), "admin.find_flag") as usize)
        .copied()
}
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
#[track_caller]
pub fn is_admin(player: &impl Player) -> bool {
    get_player_admin(player).is_some()
}
#[track_caller]
pub fn get_flags(player: &impl Player) -> AdminFlags {
    AdminFlags::from_bits_retain(expect_api(
        player.checked_slot().and_then(|slot| host::player_flags(slot, true)),
        "admin.get_flags",
    ))
}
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
#[track_caller]
pub fn add_flags(player: &impl Player, flags: AdminFlags) {
    expect_api(
        player
            .checked_slot()
            .and_then(|slot| host::change_player_flags(slot, flags.bits(), true)),
        "admin.add_flags",
    );
}
#[track_caller]
pub fn remove_flags(player: &impl Player, flags: AdminFlags) {
    expect_api(
        player
            .checked_slot()
            .and_then(|slot| host::change_player_flags(slot, flags.bits(), false)),
        "admin.remove_flags",
    );
}
#[track_caller]
pub fn check_flags(player: &impl Player, required: AdminFlags) -> bool {
    let flags = get_flags(player);
    flags.contains(AdminFlags::ROOT) || flags.contains(required)
}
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
