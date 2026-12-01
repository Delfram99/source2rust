use core::ffi::c_char;

pub const IFACE_ADMIN: &[u8] = b"RSAdminApi\0";

/// Portion of the admin cache rebuilt by provider plugins.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RSAdminCachePart {
    /// Global command and command-group flag overrides.
    Overrides = 0,
    /// Group records; clearing this part also invalidates admin records.
    Groups = 1,
    /// Individual admin records and player assignments.
    Admins = 2,
}

/// Admin and group records, command overrides and access checks.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSAdminApi {
    pub create_admin: Option<unsafe extern "C" fn(name: *const c_char) -> u64>,
    pub remove_admin: Option<unsafe extern "C" fn(id: u64) -> bool>,
    pub create_auth_method: Option<unsafe extern "C" fn(name: *const c_char) -> bool>,
    pub bind_identity: Option<unsafe extern "C" fn(id: u64, method: *const c_char, identity: *const c_char) -> bool>,
    pub find_admin: Option<unsafe extern "C" fn(method: *const c_char, identity: *const c_char) -> u64>,
    pub admin_name: Option<unsafe extern "C" fn(id: u64) -> *const c_char>,
    pub admin_password: Option<unsafe extern "C" fn(id: u64) -> *const c_char>,
    pub set_admin_password: Option<unsafe extern "C" fn(id: u64, password: *const c_char) -> bool>,

    pub admin_flags: Option<unsafe extern "C" fn(id: u64, effective: bool) -> u32>,
    pub set_admin_flags: Option<unsafe extern "C" fn(id: u64, flags: u32, effective: bool) -> bool>,
    pub change_admin_flags: Option<unsafe extern "C" fn(id: u64, flags: u32, enabled: bool) -> bool>,
    pub admin_immunity: Option<unsafe extern "C" fn(id: u64) -> u32>,
    pub set_admin_immunity: Option<unsafe extern "C" fn(id: u64, value: u32) -> u32>,

    pub inherit_group: Option<unsafe extern "C" fn(id: u64, group: u64) -> bool>,
    pub admin_group_count: Option<unsafe extern "C" fn(id: u64) -> usize>,
    pub admin_group: Option<unsafe extern "C" fn(id: u64, index: usize) -> u64>,

    pub create_group: Option<unsafe extern "C" fn(name: *const c_char) -> u64>,
    pub find_group: Option<unsafe extern "C" fn(name: *const c_char) -> u64>,
    pub group_name: Option<unsafe extern "C" fn(id: u64) -> *const c_char>,
    pub group_flags: Option<unsafe extern "C" fn(id: u64) -> u32>,
    pub change_group_flags: Option<unsafe extern "C" fn(id: u64, flags: u32, enabled: bool) -> bool>,
    pub group_immunity: Option<unsafe extern "C" fn(id: u64) -> u32>,
    pub set_group_immunity: Option<unsafe extern "C" fn(id: u64, value: u32) -> u32>,
    pub add_group_immunity: Option<unsafe extern "C" fn(id: u64, other: u64) -> bool>,
    pub group_immunity_count: Option<unsafe extern "C" fn(id: u64) -> usize>,
    pub group_immunity_at: Option<unsafe extern "C" fn(id: u64, index: usize) -> u64>,

    pub set_group_override: Option<unsafe extern "C" fn(id: u64, name: *const c_char, kind: u32, allow: bool) -> bool>,
    pub group_override: Option<unsafe extern "C" fn(id: u64, name: *const c_char, kind: u32, out: *mut bool) -> bool>,
    pub set_override: Option<unsafe extern "C" fn(name: *const c_char, kind: u32, flags: u32) -> bool>,
    pub get_override: Option<unsafe extern "C" fn(name: *const c_char, kind: u32, out: *mut u32) -> bool>,
    pub unset_override: Option<unsafe extern "C" fn(name: *const c_char, kind: u32) -> bool>,

    pub get_player_admin: Option<unsafe extern "C" fn(slot: i32) -> u64>,
    pub set_player_admin: Option<unsafe extern "C" fn(slot: i32, id: u64, temporary: bool) -> bool>,
    pub player_flags: Option<unsafe extern "C" fn(slot: i32, effective: bool) -> u32>,
    pub set_player_flags: Option<unsafe extern "C" fn(slot: i32, flags: u32) -> bool>,
    pub change_player_flags: Option<unsafe extern "C" fn(slot: i32, flags: u32, enabled: bool) -> bool>,
    pub recheck_player: Option<unsafe extern "C" fn(slot: i32) -> bool>,
    pub recheck_players: Option<unsafe extern "C" fn()>,

    pub dump_cache: Option<unsafe extern "C" fn(part: u32, rebuild: bool) -> bool>,
    pub immunity_mode: Option<unsafe extern "C" fn() -> u32>,
    pub set_immunity_mode: Option<unsafe extern "C" fn(mode: u32) -> bool>,

    pub set_flag_char: Option<unsafe extern "C" fn(flag: u32, letter: u8) -> bool>,
    pub find_flag: Option<unsafe extern "C" fn(letter: u8) -> i32>,
    pub flag_char: Option<unsafe extern "C" fn(flag: u32) -> u8>,
    pub read_flags: Option<unsafe extern "C" fn(value: *const c_char, consumed: *mut usize) -> u32>,

    pub check_access: Option<unsafe extern "C" fn(slot: i32, command: *const c_char, flags: u32, override_only: bool) -> bool>,
    pub can_admin_target: Option<unsafe extern "C" fn(source: u64, target: u64) -> bool>,
    pub can_target: Option<unsafe extern "C" fn(source: i32, target: i32) -> bool>,
}
