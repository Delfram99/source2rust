use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;

use source2rust_abi::{RSInterfaceCall, RSInterfaceDrop};

use crate::plugins::{ActivePlugin, active_plugin};

struct Interface {
    owner: usize,
    version: u32,
    contract: String,
    data: *mut c_void,
    call: RSInterfaceCall,
    release: RSInterfaceDrop,
}

#[derive(Default)]
struct Registry {
    by_name: HashMap<String, Vec<usize>>,
    entries: HashMap<usize, Interface>,
    // Zero is invalid. Never reuse a handle held by a previous provider's clients.
    last_id: usize,
    unloading: HashSet<usize>,
}

impl Registry {
    fn resolve(&self, id: usize) -> Option<&Interface> {
        let entry = self.entries.get(&id)?;
        // Only the provider itself may use its services during on_unload.
        (!self.unloading.contains(&entry.owner) || entry.owner == active_plugin()).then_some(entry)
    }
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::default();
}

pub(crate) fn register(
    name: &str,
    version: u32,
    contract: &str,
    data: *mut c_void,
    call: RSInterfaceCall,
    release: RSInterfaceDrop,
) -> bool {
    let owner = active_plugin();
    if owner == 0 || name.is_empty() || contract.is_empty() {
        return false;
    }

    REGISTRY.with_borrow_mut(|registry| {
        if registry.unloading.contains(&owner) {
            return false;
        }

        if registry
            .by_name
            .get(name)
            .is_some_and(|ids| ids.iter().any(|id| registry.entries[id].version == version))
        {
            log::error!("Interface '{name}' version {version} is already registered");
            return false;
        }

        let Some(id) = registry.last_id.checked_add(1) else {
            log::error!("Interface IDs exhausted");
            return false;
        };
        registry.last_id = id;
        let entry = Interface {
            owner,
            version,
            contract: contract.into(),
            data,
            call,
            release,
        };
        registry.entries.insert(id, entry);
        registry.by_name.entry(name.into()).or_default().push(id);
        true
    })
}

pub(crate) fn find(name: &str, version: u32, contract: &str) -> usize {
    REGISTRY
        .with_borrow(|registry| {
            registry.by_name.get(name)?.iter().copied().find(|&id| {
                registry
                    .resolve(id)
                    .is_some_and(|entry| entry.version == version && entry.contract == contract)
            })
        })
        .unwrap_or(0)
}

pub(crate) unsafe fn invoke(handle: usize, method: u32, arguments: *const c_void, output: *mut c_void) -> bool {
    let entry = REGISTRY.with_borrow(|registry| registry.resolve(handle).map(|entry| (entry.owner, entry.data, entry.call)));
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

pub(crate) fn is_unloading(owner: usize) -> bool {
    REGISTRY.with_borrow(|registry| registry.unloading.contains(&owner))
}

pub(crate) fn finish_shutdown() {
    REGISTRY.with_borrow_mut(|registry| registry.unloading.clear());
}

pub(crate) fn finish_unload(owner: usize) {
    REGISTRY.with_borrow_mut(|registry| {
        registry.unloading.remove(&owner);
    });
}

pub(crate) fn clear_plugin(owner: usize) {
    let mut removed = REGISTRY.with_borrow_mut(|registry| {
        let removed: Vec<_> = registry.entries.extract_if(|_, entry| entry.owner == owner).collect();
        if !removed.is_empty() {
            registry.by_name.retain(|_, ids| {
                ids.retain(|id| registry.entries.contains_key(id));
                !ids.is_empty()
            });
        }
        removed
    });

    // Preserve registration order when running provider destructors.
    removed.sort_unstable_by_key(|(id, _)| *id);
    let _active = ActivePlugin::enter(owner);
    for (_, entry) in removed {
        unsafe { (entry.release)(entry.data) };
    }
}

#[cfg(test)]
mod tests;
