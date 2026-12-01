//! Game-thread admin cache. Providers populate it through the public admin API.
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;

use source2rust_abi::ADMIN_FLAGS_ALL;

mod accounts;
mod flags;
mod groups;
mod identity;
mod players;
mod policy;

pub(crate) use accounts::*;
pub(crate) use flags::{find_flag, flag_char, read_flags, set_flag_char};
pub(crate) use groups::*;
pub(crate) use players::*;

#[derive(Default)]
struct Overrides<T> {
    commands: HashMap<String, T>,
    groups: HashMap<String, T>,
}

impl<T> Overrides<T> {
    fn map(&self, kind: u32) -> Option<&HashMap<String, T>> {
        match kind {
            1 => Some(&self.commands),
            2 => Some(&self.groups),
            _ => None,
        }
    }

    fn map_mut(&mut self, kind: u32) -> Option<&mut HashMap<String, T>> {
        match kind {
            1 => Some(&mut self.commands),
            2 => Some(&mut self.groups),
            _ => None,
        }
    }

    fn get(&self, command: &str, group: Option<&str>) -> Option<&T> {
        self.commands
            .get(command)
            .or_else(|| group.and_then(|group| self.groups.get(group)))
    }
}

#[derive(Default)]
struct Admin {
    name: CString,
    real_flags: u32,
    flags: u32,
    immunity: u32,
    groups: Vec<u64>,
    password: Option<CString>,
    identities: Vec<(String, String)>,
}

#[derive(Default)]
struct Group {
    name: CString,
    flags: u32,
    immunity: u32,
    immunity_from: Vec<u64>,
    overrides: Overrides<bool>,
}

#[derive(Default)]
struct Client {
    connected: bool,
    fake: bool,
    steam_id: u64,
    admin: u64,
    temporary: bool,
}

struct State {
    next_id: u64,
    admins: HashMap<u64, Admin>,
    groups: HashMap<u64, Group>,
    group_names: HashMap<String, u64>,
    identities: HashMap<String, HashMap<String, u64>>,
    overrides: Overrides<u32>,
    clients: Vec<Client>,
    letters: [u32; 26],
    immunity_mode: u32,
    listen_server: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            next_id: 1,
            admins: HashMap::new(),
            groups: HashMap::new(),
            group_names: HashMap::new(),
            identities: ["steam", "name", "ip"]
                .into_iter()
                .map(|name| (name.into(), HashMap::new()))
                .collect(),
            overrides: Overrides::default(),
            clients: Vec::new(),
            letters: flags::default_letters(),
            immunity_mode: 1,
            listen_server: false,
        }
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

impl State {
    fn allocate_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id = id.checked_add(1).expect("admin cache identifier exhausted");
        id
    }

    fn client(&self, slot: i32) -> Option<&Client> {
        self.clients.get(slot as usize).filter(|client| client.connected)
    }

    fn player_admin(&self, slot: i32) -> u64 {
        self.client(slot).map_or(0, |client| client.admin)
    }

    fn remove_admin(&mut self, id: u64) -> bool {
        let Some(admin) = self.admins.remove(&id) else { return false };

        for (method, identity) in admin.identities {
            if let Some(identities) = self.identities.get_mut(&method) {
                identities.remove(&identity);
            }
        }

        for client in &mut self.clients {
            if client.admin == id {
                client.admin = 0;
                client.temporary = false;
            }
        }
        true
    }
}

pub(crate) fn initialize() {
    shutdown();
    let listen_server = !source2rust_host::engine::is_dedicated_server().unwrap_or(true);
    STATE.with_borrow_mut(|state| state.listen_server = listen_server);

    // Late loading: preserve connected clients so providers can bind them after rebuilding.
    for slot in 0..source2rust_host::players::get_max_players().unwrap_or(0) {
        if source2rust_host::players::is_connected(slot).unwrap_or(false) {
            connect(slot, source2rust_host::players::is_fake_client(slot).unwrap_or(true));
            if source2rust_host::players::is_authorized(slot).unwrap_or(false) {
                authenticate(slot, source2rust_host::players::get_steamid(slot).unwrap_or(0));
            }
        }
    }
}

pub(crate) fn shutdown() {
    STATE.with_borrow_mut(|state| {
        let next_id = state.next_id;
        *state = State {
            next_id,
            ..State::default()
        };
    });
}

pub(crate) fn set_override(name: &str, kind: u32, flags: u32) -> bool {
    if flags & !ADMIN_FLAGS_ALL != 0 {
        return false;
    }

    STATE.with_borrow_mut(|state| {
        let Some(map) = state.overrides.map_mut(kind) else { return false };

        map.insert(name.into(), flags);
        true
    })
}

pub(crate) fn get_override(name: &str, kind: u32) -> Option<u32> {
    STATE.with_borrow(|state| state.overrides.map(kind)?.get(name).copied())
}

pub(crate) fn unset_override(name: &str, kind: u32) -> bool {
    STATE.with_borrow_mut(|state| {
        let Some(map) = state.overrides.map_mut(kind) else { return false };
        map.remove(name);
        true
    })
}

pub(crate) fn clear_cache(part: u32) -> bool {
    STATE.with_borrow_mut(|state| {
        match part {
            0 => state.overrides = Overrides::default(),
            1 | 2 => {
                if part == 1 {
                    state.groups.clear();
                    state.group_names.clear();
                }

                state.admins.clear();
                for ids in state.identities.values_mut() {
                    ids.clear();
                }

                for client in &mut state.clients {
                    client.admin = 0;
                    client.temporary = false;
                }
            }
            _ => return false,
        }
        true
    })
}

pub(crate) fn immunity_mode() -> u32 {
    STATE.with_borrow(|state| state.immunity_mode)
}

pub(crate) fn set_immunity_mode(mode: u32) -> bool {
    if mode > 3 {
        return false;
    }
    STATE.with_borrow_mut(|state| state.immunity_mode = mode);
    true
}

pub(crate) fn check_access(slot: i32, command: &str, group: Option<&str>, flags: u32) -> bool {
    STATE.with_borrow(|state| {
        let console = slot == -1 || (slot == 0 && state.listen_server);
        let id = state.client(slot).filter(|client| !client.fake).map_or(0, |client| client.admin);
        state.check_access(id, console, command, group, flags)
    })
}

pub(crate) fn can_admin_target(source: u64, target: u64) -> bool {
    STATE.with_borrow(|state| state.can_target(source, target))
}

pub(crate) fn can_target(source: i32, target: i32) -> bool {
    STATE.with_borrow(|state| {
        source == -1 || (state.client(target).is_some() && state.can_target(state.player_admin(source), state.player_admin(target)))
    })
}
