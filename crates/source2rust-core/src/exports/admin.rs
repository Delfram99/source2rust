use crate::{admin, dispatch::listener_dispatch, plugins::ActivePlugin};
use source2rust_abi::{LISTENER_ON_REBUILD_ADMIN_CACHE, S2RAdminCachePart};
use source2rust_runtime::panic_guard;
use std::ffi::{CStr, c_char};

unsafe fn text<'a>(value: *const c_char) -> Option<&'a str> {
    if value.is_null() {
        None
    } else {
        unsafe { CStr::from_ptr(value) }.to_str().ok()
    }
}

fn notify_rebuild(part: S2RAdminCachePart) {
    let listeners = listener_dispatch::snapshot(LISTENER_ON_REBUILD_ADMIN_CACHE);
    for (callback, owner) in listeners {
        if !listener_dispatch::contains(LISTENER_ON_REBUILD_ADMIN_CACHE, callback, owner) {
            continue;
        }
        let _active = ActivePlugin::enter(owner);
        let function: unsafe extern "C" fn(S2RAdminCachePart) = unsafe { std::mem::transmute(callback) };
        unsafe { function(part) };
    }
}

pub(crate) fn rebuild_all() {
    s2r_admin_dump_cache(S2RAdminCachePart::Overrides as u32, true);
    s2r_admin_dump_cache(S2RAdminCachePart::Groups as u32, true);
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_rebuild_cache() {
    panic_guard::catch_or_default("admin.rebuild_cache", rebuild_all)
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_dump_cache(part: u32, rebuild: bool) -> bool {
    panic_guard::catch_or_default("admin.dump_cache", || {
        if !admin::clear_cache(part) {
            return false;
        }
        if rebuild {
            match part {
                0 => notify_rebuild(S2RAdminCachePart::Overrides),
                1 => {
                    notify_rebuild(S2RAdminCachePart::Groups);
                    // Like SourceMod, admin records created in the group phase are discarded.
                    admin::clear_cache(S2RAdminCachePart::Admins as u32);
                    notify_rebuild(S2RAdminCachePart::Admins);
                    admin::recheck_players();
                }
                2 => {
                    notify_rebuild(S2RAdminCachePart::Admins);
                    admin::recheck_players();
                }
                _ => unreachable!(),
            }
        }
        true
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_connect(slot: i32, fake: bool) {
    panic_guard::catch_or_default("admin.connect", || admin::connect(slot, fake))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_authenticate(slot: i32, steam_id: u64) {
    panic_guard::catch_or_default("admin.authenticate", || admin::authenticate(slot, steam_id))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_disconnect(slot: i32) {
    panic_guard::catch_or_default("admin.disconnect", || admin::disconnect(slot))
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8 for this synchronous call.
/// A null group means a custom permission or an unregistered command.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_check_access(slot: i32, command: *const c_char, group: *const c_char, flags: u32) -> bool {
    panic_guard::catch_or_default("admin.check_access", || {
        let Some(command) = (unsafe { text(command) }) else { return false };
        let group = if group.is_null() {
            None
        } else {
            let Some(group) = (unsafe { text(group) }) else { return false };
            Some(group)
        };
        admin::check_access(slot, command, group, flags)
    })
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_create_admin(name: *const c_char) -> u64 {
    panic_guard::catch_or_default("admin.create_admin", || {
        let Some(name) = (unsafe { text(name) }) else { return 0 };
        admin::create_admin(name)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_remove_admin(id: u64) -> bool {
    panic_guard::catch_or_default("admin.remove_admin", || admin::remove_admin(id))
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_create_auth_method(name: *const c_char) -> bool {
    panic_guard::catch_or_default("admin.create_auth_method", || {
        let Some(name) = (unsafe { text(name) }) else { return false };
        admin::create_auth_method(name)
    })
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_bind_identity(id: u64, method: *const c_char, identity: *const c_char) -> bool {
    panic_guard::catch_or_default("admin.bind_identity", || {
        let Some(method) = (unsafe { text(method) }) else { return false };
        let Some(identity) = (unsafe { text(identity) }) else {
            return false;
        };
        admin::bind_identity(id, method, identity)
    })
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_find_admin(method: *const c_char, identity: *const c_char) -> u64 {
    panic_guard::catch_or_default("admin.find_admin", || {
        let Some(method) = (unsafe { text(method) }) else { return 0 };
        let Some(identity) = (unsafe { text(identity) }) else { return 0 };
        admin::find_admin(method, identity)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_admin_name(id: u64) -> *const c_char {
    panic_guard::catch_or_default("admin.admin_name", || admin::admin_name(id))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_admin_password(id: u64) -> *const c_char {
    panic_guard::catch_or_default("admin.admin_password", || admin::admin_password(id))
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_set_admin_password(id: u64, password: *const c_char) -> bool {
    panic_guard::catch_or_default("admin.set_admin_password", || {
        let password = if password.is_null() {
            None
        } else {
            let Some(value) = (unsafe { text(password) }) else { return false };
            Some(value)
        };
        admin::set_admin_password(id, password)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_admin_flags(id: u64, effective: bool) -> u32 {
    panic_guard::catch_or_default("admin.admin_flags", || admin::admin_flags(id, effective))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_set_admin_flags(id: u64, flags: u32, effective: bool) -> bool {
    panic_guard::catch_or_default("admin.set_admin_flags", || admin::set_admin_flags(id, flags, effective))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_change_admin_flags(id: u64, flags: u32, enabled: bool) -> bool {
    panic_guard::catch_or_default("admin.change_admin_flags", || admin::change_admin_flags(id, flags, enabled))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_admin_immunity(id: u64) -> u32 {
    panic_guard::catch_or_default("admin.admin_immunity", || admin::admin_immunity(id))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_set_admin_immunity(id: u64, value: u32) -> u32 {
    panic_guard::catch_or_default("admin.set_admin_immunity", || admin::set_admin_immunity(id, value))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_inherit_group(id: u64, group: u64) -> bool {
    panic_guard::catch_or_default("admin.inherit_group", || admin::inherit_group(id, group))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_admin_group_count(id: u64) -> usize {
    panic_guard::catch_or_default("admin.admin_group_count", || admin::admin_group_count(id))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_admin_group(id: u64, index: usize) -> u64 {
    panic_guard::catch_or_default("admin.admin_group", || admin::admin_group(id, index))
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_create_group(name: *const c_char) -> u64 {
    panic_guard::catch_or_default("admin.create_group", || {
        let Some(name) = (unsafe { text(name) }) else { return 0 };
        admin::create_group(name)
    })
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_find_group(name: *const c_char) -> u64 {
    panic_guard::catch_or_default("admin.find_group", || {
        let Some(name) = (unsafe { text(name) }) else { return 0 };
        admin::find_group(name)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_group_name(id: u64) -> *const c_char {
    panic_guard::catch_or_default("admin.group_name", || admin::group_name(id))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_group_flags(id: u64) -> u32 {
    panic_guard::catch_or_default("admin.group_flags", || admin::group_flags(id))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_change_group_flags(id: u64, flags: u32, enabled: bool) -> bool {
    panic_guard::catch_or_default("admin.change_group_flags", || admin::change_group_flags(id, flags, enabled))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_group_immunity(id: u64) -> u32 {
    panic_guard::catch_or_default("admin.group_immunity", || admin::group_immunity(id))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_set_group_immunity(id: u64, value: u32) -> u32 {
    panic_guard::catch_or_default("admin.set_group_immunity", || admin::set_group_immunity(id, value))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_add_group_immunity(id: u64, other: u64) -> bool {
    panic_guard::catch_or_default("admin.add_group_immunity", || admin::add_group_immunity(id, other))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_group_immunity_count(id: u64) -> usize {
    panic_guard::catch_or_default("admin.group_immunity_count", || admin::group_immunity_count(id))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_group_immunity_at(id: u64, index: usize) -> u64 {
    panic_guard::catch_or_default("admin.group_immunity_at", || admin::group_immunity_at(id, index))
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_set_group_override(id: u64, name: *const c_char, kind: u32, allow: bool) -> bool {
    panic_guard::catch_or_default("admin.set_group_override", || {
        let Some(name) = (unsafe { text(name) }) else { return false };
        admin::set_group_override(id, name, kind, allow)
    })
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_group_override(id: u64, name: *const c_char, kind: u32, out: *mut bool) -> bool {
    panic_guard::catch_or_default("admin.group_override", || {
        let Some(name) = (unsafe { text(name) }) else { return false };
        let (Some(value), Some(out)) = (admin::group_override(id, name, kind), unsafe { out.as_mut() }) else {
            return false;
        };
        *out = value;
        true
    })
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_set_override(name: *const c_char, kind: u32, flags: u32) -> bool {
    panic_guard::catch_or_default("admin.set_override", || {
        let Some(name) = (unsafe { text(name) }) else { return false };
        admin::set_override(name, kind, flags)
    })
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_get_override(name: *const c_char, kind: u32, out: *mut u32) -> bool {
    panic_guard::catch_or_default("admin.get_override", || {
        let Some(name) = (unsafe { text(name) }) else { return false };
        let (Some(value), Some(out)) = (admin::get_override(name, kind), unsafe { out.as_mut() }) else {
            return false;
        };
        *out = value;
        true
    })
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_unset_override(name: *const c_char, kind: u32) -> bool {
    panic_guard::catch_or_default("admin.unset_override", || {
        let Some(name) = (unsafe { text(name) }) else { return false };
        admin::unset_override(name, kind)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_get_player_admin(slot: i32) -> u64 {
    panic_guard::catch_or_default("admin.get_player_admin", || admin::get_player_admin(slot))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_set_player_admin(slot: i32, id: u64, temporary: bool) -> bool {
    panic_guard::catch_or_default("admin.set_player_admin", || admin::set_player_admin(slot, id, temporary))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_player_flags(slot: i32, effective: bool) -> u32 {
    panic_guard::catch_or_default("admin.player_flags", || admin::player_flags(slot, effective))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_set_player_flags(slot: i32, flags: u32) -> bool {
    panic_guard::catch_or_default("admin.set_player_flags", || admin::set_player_flags(slot, flags))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_change_player_flags(slot: i32, flags: u32, enabled: bool) -> bool {
    panic_guard::catch_or_default("admin.change_player_flags", || admin::change_player_flags(slot, flags, enabled))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_recheck_player(slot: i32) -> bool {
    panic_guard::catch_or_default("admin.recheck_player", || admin::recheck_player(slot))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_recheck_players() {
    panic_guard::catch_or_default("admin.recheck_players", admin::recheck_players)
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_immunity_mode() -> u32 {
    panic_guard::catch_or_default("admin.immunity_mode", admin::immunity_mode)
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_set_immunity_mode(mode: u32) -> bool {
    panic_guard::catch_or_default("admin.set_immunity_mode", || admin::set_immunity_mode(mode))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_set_flag_char(flag: u32, letter: u8) -> bool {
    panic_guard::catch_or_default("admin.set_flag_char", || admin::set_flag_char(flag, letter))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_find_flag(letter: u8) -> i32 {
    panic_guard::catch_or_default("admin.find_flag", || admin::find_flag(letter))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_flag_char(flag: u32) -> u8 {
    panic_guard::catch_or_default("admin.flag_char", || admin::flag_char(flag))
}

/// # Safety
/// Strings must be valid NUL-terminated UTF-8; output pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_admin_read_flags(value: *const c_char, consumed: *mut usize) -> u32 {
    panic_guard::catch_or_default("admin.read_flags", || {
        let Some(value) = (unsafe { text(value) }) else { return 0 };
        let (flags, length) = admin::read_flags(value);
        if let Some(consumed) = unsafe { consumed.as_mut() } {
            *consumed = length;
        }
        flags
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_can_admin_target(source: u64, target: u64) -> bool {
    panic_guard::catch_or_default("admin.can_admin_target", || admin::can_admin_target(source, target))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_admin_can_target(source: i32, target: i32) -> bool {
    panic_guard::catch_or_default("admin.can_target", || admin::can_target(source, target))
}
