use source2rust_abi::ADMIN_FLAGS_ALL;

use super::{Admin, Client, STATE, State, admin_flags, change_admin_flags, set_admin_flags};

impl State {
    fn detach(&mut self, slot: usize) {
        let client = &mut self.clients[slot];
        let old = client.admin;
        let temporary = client.temporary;

        client.admin = 0;
        client.temporary = false;

        if temporary {
            self.remove_admin(old);
        }
    }

    fn recheck(&mut self, slot: i32) -> bool {
        let Some(client) = self.client(slot) else { return false };

        // Existing assignments, including those made by providers, take precedence.
        if client.admin != 0 || client.fake || client.steam_id == 0 {
            return false;
        }

        let identity = (client.steam_id as u32).to_string();
        let id = self
            .identities
            .get("steam")
            .and_then(|ids| ids.get(&identity))
            .copied()
            .unwrap_or(0);

        if self.admins.get(&id).is_some_and(|admin| admin.password.is_none()) {
            self.clients[slot as usize].admin = id;
            return true;
        }
        false
    }

    fn ensure_player_admin(&mut self, slot: i32) -> Option<u64> {
        let client = self.client(slot)?;
        if client.admin != 0 {
            return Some(client.admin);
        }

        let id = self.allocate_id();
        self.admins.insert(id, Admin::default());

        let client = &mut self.clients[slot as usize];
        client.admin = id;
        client.temporary = true;
        Some(id)
    }
}

pub(crate) fn connect(slot: i32, fake: bool) {
    let Ok(index) = usize::try_from(slot) else { return };
    STATE.with_borrow_mut(|state| {
        if state.clients.len() <= index {
            state.clients.resize_with(index + 1, Client::default);
        }

        state.detach(index);
        state.clients[index] = Client {
            connected: true,
            fake,
            ..Client::default()
        };
    });
}

pub(crate) fn authenticate(slot: i32, steam_id: u64) {
    STATE.with_borrow_mut(|state| {
        let Some(client) = state
            .clients
            .get_mut(slot as usize)
            .filter(|client| client.connected && !client.fake)
        else {
            return;
        };

        client.steam_id = steam_id;
        state.recheck(slot);
    });
}

pub(crate) fn disconnect(slot: i32) {
    STATE.with_borrow_mut(|state| {
        if state.clients.get(slot as usize).is_some() {
            state.detach(slot as usize);
            state.clients[slot as usize] = Client::default();
        }
    });
}

pub(crate) fn get_player_admin(slot: i32) -> u64 {
    STATE.with_borrow(|state| state.player_admin(slot))
}

pub(crate) fn set_player_admin(slot: i32, id: u64, temporary: bool) -> bool {
    STATE.with_borrow_mut(|state| {
        if state.client(slot).is_none() || (id != 0 && !state.admins.contains_key(&id)) {
            return false;
        }

        if state.clients[slot as usize].admin != id {
            state.detach(slot as usize);
        }

        let client = &mut state.clients[slot as usize];
        client.admin = id;
        client.temporary = id != 0 && temporary;
        true
    })
}

pub(crate) fn player_flags(slot: i32, effective: bool) -> u32 {
    admin_flags(get_player_admin(slot), effective)
}

pub(crate) fn set_player_flags(slot: i32, flags: u32) -> bool {
    if flags & !ADMIN_FLAGS_ALL != 0 {
        return false;
    }

    let id = STATE.with_borrow_mut(|state| state.ensure_player_admin(slot));
    id.is_some_and(|id| set_admin_flags(id, flags, true))
}

pub(crate) fn change_player_flags(slot: i32, flags: u32, enabled: bool) -> bool {
    if flags & !ADMIN_FLAGS_ALL != 0 {
        return false;
    }

    let id = STATE.with_borrow_mut(|state| {
        if enabled {
            state.ensure_player_admin(slot)
        } else {
            state.client(slot).map(|client| client.admin)
        }
    });
    id.is_some_and(|id| (id == 0 && !enabled) || change_admin_flags(id, flags, enabled))
}

pub(crate) fn recheck_player(slot: i32) -> bool {
    STATE.with_borrow_mut(|state| state.recheck(slot))
}

pub(crate) fn recheck_players() {
    STATE.with_borrow_mut(|state| {
        for slot in 0..state.clients.len() {
            state.recheck(slot as i32);
        }
    });
}
