//! Text and HTML messages for players and the server console.
//!
//! # Chat and HTML output
//!
//! ```no_run
//! use source2rust_cs2::{console::{self, ChatColor}, CCSPlayerController};
//!
//! fn announce(player: &CCSPlayerController) {
//!     console::print_to_chat_all("{green}Round started{default}");
//!     console::print_to_chat(player, format!("{}Ready{}!", ChatColor::GREEN, ChatColor::DEFAULT));
//!     console::print_center_html(player, "<font color=\"green\">Ready</font>", 5);
//! }
//! ```
//!
//! # Formatting and translation
//!
//! Chat destinations accept color tags and raw `ChatColor` codes. Other destinations
//! pass text through unchanged. In `format!()`, escape tags as `{{green}}`.
//! HTML output does not enable the global flicker workaround automatically.
//! Call `enable_html_hud_fix()` explicitly if needed.
//! Pass `localizer.message(key, args)` to select the recipient's language automatically.
//! Translated broadcasts are localized separately for each recipient.
//!
//! # Message size limits
//!
//! Plain client text (chat, console, center, notify and alert) is limited to 255 UTF-8
//! bytes after formatting and color conversion, including color codes. Longer messages
//! are truncated at a character boundary with a server warning. For translated broadcasts,
//! this happens once per language. Split long text into messages explicitly when needed.
//! Server console and HTML output do not use this TextMsg budget; HTML stays intact.

use std::borrow::Cow;

use crate::{CCSPlayerController, expect_api, players::Player};
use source2rust_host::console as host;

mod colors;
pub(crate) use colors::prepare_chat;
pub use colors::{ChatColor, colorize};

pub use source2rust_sdk::console::{
    HudDestination, Message, print_to_alert, print_to_alert_all, print_to_center, print_to_center_all, print_to_console,
    print_to_console_all, print_to_notify, print_to_notify_all, print_to_server,
};

/// Sends text to one player; chat destinations apply CS2 color tags.
#[track_caller]
pub fn print_to_client<'a>(player: &CCSPlayerController, destination: HudDestination, message: impl Into<Message<'a>>) {
    expect_api(
        player.checked_slot().and_then(|slot| {
            message.into().with_text(slot, |text| {
                if destination == HudDestination::Chat {
                    host::print_to_client(slot, destination as i32, &prepare_chat(text))
                } else {
                    host::print_to_client(slot, destination as i32, text)
                }
            })
        }),
        "print_to_client",
    )
}

/// Sends chat text with CS2 color tags and recipient-language translation.
#[track_caller]
pub fn print_to_chat<'a>(player: &CCSPlayerController, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Chat, message);
}

/// Broadcasts to the selected HUD destination, formatting translations per language.
#[track_caller]
pub fn print_to_all_clients<'a>(destination: HudDestination, message: impl Into<Message<'a>>) {
    let result = match message.into() {
        Message::Text(text) => {
            if destination == HudDestination::Chat {
                host::print_to_all_clients(destination as i32, &prepare_chat(&text))
            } else {
                host::print_to_all_clients(destination as i32, &text)
            }
        }
        Message::Translation(translation) => translation.send_to_all(
            |mut text| {
                if destination == HudDestination::Chat
                    && let Cow::Owned(colored) = prepare_chat(&text)
                {
                    text = colored;
                }
                text.truncate(host::truncate_text(&text).len());
                text
            },
            |slot, text| host::print_to_client(slot, destination as i32, text),
        ),
    };
    expect_api(result, "print_to_all_clients")
}

/// Broadcasts chat text with CS2 color tags and each recipient's language.
#[track_caller]
pub fn print_to_chat_all<'a>(message: impl Into<Message<'a>>) {
    print_to_all_clients(HudDestination::Chat, message);
}

/// Displays HTML to one player. Duration is in seconds.
#[track_caller]
pub fn print_center_html<'a>(player: &CCSPlayerController, message: impl Into<Message<'a>>, duration: i32) {
    expect_api(
        player
            .checked_slot()
            .and_then(|slot| message.into().with_text(slot, |text| host::print_center_html(slot, text, duration))),
        "print_center_html",
    )
}

/// Displays HTML to all clients. Duration is in seconds.
#[track_caller]
pub fn print_center_html_all<'a>(message: impl Into<Message<'a>>, duration: i32) {
    let result = match message.into() {
        Message::Text(text) => host::print_center_html_all(&text, duration),
        Message::Translation(translation) => {
            translation.send_to_all(|text| text, |slot, text| host::print_center_html(slot, text, duration))
        }
    };
    expect_api(result, "print_center_html_all")
}

/// Enables the server-wide HTML flicker workaround until framework unload.
/// It modifies the game restart flag outside warmup and completed rounds.
#[track_caller]
pub fn enable_html_hud_fix() {
    expect_api(host::enable_html_hud_fix(), "enable_html_hud_fix")
}
