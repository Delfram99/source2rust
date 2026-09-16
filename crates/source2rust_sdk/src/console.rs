//! Text and HTML messages for players and the server console.
//!
//! ```no_run
//! use source2rust_sdk::{console::{self, ChatColor}, CCSPlayerController};
//!
//! fn announce(player: &CCSPlayerController) {
//!     console::print_to_chat_all("{green}Round started{default}");
//!     console::print_to_chat(player, format!("{}Ready{}!", ChatColor::GREEN, ChatColor::DEFAULT));
//!     console::print_center_html(player, "<font color=\"green\">Ready</font>", 5);
//! }
//! ```
//!
//! Chat destinations accept color tags and raw `ChatColor` codes. Other destinations
//! pass text through unchanged. In `format!()`, escape tags as `{{green}}`.
//! HTML output does not enable the global flicker workaround automatically.
//! Call `enable_html_hud_fix()` explicitly if needed.
//! Pass `localizer.message(key, args)` to select the recipient's language automatically.
//! Translated broadcasts are localized separately for each recipient.
//!
//! Plain client text (chat, console, center, notify and alert) is limited to 255 UTF-8
//! bytes after formatting and color conversion, including color codes. Longer messages
//! are truncated at a character boundary with a server warning. For translated broadcasts,
//! this happens once per language. Split long text into messages explicitly when needed.
//! Server console and HTML output do not use this TextMsg budget; HTML stays intact.

use std::borrow::Cow;

use crate::{CCSPlayerController, expect_api, translations::Translation};
use source2rust_host::console as host;

mod colors;
pub(crate) use colors::prepare_chat;
pub use colors::{ChatColor, colorize};

/// Plain text or a phrase whose language is selected when it is sent.
pub enum Message<'a> {
    Text(Cow<'a, str>),
    Translation(Translation<'a>),
}

impl<'a> From<&'a str> for Message<'a> {
    fn from(text: &'a str) -> Self {
        Self::Text(Cow::Borrowed(text))
    }
}

impl<'a> From<&'a String> for Message<'a> {
    fn from(text: &'a String) -> Self {
        Self::from(text.as_str())
    }
}

impl From<String> for Message<'_> {
    fn from(text: String) -> Self {
        Self::Text(Cow::Owned(text))
    }
}

impl<'a> From<Cow<'a, str>> for Message<'a> {
    fn from(text: Cow<'a, str>) -> Self {
        Self::Text(text)
    }
}

impl<'a> From<&'a Cow<'_, str>> for Message<'a> {
    fn from(text: &'a Cow<'_, str>) -> Self {
        Self::from(text.as_ref())
    }
}

impl<'a> From<Translation<'a>> for Message<'a> {
    fn from(translation: Translation<'a>) -> Self {
        Self::Translation(translation)
    }
}

impl Message<'_> {
    pub(crate) fn with_text<T>(self, slot: i32, use_text: impl FnOnce(&str) -> T) -> T {
        match self {
            Self::Text(text) => use_text(&text),
            Self::Translation(translation) => use_text(&translation.for_slot(slot)),
        }
    }
}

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
pub fn print_to_server<'a>(message: impl Into<Message<'a>>) {
    expect_api(message.into().with_text(-1, host::print_to_server), "print_to_server")
}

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

#[track_caller]
pub fn print_to_chat<'a>(player: &CCSPlayerController, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Chat, message);
}

#[track_caller]
pub fn print_to_console<'a>(player: &CCSPlayerController, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Console, message);
}

#[track_caller]
pub fn print_to_center<'a>(player: &CCSPlayerController, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Center, message);
}

#[track_caller]
pub fn print_to_notify<'a>(player: &CCSPlayerController, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Notify, message);
}

#[track_caller]
pub fn print_to_alert<'a>(player: &CCSPlayerController, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Alert, message);
}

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

#[track_caller]
pub fn print_to_chat_all<'a>(message: impl Into<Message<'a>>) {
    print_to_all_clients(HudDestination::Chat, message);
}

#[track_caller]
pub fn print_to_console_all<'a>(message: impl Into<Message<'a>>) {
    print_to_all_clients(HudDestination::Console, message);
}

#[track_caller]
pub fn print_to_center_all<'a>(message: impl Into<Message<'a>>) {
    print_to_all_clients(HudDestination::Center, message);
}

#[track_caller]
pub fn print_to_notify_all<'a>(message: impl Into<Message<'a>>) {
    print_to_all_clients(HudDestination::Notify, message);
}

#[track_caller]
pub fn print_to_alert_all<'a>(message: impl Into<Message<'a>>) {
    print_to_all_clients(HudDestination::Alert, message);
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
