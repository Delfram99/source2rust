use crate::{config, mounts};
use source2rust_cs2::prelude::*;
use source2rust_cs2::schema::enums::ENetworkDisconnectionReason as Reason;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::num::{NonZeroU32, NonZeroU64};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Peer {
    pub steam_id: u64,
    pub tv_server: Option<u16>,
}

#[derive(Default)]
struct Client {
    connection: Option<u32>,
    completed: BTreeSet<NonZeroU64>,
    reply_item: Option<(NonZeroU64, Instant)>,
    offered: Option<(NonZeroU64, Instant)>,
    disconnected: Option<Instant>,
    waiting_since: Option<Instant>,
    settled: bool,
}

impl Client {
    fn open(&mut self, connection: u32, now: Instant, reconnect: Duration) {
        if self.connection == Some(connection) {
            return;
        }

        if let Some((id, sent)) = self.offered.take()
            && now.duration_since(self.disconnected.unwrap_or(sent)) <= reconnect
        {
            self.completed.insert(id);
        }

        self.connection = Some(connection);
        self.reply_item = None;
        self.waiting_since = None;
        self.disconnected = None;
        self.settled = false;
    }

    fn next_addon(&self, required: &[NonZeroU64], map: Option<NonZeroU64>) -> Option<NonZeroU64> {
        required.iter().copied().find(|id| Some(*id) != map && !self.completed.contains(id))
    }

    fn reply_addons(&self, native: &str, required: &[NonZeroU64]) -> (String, Option<NonZeroU64>) {
        use std::fmt::Write;

        let first = if native.is_empty() { required.first().copied() } else { None };
        let mut addons = native.to_owned();

        for &id in required {
            if Some(id) != first && !self.completed.contains(&id) {
                continue;
            }
            if native.split(',').any(|value| value.parse().ok() == Some(id)) {
                continue;
            }

            if !addons.is_empty() {
                addons.push(',');
            }
            write!(addons, "{id}").expect("writing to a String");
        }

        (addons, first.filter(|id| !self.completed.contains(id)))
    }

    fn accept_reply(&mut self, now: Instant, interval: Duration) {
        if let Some((id, sent)) = self.reply_item.take()
            && now.duration_since(sent) <= interval
        {
            self.completed.insert(id);
            self.waiting_since = None;
        }
    }

    fn select(&mut self, required: &[NonZeroU64], map: Option<NonZeroU64>, cache: bool) -> Option<NonZeroU64> {
        if map.is_some() {
            self.waiting_since = None;
        }
        if self.settled {
            return None;
        }

        let next = self.next_addon(required, map);
        if next.is_none() {
            self.settled = true;
            self.waiting_since = None;
            if !cache {
                self.completed.clear();
            }
        }
        next
    }

    fn cache_deadline(&self, cache: bool, lifetime: Duration, reconnect: Duration) -> Option<Instant> {
        let left = self.disconnected?;
        let keep = if cache {
            if lifetime.is_zero() {
                return None;
            }
            lifetime
        } else if self.offered.is_none() {
            return Some(left);
        } else if self.completed.is_empty() {
            reconnect
        } else {
            return None;
        };
        left.checked_add(keep)?.checked_add(Duration::from_nanos(1))
    }
}

thread_local! {
    static CLIENTS: RefCell<BTreeMap<Peer, Client>> = const { RefCell::new(BTreeMap::new()) };
    static DEADLINE: RefCell<Option<(Instant, tasks::JoinHandle<()>)>> = const { RefCell::new(None) };
}

fn duration(value: ConVar) -> Duration {
    Duration::try_from_secs_f32(value.get_f32()).unwrap_or_default()
}

fn with_connection<R>(peer: Peer, connection: u32, visit: impl FnOnce(&mut Client, Instant, Duration) -> R) -> R {
    let now = Instant::now();
    let settings = config::get();
    let reconnect = duration(settings.reconnect_timeout);
    CLIENTS.with_borrow_mut(|clients| {
        let client = clients.entry(peer).or_default();
        if client.disconnected.is_some()
            && client
                .cache_deadline(settings.cache_clients.get_bool(), duration(settings.cache_duration), reconnect)
                .is_some_and(|deadline| now >= deadline)
        {
            *client = Client::default();
        }
        client.open(connection, now, reconnect);
        visit(client, now, reconnect)
    })
}

pub(super) fn reply_addons(peer: Peer, connection: u32, native: &str, required: &[NonZeroU64]) -> (String, Option<NonZeroU64>) {
    let reply = with_connection(peer, connection, |client, now, _| {
        if peer.tv_server.is_none() && !client.settled && client.completed.is_empty() {
            client.waiting_since.get_or_insert(now);
        }
        client.reply_addons(native, required)
    });
    schedule_deadline();
    reply
}

pub(super) fn replied(peer: Peer, connection: u32, item: NonZeroU64) {
    CLIENTS.with_borrow_mut(|clients| {
        if let Some(client) = clients.get_mut(&peer)
            && client.connection == Some(connection)
        {
            client.reply_item = Some((item, Instant::now()));
        }
    });
}

