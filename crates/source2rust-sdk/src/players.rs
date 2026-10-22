//! Game-independent client identity and network operations.
//! Game SDK controllers implement `Player`; import the trait to use these methods.

use crate::{ApiError, expect_api};
use source2rust_host::players as host;

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkFlow {
    Outgoing = 0,
    Incoming = 1,
}

#[track_caller]
pub fn max_players() -> i32 {
    expect_api(host::get_max_players(), "players::max_players")
}

/// Number of clients put in the server, including bots.
#[track_caller]
pub fn count() -> i32 {
    expect_api(host::get_count(), "players::count")
}

/// Uses the engine ban list. Duration is in minutes; zero is permanent.
#[track_caller]
pub fn ban_identity(steam_id: u64, duration: f32, kick: bool) {
    expect_api(host::ban_identity(steam_id, duration, kick), "players::ban_identity");
}

/// A controller identity, including its serial number, rather than a reusable slot alone.
/// Implementations must preserve the slot/handle pair for the lifetime of the value.
pub trait Player: Clone + Sized + 'static {
    fn from_slot(slot: i32) -> Option<Self>;
    fn slot(&self) -> i32;
    fn handle(&self) -> i32;

    fn checked_slot(&self) -> Result<i32, ApiError> {
        if host::get_controller_handle(self.slot())? == Some(self.handle()) {
            Ok(self.slot())
        } else {
            Err(ApiError::InvalidPlayer)
        }
    }

    fn is_valid(&self) -> bool {
        self.checked_slot().is_ok()
    }

    #[track_caller]
    fn is_connected(&self) -> bool {
        self.checked_slot().is_ok() && expect_api(host::is_connected(self.slot()), "player::is_connected")
    }

    #[track_caller]
    fn is_fake_client(&self) -> bool {
        self.checked_slot().is_ok() && expect_api(host::is_fake_client(self.slot()), "player::is_fake_client")
    }

    #[track_caller]
    fn is_authorized(&self) -> bool {
        self.checked_slot().is_ok() && expect_api(host::is_authorized(self.slot()), "player::is_authorized")
    }

    #[track_caller]
    fn is_in_game(&self) -> bool {
        self.checked_slot().is_ok() && expect_api(host::is_in_game(self.slot()), "player::is_in_game")
    }

    /// Authenticated SteamID64, or zero before authorization.
    #[track_caller]
    fn steam_id(&self) -> u64 {
        expect_api(self.checked_slot().and_then(host::get_steamid), "player::steam_id")
    }

    /// Remote endpoint as reported by the engine, including the port. Empty without a channel.
    #[track_caller]
    fn ip(&self) -> String {
        expect_api(self.checked_slot().and_then(host::get_ip), "player::ip")
    }

    #[track_caller]
    fn userid(&self) -> i32 {
        expect_api(self.checked_slot().and_then(host::get_userid), "player::userid")
    }

    /// Cached client language code, or the server language until the client query completes.
    #[track_caller]
    fn client_language(&self) -> String {
        expect_api(self.checked_slot().and_then(host::get_client_language), "player::client_language")
    }

    #[track_caller]
    fn kick(&self, reason: &str) {
        expect_api(self.checked_slot().and_then(|slot| host::kick(slot, reason)), "player::kick");
    }

    /// Uses the engine ban list. Duration is in minutes; zero is permanent.
    #[track_caller]
    fn ban(&self, duration: f32, kick: bool) {
        expect_api(self.checked_slot().and_then(|slot| host::ban(slot, duration, kick)), "player::ban");
    }

    #[track_caller]
    fn avg_latency(&self) -> f32 {
        expect_api(self.checked_slot().and_then(host::get_avg_latency), "player::avg_latency")
    }

    #[track_caller]
    fn engine_latency(&self) -> f32 {
        expect_api(self.checked_slot().and_then(host::get_engine_latency), "player::engine_latency")
    }

    #[track_caller]
    fn avg_loss(&self, flow: NetworkFlow) -> f32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_avg_loss(slot, flow as i32)),
            "player::avg_loss",
        )
    }

    #[track_caller]
    fn avg_choke(&self, flow: NetworkFlow) -> f32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_avg_choke(slot, flow as i32)),
            "player::avg_choke",
        )
    }

    /// Average data flow in bytes per second.
    #[track_caller]
    fn avg_data(&self, flow: NetworkFlow) -> f32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_avg_data(slot, flow as i32)),
            "player::avg_data",
        )
    }

    #[track_caller]
    fn avg_packets(&self, flow: NetworkFlow) -> f32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_avg_packets(slot, flow as i32)),
            "player::avg_packets",
        )
    }

    #[track_caller]
    fn time_connected(&self) -> f32 {
        expect_api(self.checked_slot().and_then(host::get_time_connected), "player::time_connected")
    }

    #[track_caller]
    fn data_rate(&self) -> i32 {
        expect_api(self.checked_slot().and_then(host::get_data_rate), "player::data_rate")
    }

    #[track_caller]
    fn is_timing_out(&self) -> bool {
        expect_api(self.checked_slot().and_then(host::is_timing_out), "player::is_timing_out")
    }

    #[track_caller]
    fn total_data(&self, flow: NetworkFlow) -> u64 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_total_data(slot, flow as i32)),
            "player::total_data",
        )
    }

    #[track_caller]
    fn total_packets(&self, flow: NetworkFlow) -> i32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_total_packets(slot, flow as i32)),
            "player::total_packets",
        )
    }

    #[track_caller]
    fn sequence_nr(&self, flow: NetworkFlow) -> i32 {
        expect_api(
            self.checked_slot().and_then(|slot| host::get_sequence_nr(slot, flow as i32)),
            "player::sequence_nr",
        )
    }

    #[track_caller]
    fn time_since_last_received(&self) -> f32 {
        expect_api(
            self.checked_slot().and_then(host::get_time_since_last_received),
            "player::time_since_last_received",
        )
    }

    #[track_caller]
    fn remote_frametime(&self) -> f32 {
        expect_api(self.checked_slot().and_then(host::get_remote_frametime), "player::remote_frametime")
    }

    #[track_caller]
    fn remote_frametime_stddev(&self) -> f32 {
        expect_api(
            self.checked_slot().and_then(host::get_remote_frametime_stddev),
            "player::remote_frametime_stddev",
        )
    }

    /// Unfiltered remote frame time in seconds.
    #[track_caller]
    fn remote_unfiltered_frametime(&self) -> f32 {
        expect_api(
            self.checked_slot().and_then(host::get_remote_unfiltered_frametime),
            "player::remote_unfiltered_frametime",
        )
    }

    #[track_caller]
    fn timeout_seconds(&self) -> f32 {
        expect_api(self.checked_slot().and_then(host::get_timeout_seconds), "player::timeout_seconds")
    }

    #[track_caller]
    fn time_until_timeout(&self) -> f32 {
        expect_api(
            self.checked_slot().and_then(host::get_time_until_timeout),
            "player::time_until_timeout",
        )
    }

    #[track_caller]
    fn is_loopback(&self) -> bool {
        expect_api(self.checked_slot().and_then(host::is_loopback), "player::is_loopback")
    }

    #[track_caller]
    fn is_localhost(&self) -> bool {
        expect_api(self.checked_slot().and_then(host::is_localhost), "player::is_localhost")
    }

    #[track_caller]
    fn is_playback(&self) -> bool {
        expect_api(self.checked_slot().and_then(host::is_playback), "player::is_playback")
    }
}

/// A schema-independent client identity for shared plugins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Client {
    slot: i32,
    handle: i32,
}

impl Player for Client {
    fn from_slot(slot: i32) -> Option<Self> {
        Some(Self {
            slot,
            handle: host::get_controller_handle(slot).ok()??,
        })
    }
    fn slot(&self) -> i32 {
        self.slot
    }
    fn handle(&self) -> i32 {
        self.handle
    }
}

/// Visits connected clients lazily without building a list.
pub fn iter() -> impl Iterator<Item = Client> {
    (0..max_players())
        .filter(|&slot| expect_api(host::is_connected(slot), "players::iter"))
        .filter_map(Client::from_slot)
}
