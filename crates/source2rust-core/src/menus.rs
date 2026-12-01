use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::plugins::{ActivePlugin, active_plugin};

struct Owner {
    plugin: usize,
    controller: i32,
    close: unsafe extern "C" fn(i32, i32),
}

#[derive(Default)]
struct Menus {
    owners: BTreeMap<i32, Owner>,
    clearing: bool,
}

thread_local! {
    static MENUS: RefCell<Menus> = RefCell::default();
}

pub(crate) fn acquire(slot: i32, controller: i32, close: unsafe extern "C" fn(i32, i32)) -> bool {
    let plugin = active_plugin();
    if !crate::plugins::can_register(plugin) || slot < 0 || controller == -1 || MENUS.with_borrow(|menus| menus.clearing) {
        return false;
    }

    if MENUS.with_borrow(|menus| {
        menus
            .owners
            .get(&slot)
            .is_some_and(|owner| owner.plugin == plugin && owner.controller == controller)
    }) {
        return true;
    }

    let previous = MENUS.with_borrow_mut(|menus| menus.owners.remove(&slot));
    if let Some(previous) = previous {
        let _active = ActivePlugin::enter(previous.plugin);
        unsafe { (previous.close)(slot, previous.controller) };
    }

    MENUS.with_borrow_mut(|menus| {
        // A close callback may have opened another menu. Keep the newer request.
        if let std::collections::btree_map::Entry::Vacant(entry) = menus.owners.entry(slot) {
            entry.insert(Owner { plugin, controller, close });
            true
        } else {
            false
        }
    })
}

pub(crate) fn release(slot: i32, controller: i32) {
    MENUS.with_borrow_mut(|menus| {
        if menus
            .owners
            .get(&slot)
            .is_some_and(|owner| owner.plugin == active_plugin() && owner.controller == controller)
        {
            menus.owners.remove(&slot);
        }
    });
}

pub(crate) fn clear_plugin(plugin: usize) {
    MENUS.with_borrow_mut(|menus| menus.clearing = true);

    loop {
        let next = MENUS.with_borrow_mut(|menus| {
            let slot = *menus.owners.iter().find(|(_, owner)| owner.plugin == plugin)?.0;
            menus.owners.remove(&slot).map(|owner| (slot, owner))
        });
        let Some((slot, owner)) = next else { break };
        let _active = ActivePlugin::enter(plugin);
        unsafe { (owner.close)(slot, owner.controller) };
    }

    MENUS.with_borrow_mut(|menus| menus.clearing = false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    thread_local! {
        static CLOSED: Cell<usize> = const { Cell::new(0) };
    }

    unsafe extern "C" fn close(slot: i32, controller: i32) {
        CLOSED.set(active_plugin());
        release(slot, controller);
    }

    unsafe extern "C" fn close_during_unload(slot: i32, controller: i32) {
        assert!(!acquire(slot, controller, close));
        unsafe { close(slot, controller) };
    }

    #[test]
    fn replacement_restores_owner_context_and_unload_rejects_new_menus() {
        let _first = ActivePlugin::enter(1);
        assert!(acquire(0, 100, close));
        {
            let _second = ActivePlugin::enter(2);
            assert!(acquire(0, 100, close_during_unload));
            assert_eq!(CLOSED.get(), 1);
            assert_eq!(active_plugin(), 2);
        }
        release(0, 100);
        assert!(MENUS.with_borrow(|menus| menus.owners.contains_key(&0)));
        clear_plugin(1);
        assert!(MENUS.with_borrow(|menus| menus.owners.contains_key(&0)));
        clear_plugin(2);
        assert_eq!(CLOSED.get(), 2);
        assert!(MENUS.with_borrow(|menus| menus.owners.is_empty()));
    }
}