pub(super) fn is_settled(peer: Peer, connection: u32) -> bool {
    CLIENTS.with_borrow(|clients| {
        clients
            .get(&peer)
            .is_some_and(|client| client.connection == Some(connection) && client.settled)
    })
}

pub(super) fn select(peer: Peer, connection: u32, required: &[NonZeroU64], map: Option<NonZeroU64>) -> Option<NonZeroU64> {
    let next = with_connection(peer, connection, |client, now, interval| {
        client.accept_reply(now, interval);
        client.select(required, map, config::get().cache_clients.get_bool())
    });

    if next.is_none() {
        schedule_deadline();
    }
    next
}

pub(super) fn sent(peer: Peer, id: NonZeroU64, native_map: Option<NonZeroU64>) {
    CLIENTS.with_borrow_mut(|clients| {
        if let Some(client) = clients.get_mut(&peer) {
            let now = Instant::now();
            client.offered = Some((id, now));
            if peer.tv_server.is_none() && native_map.is_none() && client.completed.is_empty() {
                client.waiting_since.get_or_insert(now);
            }
        }
    });
    schedule_deadline();
}

pub(super) fn change_level(peer: Peer, connection: u32, item: Option<NonZeroU64>) {
    with_connection(peer, connection, |client, now, _| {
        client.offered = item.map(|id| (id, now));
        client.reply_item = None;
        client.waiting_since = None;
    });
    schedule_deadline();
}

pub(super) fn disconnected(peer: Peer, reason: i32) {
    CLIENTS.with_borrow_mut(|clients| {
        if let Some(client) = clients.get_mut(&peer) {
            if reason == Reason::NETWORK_DISCONNECT_INVALID.0 as i32 {
                client.offered = None;
            }
            client.connection = None;
            client.waiting_since = None;
            client.disconnected = Some(Instant::now());
        }
    });
    schedule_deadline();
}

pub(super) fn required_addons() -> Vec<NonZeroU64> {
    let mut ids = mounts::mounted_ids();
    for id in config::get().client.ids() {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

pub(super) fn new_map() {
    CLIENTS.with_borrow_mut(|clients| {
        for client in clients.values_mut() {
            client.settled = false;
        }
    });
}

#[game_event_handler(pre)]
fn disconnect_notice(event: PlayerDisconnectEvent, _info: GameEventInfo) -> Action {
    if event.reason == Reason::NETWORK_DISCONNECT_LOOPSHUTDOWN.0 as i32 && config::get().block_disconnect.get_bool() {
        return Action::Handled;
    }
    Action::Continue
}

fn prune(now: Instant) {
    let config = config::get();
    let cache = config.cache_clients.get_bool();
    let lifetime = duration(config.cache_duration);
    let reconnect = duration(config.reconnect_timeout);

    CLIENTS.with_borrow_mut(|clients| {
        clients.retain(|_, client| {
            client
                .cache_deadline(cache, lifetime, reconnect)
                .is_none_or(|deadline| now < deadline)
        })
    });
}

pub(crate) fn schedule_deadline() {
    let config = config::get();
    let timeout = duration(config.connection_timeout);
    let lifetime = duration(config.cache_duration);
    let reconnect = duration(config.reconnect_timeout);
    let cache = config.cache_clients.get_bool();
    let next = CLIENTS.with_borrow(|clients| {
        clients
            .values()
            .filter_map(|client| {
                if let Some(start) = client.waiting_since {
                    return (!timeout.is_zero()).then(|| start.checked_add(timeout)).flatten();
                }
                client.cache_deadline(cache, lifetime, reconnect)
            })
            .min()
    });

    DEADLINE.with_borrow_mut(|current| {
        if current.as_ref().map(|(deadline, _)| *deadline) == next {
            return;
        }
        if let Some((_, task)) = current.take() {
            task.abort();
        }
        if let Some(deadline) = next {
            *current = Some((
                deadline,
                crate::after(deadline.saturating_duration_since(Instant::now()), move || {
                    if DEADLINE.with_borrow(|current| current.as_ref().is_some_and(|(at, _)| *at == deadline)) {
                        check_timeouts();
                    }
                }),
            ));
        }
    });
}

fn check_timeouts() {
    DEADLINE.take();
    let now = Instant::now();
    prune(now);
    let timeout = duration(config::get().connection_timeout);
    let expired = CLIENTS.with_borrow_mut(|clients| {
        let mut expired = Vec::new();

        for client in clients.values_mut() {
            if !timeout.is_zero() && client.waiting_since.is_some_and(|start| now.duration_since(start) >= timeout) {
                client.waiting_since = None;
                client.offered = None;
                expired.extend(client.connection.and_then(NonZeroU32::new));
            }
        }

        expired
    });

    for connection in expired {
        if let Err(error) = source2rust_cs2::players::disconnect_connection(
            connection,
            Reason::NETWORK_DISCONNECT_TIMEDOUT,
            "Required Workshop addon download was not accepted in time",
        ) {
            warn!("Cannot schedule Workshop timeout for connection {connection}: {error}");
        }
    }
    schedule_deadline();
}

#[cfg(test)]
#[path = "../tests/unit/clients.rs"]
mod tests;
