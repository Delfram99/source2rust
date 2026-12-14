use source2rust_host::{admin as host, expect_api};

use super::{AccessMode, AdminFlag, AdminFlags, AdminId, GroupId, OverrideRule, OverrideType};

impl AdminId {
    pub(super) fn from_raw(value: u64) -> Option<Self> {
        (value != 0).then_some(Self(value))
    }

    /// Allocates an admin cache record; this does not authenticate or assign a player.
    #[track_caller]
    pub fn create(name: &str) -> Self {
        Self::from_raw(expect_api(host::create_admin(name), "admin.create")).expect("admin.create: cache allocation failed")
    }

    /// Looks up a record by its authentication method and identity.
    #[track_caller]
    pub fn find(method: &str, identity: &str) -> Option<Self> {
        Self::from_raw(expect_api(host::find_admin(method, identity), "admin.find"))
    }

    /// Removes this admin record and invalidates references to it; returns whether it existed.
    #[track_caller]
    pub fn remove(self) -> bool {
        expect_api(host::remove_admin(self.0), "admin.remove")
    }

    /// Copies the display name, or returns `None` if the record is unavailable.
    #[track_caller]
    pub fn name(self) -> Option<String> {
        expect_api(host::admin_name(self.0), "admin.name")
    }

    /// Binds an authentication identity; returns false if it cannot be bound.
    ///
    /// Binding is not proof that a connected player owns the identity.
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

    /// Copies the provider-managed password, if one is stored.
    #[track_caller]
    pub fn password(self) -> Option<String> {
        expect_api(host::admin_password(self.0), "admin.password")
    }

    /// Returns the record's real or effective flag bits.
    #[track_caller]
    pub fn flags(self, mode: AccessMode) -> AdminFlags {
        AdminFlags::from_bits_retain(expect_api(host::admin_flags(self.0, mode == AccessMode::Effective), "admin.flags"))
    }

    /// Tests one flag; effective root access satisfies any flag.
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
    /// Enables or disables the selected flag on this cache record.
    #[track_caller]
    pub fn set_flag(self, flag: AdminFlag, enabled: bool) {
        expect_api(host::change_admin_flags(self.0, flag.flags().bits(), enabled), "admin.set_flag");
    }

    /// Returns the cached numeric immunity level.
    #[track_caller]
    pub fn immunity(self) -> u32 {
        expect_api(host::admin_immunity(self.0), "admin.immunity")
    }

    /// Returns the previous immunity level.
    /// Sets the numeric immunity level and returns its previous value.
    #[track_caller]
    pub fn set_immunity(self, value: u32) -> u32 {
        expect_api(host::set_admin_immunity(self.0, value), "admin.set_immunity")
    }

    /// Copies flags and maximum immunity once. Returns false for duplicate inheritance.
    #[track_caller]
    pub fn inherit_group(self, group: GroupId) -> bool {
        expect_api(host::inherit_group(self.0, group.0), "admin.inherit_group")
    }

    /// Returns the number of inherited groups.
    #[track_caller]
    pub fn group_count(self) -> usize {
        expect_api(host::admin_group_count(self.0), "admin.group_count")
    }

    /// Looks up an inherited group by zero-based index.
    #[track_caller]
    pub fn group(self, index: usize) -> Option<GroupId> {
        GroupId::from_raw(expect_api(host::admin_group(self.0, index), "admin.group"))
    }

    /// Checks whether this admin can target another player under the server's immunity rules.
    /// Pass `None` for a player without an admin record.
    #[track_caller]
    pub fn can_target(self, target: Option<AdminId>) -> bool {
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

    /// Finds a group by its case-sensitive name.
    #[track_caller]
    pub fn find(name: &str) -> Option<Self> {
        Self::from_raw(expect_api(host::find_group(name), "admin.find_group"))
    }

    /// Copies the display name, or returns `None` if the record is unavailable.
    #[track_caller]
    pub fn name(self) -> Option<String> {
        expect_api(host::group_name(self.0), "admin.group_name")
    }

    /// Returns this group's literal flag bits.
    #[track_caller]
    pub fn flags(self) -> AdminFlags {
        AdminFlags::from_bits_retain(expect_api(host::group_flags(self.0), "admin.group_flags"))
    }

    /// Group flags are literal; root does not imply other group bits.
    #[track_caller]
    pub fn has_flag(self, flag: AdminFlag) -> bool {
        self.flags().contains(flag.flags())
    }

    /// Enables or disables the selected flag on this cache record.
    #[track_caller]
    pub fn set_flag(self, flag: AdminFlag, enabled: bool) {
        expect_api(
            host::change_group_flags(self.0, flag.flags().bits(), enabled),
            "admin.group_set_flag",
        );
    }

    /// Adds flag bits to the group; existing inherited admin flags are not recomputed.
    #[track_caller]
    pub fn add_flags(self, flags: AdminFlags) {
        expect_api(host::change_group_flags(self.0, flags.bits(), true), "admin.group_add_flags");
    }

    /// Removes flag bits from the group; existing inherited admin flags are not recomputed.
    #[track_caller]
    pub fn remove_flags(self, flags: AdminFlags) {
        expect_api(host::change_group_flags(self.0, flags.bits(), false), "admin.group_remove_flags");
    }

    /// Returns the cached numeric immunity level.
    #[track_caller]
    pub fn immunity(self) -> u32 {
        expect_api(host::group_immunity(self.0), "admin.group_immunity")
    }

    /// Sets the numeric immunity level and returns its previous value.
    #[track_caller]
    pub fn set_immunity(self, value: u32) -> u32 {
        expect_api(host::set_group_immunity(self.0, value), "admin.group_set_immunity")
    }

    /// Members of this group are immune to members of the supplied group.
    #[track_caller]
    pub fn add_immunity_from(self, other: GroupId) {
        expect_api(host::add_group_immunity(self.0, other.0), "admin.add_group_immunity");
    }

    /// Returns the number of explicit group-immunity relationships.
    #[track_caller]
    pub fn immunity_count(self) -> usize {
        expect_api(host::group_immunity_count(self.0), "admin.group_immunity_count")
    }

    /// Returns the group whose members cannot target this group, by zero-based index.
    #[track_caller]
    pub fn immunity_from(self, index: usize) -> Option<GroupId> {
        Self::from_raw(expect_api(host::group_immunity_at(self.0, index), "admin.group_immunity_at"))
    }

    /// Adds or replaces this group's allow/deny rule for a command or command group.
    #[track_caller]
    pub fn set_override(self, name: &str, kind: OverrideType, rule: OverrideRule) {
        expect_api(
            host::set_group_override(self.0, name, kind as u32, rule == OverrideRule::Allow),
            "admin.set_group_override",
        );
    }

    /// Returns this group's explicit rule, or `None` if there is no rule.
    #[track_caller]
    pub fn get_override(self, name: &str, kind: OverrideType) -> Option<OverrideRule> {
        expect_api(host::group_override(self.0, name, kind as u32), "admin.group_override")
            .map(|allow| if allow { OverrideRule::Allow } else { OverrideRule::Deny })
    }
}
