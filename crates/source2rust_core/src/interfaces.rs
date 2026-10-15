use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;

use source2rust_abi::{S2RInterfaceCall, S2RInterfaceDrop};

use crate::plugins::{ActivePlugin, active_plugin};

struct Interface {
    owner: usize,
    name: String,
    version: u32,
    contract: String,
    data: *mut c_void,
    call: S2RInterfaceCall,
    release: S2RInterfaceDrop,
}

#[derive(Default)]
struct Registry {
    by_name: HashMap<String, Vec<usize>>,
    // Slots are never reused: a client cannot accidentally call a new provider.
    entries: Vec<Option<Interface>>,
    unloading: HashSet<usize>,
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::default();
}

pub(crate) fn register(
    name: &str,
    version: u32,
    contract: &str,
    data: *mut c_void,
    call: S2RInterfaceCall,
    release: S2RInterfaceDrop,
) -> bool {
    let owner = active_plugin();
    if owner == 0 || name.is_empty() || contract.is_empty() {
        return false;
    }
    REGISTRY.with_borrow_mut(|registry| {
        if registry.unloading.contains(&owner) {
            return false;
        }
        if registry.by_name.get(name).is_some_and(|ids| {
            ids.iter()
                .any(|&id| registry.entries[id].as_ref().is_some_and(|entry| entry.version == version))
        }) {
            log::error!("Interface '{name}' version {version} is already registered");
            return false;
        }
        let id = registry.entries.len();
        registry.entries.push(Some(Interface {
            owner,
            name: name.into(),
            version,
            contract: contract.into(),
            data,
            call,
            release,
        }));
        registry.by_name.entry(name.into()).or_default().push(id);
        true
    })
}

pub(crate) fn find(name: &str, version: u32, contract: &str) -> usize {
    REGISTRY.with_borrow(|registry| {
        registry
            .by_name
            .get(name)
            .and_then(|ids| {
                ids.iter().copied().find(|&id| {
                    registry.entries[id]
                        .as_ref()
                        .is_some_and(|entry| entry.version == version && entry.contract == contract)
                })
            })
            .map_or(0, |id| id + 1)
    })
}

pub(crate) unsafe fn invoke(handle: usize, method: u32, arguments: *const c_void, output: *mut c_void) -> bool {
    let Some(id) = handle.checked_sub(1) else { return false };
    let entry = REGISTRY.with_borrow(|registry| {
        registry
            .entries
            .get(id)?
            .as_ref()
            .map(|entry| (entry.owner, entry.data, entry.call))
    });
    let Some((owner, data, call)) = entry else { return false };
    // No registry borrow or lock survives into plugin code; nested calls work.
    let _active = ActivePlugin::enter(owner);
    unsafe { call(data, method, arguments, output) }
}

pub(crate) fn begin_unload(owner: usize) {
    REGISTRY.with_borrow_mut(|registry| {
        registry.unloading.insert(owner);
    });
}

pub(crate) fn finish_shutdown() {
    REGISTRY.with_borrow_mut(|registry| registry.unloading.clear());
}

pub(crate) fn clear_plugin(owner: usize) {
    let removed = REGISTRY.with_borrow_mut(|registry| {
        let mut removed = Vec::new();
        for slot in &mut registry.entries {
            if slot.as_ref().is_some_and(|entry| entry.owner == owner) {
                removed.push(slot.take().unwrap());
            }
        }
        for entry in &removed {
            if let Some(ids) = registry.by_name.get_mut(&entry.name) {
                ids.retain(|&id| registry.entries[id].is_some());
                if ids.is_empty() {
                    registry.by_name.remove(&entry.name);
                }
            }
        }
        removed
    });
    let _active = ActivePlugin::enter(owner);
    for entry in removed {
        unsafe { (entry.release)(entry.data) };
    }
}

#[cfg(test)]
mod tests;
