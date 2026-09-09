//! Text and HTML messages for players and the server console.
//!
//! ```no_run
//! use source2rust_sdk::{console, ApiError, CCSPlayerController};
//!
//! fn announce(player: &CCSPlayerController) -> Result<(), ApiError> {
//!     console::print_to_chat_all("Round started")?;
//!     console::print_center_html(player, "<font color=\"green\">Ready</font>", 5)?;
//!     Ok(())
//! }
//! ```
//!
//! HTML output does not enable the global flicker workaround automatically.
//! Call `enable_html_hud_fix()` explicitly if needed.

use crate::{ApiError, CCSPlayerController};
use source2rust_host::console as host;

pub use source2rust_host::console::print_to_server;
pub use source2rust_host::console::{enable_html_hud_fix, print_center_html_all};

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudDestination {
    Notify = 1,
    Console = 2,
    Chat = 3,
    Center = 4,
    Alert = 6,
}

pub fn print_to_client(player: &CCSPlayerController, destination: HudDestination, message: &str) -> Result<(), ApiError> {
    host::print_to_client(player.checked_slot()?, destination as i32, message)
}

pub fn print_to_chat(player: &CCSPlayerController, message: &str) -> Result<(), ApiError> {
    print_to_client(player, HudDestination::Chat, message)
}

pub fn print_to_console(player: &CCSPlayerController, message: &str) -> Result<(), ApiError> {
    print_to_client(player, HudDestination::Console, message)
}

pub fn print_to_center(player: &CCSPlayerController, message: &str) -> Result<(), ApiError> {
    print_to_client(player, HudDestination::Center, message)
}

pub fn print_to_notify(player: &CCSPlayerController, message: &str) -> Result<(), ApiError> {
    print_to_client(player, HudDestination::Notify, message)
}

pub fn print_to_alert(player: &CCSPlayerController, message: &str) -> Result<(), ApiError> {
    print_to_client(player, HudDestination::Alert, message)
}

pub fn print_to_all_clients(destination: HudDestination, message: &str) -> Result<(), ApiError> {
    host::print_to_all_clients(destination as i32, message)
}

pub fn print_to_chat_all(message: &str) -> Result<(), ApiError> {
    print_to_all_clients(HudDestination::Chat, message)
}

pub fn print_to_console_all(message: &str) -> Result<(), ApiError> {
    print_to_all_clients(HudDestination::Console, message)
}

pub fn print_to_center_all(message: &str) -> Result<(), ApiError> {
    print_to_all_clients(HudDestination::Center, message)
}

pub fn print_to_notify_all(message: &str) -> Result<(), ApiError> {
    print_to_all_clients(HudDestination::Notify, message)
}

pub fn print_to_alert_all(message: &str) -> Result<(), ApiError> {
    print_to_all_clients(HudDestination::Alert, message)
}

/// Displays HTML to one player. Duration is in seconds.
pub fn print_center_html(player: &CCSPlayerController, message: &str, duration: i32) -> Result<(), ApiError> {
    host::print_center_html(player.checked_slot()?, message, duration)
}
