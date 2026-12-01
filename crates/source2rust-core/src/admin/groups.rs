use std::ffi::CString;

use source2rust_abi::ADMIN_FLAGS_ALL;

use super::{Group, STATE};

pub(crate) fn create_group(name: &str) -> u64 {
    let Ok(value) = CString::new(name) else { return 0 };

    STATE.with_borrow_mut(|state| {
        if state.group_names.contains_key(name) {
            return 0;
        }

        let id = state.allocate_id();
        state.groups.insert(
            id,
            Group {
                name: value,
                ..Group::default()
            },
        );
        state.group_names.insert(name.into(), id);
        id
    })
}

pub(crate) fn find_group(name: &str) -> u64 {
    STATE.with_borrow(|state| state.group_names.get(name).copied().unwrap_or(0))
}

pub(crate) fn group_name(id: u64) -> *const std::ffi::c_char {
    STATE.with_borrow(|state| state.groups.get(&id).map_or(std::ptr::null(), |group| group.name.as_ptr()))
}

pub(crate) fn group_flags(id: u64) -> u32 {
    STATE.with_borrow(|state| state.groups.get(&id).map_or(0, |group| group.flags))
}

pub(crate) fn change_group_flags(id: u64, flags: u32, enabled: bool) -> bool {
    if flags & !ADMIN_FLAGS_ALL != 0 {
        return false;
    }

    STATE.with_borrow_mut(|state| {
        let Some(group) = state.groups.get_mut(&id) else { return false };

        // SourceMod updates the group; existing admins keep their inherited snapshot.
        if enabled {
            group.flags |= flags;
        } else {
            group.flags &= !flags;
        }
        true
    })
}

pub(crate) fn group_immunity(id: u64) -> u32 {
    STATE.with_borrow(|state| state.groups.get(&id).map_or(0, |group| group.immunity))
}

pub(crate) fn set_group_immunity(id: u64, value: u32) -> u32 {
    STATE.with_borrow_mut(|state| {
        state
            .groups
            .get_mut(&id)
            .map_or(0, |group| std::mem::replace(&mut group.immunity, value))
    })
}

pub(crate) fn add_group_immunity(id: u64, other: u64) -> bool {
    STATE.with_borrow_mut(|state| {
        if !state.groups.contains_key(&other) {
            return false;
        }

        let Some(group) = state.groups.get_mut(&id) else { return false };

        if !group.immunity_from.contains(&other) {
            group.immunity_from.push(other);
        }
        true
    })
}

pub(crate) fn group_immunity_count(id: u64) -> usize {
    STATE.with_borrow(|state| state.groups.get(&id).map_or(0, |group| group.immunity_from.len()))
}

pub(crate) fn group_immunity_at(id: u64, index: usize) -> u64 {
    STATE.with_borrow(|state| {
        state
            .groups
            .get(&id)
            .and_then(|group| group.immunity_from.get(index))
            .copied()
            .unwrap_or(0)
    })
}

pub(crate) fn set_group_override(id: u64, name: &str, kind: u32, allow: bool) -> bool {
    STATE.with_borrow_mut(|state| {
        let Some(map) = state.groups.get_mut(&id).and_then(|group| group.overrides.map_mut(kind)) else {
            return false;
        };

        map.insert(name.into(), allow);
        true
    })
}

pub(crate) fn group_override(id: u64, name: &str, kind: u32) -> Option<bool> {
    STATE.with_borrow(|state| state.groups.get(&id)?.overrides.map(kind)?.get(name).copied())
}
