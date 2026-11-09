//! Game-thread admin cache. Providers populate it through the public admin API.
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;

use source2rust_abi::{ADMIN_FLAG_ROOT, ADMIN_FLAGS_ALL};

mod identity;
mod policy;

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
            letters: identity::default_letters(),
            immunity_mode: 1,
            listen_server: false,
        }
    }
}

thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }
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

pub(crate) fn set_flag_char(flag: u32, letter: u8) -> bool {
    if flag >= 21 || !letter.is_ascii_lowercase() {
        return false;
    }
    STATE.with_borrow_mut(|state| {
        let bit = 1 << flag;
        for value in &mut state.letters {
            if *value == bit {
                *value = 0;
            }
        }
        state.letters[(letter - b'a') as usize] = bit;
    });
    true
}

pub(crate) fn find_flag(letter: u8) -> i32 {
    STATE.with_borrow(|state| {
        let value = letter
            .checked_sub(b'a')
            .and_then(|index| state.letters.get(index as usize))
            .copied()
            .unwrap_or(0);
        if value == 0 { -1 } else { value.trailing_zeros() as i32 }
    })
}

pub(crate) fn flag_char(flag: u32) -> u8 {
    if flag >= 21 {
        return 0;
    }
    STATE.with_borrow(|state| {
        state
            .letters
            .iter()
            .position(|bit| *bit == 1 << flag)
            .map_or(0, |index| b'a' + index as u8)
    })
}

pub(crate) fn read_flags(text: &str) -> (u32, usize) {
    STATE.with_borrow(|state| {
        let mut flags = 0;
        let mut consumed = 0;
        for letter in text.bytes() {
            let bit = letter
                .checked_sub(b'a')
                .and_then(|index| state.letters.get(index as usize))
                .copied()
                .unwrap_or(0);
            if bit == 0 {
                break;
            }
            flags |= bit;
            consumed += 1;
        }
        (flags, consumed)
    })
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
