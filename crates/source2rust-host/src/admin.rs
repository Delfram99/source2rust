use crate::{ApiError, host};

fn success(value: bool) -> Result<(), ApiError> {
    if value { Ok(()) } else { Err(ApiError::AdminOperationFailed) }
}

pub fn create_admin(name: &str) -> Result<u64, ApiError> {
    let function = host::admin_api()?.create_admin.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(name, |name| Ok(unsafe { function(name.as_ptr()) }))
}

pub fn remove_admin(id: u64) -> Result<bool, ApiError> {
    let function = host::admin_api()?.remove_admin.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(id) })
}

pub fn create_auth_method(name: &str) -> Result<bool, ApiError> {
    let function = host::admin_api()?.create_auth_method.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(name, |name| Ok(unsafe { function(name.as_ptr()) }))
}

pub fn bind_identity(id: u64, method: &str, identity: &str) -> Result<bool, ApiError> {
    let function = host::admin_api()?.bind_identity.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(method, |method| {
        host::with_c_str(identity, |identity| Ok(unsafe { function(id, method.as_ptr(), identity.as_ptr()) }))
    })
}

pub fn find_admin(method: &str, identity: &str) -> Result<u64, ApiError> {
    let function = host::admin_api()?.find_admin.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(method, |method| {
        host::with_c_str(identity, |identity| Ok(unsafe { function(method.as_ptr(), identity.as_ptr()) }))
    })
}

pub fn admin_name(id: u64) -> Result<Option<String>, ApiError> {
    let function = host::admin_api()?.admin_name.ok_or(ApiError::FunctionNotAvailable)?;
    let pointer = unsafe { function(id) };

    if pointer.is_null() {
        Ok(None)
    } else {
        Ok(Some(unsafe { host::string_from_c_ptr(pointer) }.into_owned()))
    }
}

pub fn admin_password(id: u64) -> Result<Option<String>, ApiError> {
    let function = host::admin_api()?.admin_password.ok_or(ApiError::FunctionNotAvailable)?;
    let pointer = unsafe { function(id) };

    if pointer.is_null() {
        Ok(None)
    } else {
        Ok(Some(unsafe { host::string_from_c_ptr(pointer) }.into_owned()))
    }
}

pub fn set_admin_password(id: u64, password: Option<&str>) -> Result<(), ApiError> {
    let function = host::admin_api()?.set_admin_password.ok_or(ApiError::FunctionNotAvailable)?;
    let call = |password| success(unsafe { function(id, password) });

    match password {
        Some(value) => host::with_c_str(value, |value| call(value.as_ptr())),
        None => call(std::ptr::null()),
    }
}

pub fn admin_flags(id: u64, effective: bool) -> Result<u32, ApiError> {
    let function = host::admin_api()?.admin_flags.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(id, effective) })
}

pub fn set_admin_flags(id: u64, flags: u32, effective: bool) -> Result<(), ApiError> {
    let function = host::admin_api()?.set_admin_flags.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(id, flags, effective) })
}

pub fn change_admin_flags(id: u64, flags: u32, enabled: bool) -> Result<(), ApiError> {
    let function = host::admin_api()?.change_admin_flags.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(id, flags, enabled) })
}

pub fn admin_immunity(id: u64) -> Result<u32, ApiError> {
    let function = host::admin_api()?.admin_immunity.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(id) })
}

pub fn set_admin_immunity(id: u64, value: u32) -> Result<u32, ApiError> {
    let function = host::admin_api()?.set_admin_immunity.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(id, value) })
}

pub fn inherit_group(id: u64, group: u64) -> Result<bool, ApiError> {
    let function = host::admin_api()?.inherit_group.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(id, group) })
}

pub fn admin_group_count(id: u64) -> Result<usize, ApiError> {
    let function = host::admin_api()?.admin_group_count.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(id) })
}

pub fn admin_group(id: u64, index: usize) -> Result<u64, ApiError> {
    let function = host::admin_api()?.admin_group.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(id, index) })
}

pub fn create_group(name: &str) -> Result<u64, ApiError> {
    let function = host::admin_api()?.create_group.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(name, |name| Ok(unsafe { function(name.as_ptr()) }))
}

pub fn find_group(name: &str) -> Result<u64, ApiError> {
    let function = host::admin_api()?.find_group.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(name, |name| Ok(unsafe { function(name.as_ptr()) }))
}

pub fn group_name(id: u64) -> Result<Option<String>, ApiError> {
    let function = host::admin_api()?.group_name.ok_or(ApiError::FunctionNotAvailable)?;
    let pointer = unsafe { function(id) };

    if pointer.is_null() {
        Ok(None)
    } else {
        Ok(Some(unsafe { host::string_from_c_ptr(pointer) }.into_owned()))
    }
}

pub fn group_flags(id: u64) -> Result<u32, ApiError> {
    let function = host::admin_api()?.group_flags.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(id) })
}

pub fn change_group_flags(id: u64, flags: u32, enabled: bool) -> Result<(), ApiError> {
    let function = host::admin_api()?.change_group_flags.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(id, flags, enabled) })
}

pub fn group_immunity(id: u64) -> Result<u32, ApiError> {
    let function = host::admin_api()?.group_immunity.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(id) })
}

