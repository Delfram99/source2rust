use std::ffi::CString;

use source2rust_abi::ADMIN_FLAGS_ALL;

use super::{Admin, STATE, identity};

pub(crate) fn create_admin(name: &str) -> u64 {
    let Ok(name) = CString::new(name) else { return 0 };

    STATE.with_borrow_mut(|state| {
        let id = state.allocate_id();
        state.admins.insert(id, Admin { name, ..Admin::default() });
        id
    })
}

pub(crate) fn remove_admin(id: u64) -> bool {
    STATE.with_borrow_mut(|state| state.remove_admin(id))
}

pub(crate) fn create_auth_method(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }

    STATE.with_borrow_mut(|state| {
        state.identities.entry(name.into()).or_default();
        true
    })
}

pub(crate) fn bind_identity(id: u64, method: &str, identity: &str) -> bool {
    let Some(identity) = identity::normalize(method, identity) else {
        return false;
    };

    STATE.with_borrow_mut(|state| {
        let (Some(admin), Some(identities)) = (state.admins.get_mut(&id), state.identities.get_mut(method)) else {
            return false;
        };

        if identities.contains_key(identity.as_ref()) {
            return false;
        }

        identities.insert(identity.to_string(), id);
        admin.identities.push((method.into(), identity.into_owned()));
        true
    })
}

pub(crate) fn find_admin(method: &str, identity: &str) -> u64 {
    let Some(identity) = identity::normalize(method, identity) else {
        return 0;
    };

    STATE.with_borrow(|state| {
        state
            .identities
            .get(method)
            .and_then(|ids| ids.get(identity.as_ref()))
            .copied()
            .unwrap_or(0)
    })
}

pub(crate) fn admin_name(id: u64) -> *const std::ffi::c_char {
    STATE.with_borrow(|state| state.admins.get(&id).map_or(std::ptr::null(), |admin| admin.name.as_ptr()))
}

pub(crate) fn admin_password(id: u64) -> *const std::ffi::c_char {
    STATE.with_borrow(|state| {
        state
            .admins
            .get(&id)
            .and_then(|admin| admin.password.as_ref())
            .map_or(std::ptr::null(), |password| password.as_ptr())
    })
}

pub(crate) fn set_admin_password(id: u64, password: Option<&str>) -> bool {
    let password = match password.filter(|value| !value.is_empty()).map(CString::new).transpose() {
        Ok(value) => value,
        Err(_) => return false,
    };

    STATE.with_borrow_mut(|state| {
        let Some(admin) = state.admins.get_mut(&id) else { return false };

        admin.password = password;
        true
    })
}

pub(crate) fn admin_flags(id: u64, effective: bool) -> u32 {
    STATE.with_borrow(|state| {
        state
            .admins
            .get(&id)
            .map_or(0, |admin| if effective { admin.flags } else { admin.real_flags })
    })
}

pub(crate) fn set_admin_flags(id: u64, flags: u32, effective: bool) -> bool {
    if flags & !ADMIN_FLAGS_ALL != 0 {
        return false;
    }

    STATE.with_borrow_mut(|state| {
        let Some(admin) = state.admins.get_mut(&id) else { return false };

        if !effective {
            admin.real_flags = flags;
        }
        admin.flags = flags;
        true
    })
}

pub(crate) fn change_admin_flags(id: u64, flags: u32, enabled: bool) -> bool {
    if flags & !ADMIN_FLAGS_ALL != 0 {
        return false;
    }

    STATE.with_borrow_mut(|state| {
        let Some(admin) = state.admins.get_mut(&id) else { return false };

        if enabled {
            admin.real_flags |= flags;
            admin.flags |= flags;
        } else {
            admin.real_flags &= !flags;
            admin.flags &= !flags;
        }
        true
    })
}

pub(crate) fn admin_immunity(id: u64) -> u32 {
    STATE.with_borrow(|state| state.admins.get(&id).map_or(0, |admin| admin.immunity))
}

pub(crate) fn set_admin_immunity(id: u64, value: u32) -> u32 {
    STATE.with_borrow_mut(|state| {
        state
            .admins
            .get_mut(&id)
            .map_or(0, |admin| std::mem::replace(&mut admin.immunity, value))
    })
}

pub(crate) fn inherit_group(id: u64, group: u64) -> bool {
    STATE.with_borrow_mut(|state| {
        let (Some(admin), Some(data)) = (state.admins.get_mut(&id), state.groups.get(&group)) else {
            return false;
        };

        if admin.groups.contains(&group) {
            return false;
        }

        admin.groups.push(group);
        admin.flags |= data.flags;
        admin.immunity = admin.immunity.max(data.immunity);
        true
    })
}

pub(crate) fn admin_group_count(id: u64) -> usize {
    STATE.with_borrow(|state| state.admins.get(&id).map_or(0, |admin| admin.groups.len()))
}

pub(crate) fn admin_group(id: u64, index: usize) -> u64 {
    STATE.with_borrow(|state| {
        state
            .admins
            .get(&id)
            .and_then(|admin| admin.groups.get(index))
            .copied()
            .unwrap_or(0)
    })
}
