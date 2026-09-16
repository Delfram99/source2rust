//! Text and HTML messages for players and the server console.
//!
//! ```no_run
//! use source2rust_sdk::{console::{self, ChatColor}, CCSPlayerController};
//!
//! fn announce(player: &CCSPlayerController) {
//!     console::print_to_chat_all("{green}Round started{default}");
//!     console::print_to_chat(player, &format!("{}Ready{}!", ChatColor::GREEN, ChatColor::DEFAULT));
//!     console::print_center_html(player, "<font color=\"green\">Ready</font>", 5);
//! }
//! ```
//!
//! Chat destinations accept color tags and raw `ChatColor` codes. Other destinations
//! pass text through unchanged. In `format!()`, escape tags as `{{green}}`.
//! HTML output does not enable the global flicker workaround automatically.
//! Call `enable_html_hud_fix()` explicitly if needed.

use crate::{CCSPlayerController, expect_api};
use source2rust_host::console as host;

mod colors;
pub(crate) use colors::prepare_chat;
pub use colors::{ChatColor, colorize};

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudDestination {
    Notify = 1,
    Console = 2,
    Chat = 3,
    Center = 4,
    Alert = 6,
}

#[track_caller]
pub fn print_to_server(message: &str) {
    expect_api(host::print_to_server(message), "print_to_server")
}

#[track_caller]
pub fn print_to_client(player: &CCSPlayerController, destination: HudDestination, message: &str) {
    expect_api(
        player.checked_slot().and_then(|slot| {
            if destination == HudDestination::Chat {
                host::print_to_client(slot, destination as i32, &prepare_chat(message))
            } else {
                host::print_to_client(slot, destination as i32, message)
            }
        }),
        "print_to_client",
    )
}

#[track_caller]
pub fn print_to_chat(player: &CCSPlayerController, message: &str) {
    print_to_client(player, HudDestination::Chat, message);
}

#[track_caller]
pub fn print_to_console(player: &CCSPlayerController, message: &str) {
    print_to_client(player, HudDestination::Console, message);
}

#[track_caller]
pub fn print_to_center(player: &CCSPlayerController, message: &str) {
    print_to_client(player, HudDestination::Center, message);
}

#[track_caller]
pub fn print_to_notify(player: &CCSPlayerController, message: &str) {
    print_to_client(player, HudDestination::Notify, message);
}

#[track_caller]
pub fn print_to_alert(player: &CCSPlayerController, message: &str) {
    print_to_client(player, HudDestination::Alert, message);
}

#[track_caller]
pub fn print_to_all_clients(destination: HudDestination, message: &str) {
    let result = if destination == HudDestination::Chat {
        host::print_to_all_clients(destination as i32, &prepare_chat(message))
    } else {
        host::print_to_all_clients(destination as i32, message)
    };
    expect_api(result, "print_to_all_clients")
}

#[track_caller]
pub fn print_to_chat_all(message: &str) {
    print_to_all_clients(HudDestination::Chat, message);
}

#[track_caller]
pub fn print_to_console_all(message: &str) {
    print_to_all_clients(HudDestination::Console, message);
}

#[track_caller]
pub fn print_to_center_all(message: &str) {
    print_to_all_clients(HudDestination::Center, message);
}

#[track_caller]
pub fn print_to_notify_all(message: &str) {
    print_to_all_clients(HudDestination::Notify, message);
}

#[track_caller]
pub fn print_to_alert_all(message: &str) {
    print_to_all_clients(HudDestination::Alert, message);
}

/// Displays HTML to one player. Duration is in seconds.
#[track_caller]
pub fn print_center_html(player: &CCSPlayerController, message: &str, duration: i32) {
    expect_api(
        player
            .checked_slot()
            .and_then(|slot| host::print_center_html(slot, message, duration)),
        "print_center_html",
    )
}

/// Displays HTML to all clients. Duration is in seconds.
#[track_caller]
pub fn print_center_html_all(message: &str, duration: i32) {
    expect_api(host::print_center_html_all(message, duration), "print_center_html_all")
}

/// Enables the server-wide HTML flicker workaround until framework unload.
/// It modifies the game restart flag outside warmup and completed rounds.
#[track_caller]
pub fn enable_html_hud_fix() {
    expect_api(host::enable_html_hud_fix(), "enable_html_hud_fix")
}