pub fn set_group_immunity(id: u64, value: u32) -> Result<u32, ApiError> {
    let function = host::admin_api()?.set_group_immunity.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(id, value) })
}

pub fn add_group_immunity(id: u64, other: u64) -> Result<(), ApiError> {
    let function = host::admin_api()?.add_group_immunity.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(id, other) })
}

pub fn group_immunity_count(id: u64) -> Result<usize, ApiError> {
    let function = host::admin_api()?.group_immunity_count.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(id) })
}

pub fn group_immunity_at(id: u64, index: usize) -> Result<u64, ApiError> {
    let function = host::admin_api()?.group_immunity_at.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(id, index) })
}

pub fn set_group_override(id: u64, name: &str, kind: u32, allow: bool) -> Result<(), ApiError> {
    let function = host::admin_api()?.set_group_override.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(name, |name| success(unsafe { function(id, name.as_ptr(), kind, allow) }))
}

pub fn group_override(id: u64, name: &str, kind: u32) -> Result<Option<bool>, ApiError> {
    let function = host::admin_api()?.group_override.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(name, |name| {
        let mut out = Default::default();
        Ok(unsafe { function(id, name.as_ptr(), kind, &mut out) }.then_some(out))
    })
}

pub fn set_override(name: &str, kind: u32, flags: u32) -> Result<(), ApiError> {
    let function = host::admin_api()?.set_override.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(name, |name| success(unsafe { function(name.as_ptr(), kind, flags) }))
}

pub fn get_override(name: &str, kind: u32) -> Result<Option<u32>, ApiError> {
    let function = host::admin_api()?.get_override.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(name, |name| {
        let mut out = Default::default();
        Ok(unsafe { function(name.as_ptr(), kind, &mut out) }.then_some(out))
    })
}

pub fn unset_override(name: &str, kind: u32) -> Result<(), ApiError> {
    let function = host::admin_api()?.unset_override.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(name, |name| success(unsafe { function(name.as_ptr(), kind) }))
}

pub fn get_player_admin(slot: i32) -> Result<u64, ApiError> {
    let function = host::admin_api()?.get_player_admin.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn set_player_admin(slot: i32, id: u64, temporary: bool) -> Result<(), ApiError> {
    let function = host::admin_api()?.set_player_admin.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(slot, id, temporary) })
}

pub fn player_flags(slot: i32, effective: bool) -> Result<u32, ApiError> {
    let function = host::admin_api()?.player_flags.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot, effective) })
}

pub fn set_player_flags(slot: i32, flags: u32) -> Result<(), ApiError> {
    let function = host::admin_api()?.set_player_flags.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(slot, flags) })
}

pub fn change_player_flags(slot: i32, flags: u32, enabled: bool) -> Result<(), ApiError> {
    let function = host::admin_api()?.change_player_flags.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(slot, flags, enabled) })
}

pub fn recheck_player(slot: i32) -> Result<bool, ApiError> {
    let function = host::admin_api()?.recheck_player.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(slot) })
}

pub fn recheck_players() -> Result<(), ApiError> {
    let function = host::admin_api()?.recheck_players.ok_or(ApiError::FunctionNotAvailable)?;
    unsafe { function() };
    Ok(())
}

pub fn dump_cache(part: u32, rebuild: bool) -> Result<(), ApiError> {
    let function = host::admin_api()?.dump_cache.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(part, rebuild) })
}

pub fn immunity_mode() -> Result<u32, ApiError> {
    let function = host::admin_api()?.immunity_mode.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function() })
}

pub fn set_immunity_mode(mode: u32) -> Result<(), ApiError> {
    let function = host::admin_api()?.set_immunity_mode.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(mode) })
}

pub fn set_flag_char(flag: u32, letter: u8) -> Result<(), ApiError> {
    let function = host::admin_api()?.set_flag_char.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(flag, letter) })
}

pub fn find_flag(letter: u8) -> Result<i32, ApiError> {
    let function = host::admin_api()?.find_flag.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(letter) })
}

pub fn flag_char(flag: u32) -> Result<u8, ApiError> {
    let function = host::admin_api()?.flag_char.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(flag) })
}

pub fn read_flags(value: &str) -> Result<(u32, usize), ApiError> {
    let function = host::admin_api()?.read_flags.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(value, |value| {
        let mut consumed = 0;
        let flags = unsafe { function(value.as_ptr(), &mut consumed) };
        Ok((flags, consumed))
    })
}

pub fn check_access(slot: i32, command: &str, flags: u32, override_only: bool) -> Result<bool, ApiError> {
    let function = host::admin_api()?.check_access.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(command, |command| {
        Ok(unsafe { function(slot, command.as_ptr(), flags, override_only) })
    })
}

pub fn can_admin_target(source: u64, target: u64) -> Result<bool, ApiError> {
    let function = host::admin_api()?.can_admin_target.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(source, target) })
}

pub fn can_target(source: i32, target: i32) -> Result<bool, ApiError> {
    let function = host::admin_api()?.can_target.ok_or(ApiError::FunctionNotAvailable)?;
    Ok(unsafe { function(source, target) })
}
