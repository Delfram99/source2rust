//! Text output to the server console and client HUD destinations.
//!
//! # Output and localization
//!
//! ```no_run
//! use source2rust_sdk::{console, players::Player, translations::Localizer};
//!
//! fn welcome(player: &impl Player) {
//!     console::print_to_console(player, "Plugin ready.\n");
//!     let lang = Localizer::new("my_plugin");
//!     console::print_to_chat(player, lang.message("welcome", &[&"player"]));
//! }
//! ```
//!
//! [`Message`] accepts borrowed text, owned strings or deferred translations.
//! Translations select the recipient's cached language at output time. The shared
//! SDK transports plain text. Use the game SDK's console helpers for game-specific
//! chat tags and formatting.
//!
//! # Destination and lifetime
//!
//! Player calls validate the full identity before sending. These functions require
//! the game thread. Host failures panic and are caught at SDK callback boundaries.
//! Output is subject to the destination's engine limits; it is not a general-purpose
//! transport for arbitrarily large documents. Command handlers should normally use
//! their context's `reply` method to respect chat versus console invocation.

use std::borrow::Cow;

use crate::{expect_api, players::Player, translations::Translation};
use source2rust_host::console as host;

#[doc(hidden)]
pub mod prefix;

#[doc(hidden)]
pub fn __set_chat_prefix(prefix: impl Into<prefix::ChatPrefix>) {
    prefix::install(prefix, |text| Cow::Borrowed(text));
}

/// Plain text or a phrase whose language is selected when it is sent.
pub enum Message<'a> {
    /// Plain borrowed or owned text.
    Text(Cow<'a, str>),
    /// A deferred translation formatted for each destination language.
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
    #[doc(hidden)]
    pub fn with_text<T>(&self, slot: i32, use_text: impl FnOnce(&str) -> T) -> T {
        match self {
            Self::Text(text) => use_text(text),
            Self::Translation(translation) => use_text(&translation.for_slot(slot)),
        }
    }
}

#[repr(i32)]
/// Engine text-message destinations. Presentation depends on the game client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudDestination {
    /// Notification area.
    Notify = 1,
    /// Client developer console.
    Console = 2,
    /// Chat message area.
    Chat = 3,
    /// Center-screen text.
    Center = 4,
    /// Alert text area.
    Alert = 6,
}

/// Writes text to the server console; translations use the server language.
#[track_caller]
pub fn print_to_server<'a>(message: impl Into<Message<'a>>) {
    expect_api(message.into().with_text(-1, host::print_to_server), "print_to_server")
}

/// Sends text to one player at the selected engine HUD destination.
#[track_caller]
pub fn print_to_client<'a>(player: &impl Player, destination: HudDestination, message: impl Into<Message<'a>>) {
    expect_api(
        player.checked_slot().and_then(|slot| {
            message.into().with_text(slot, |text| {
                if destination == HudDestination::Chat {
                    host::print_to_client(slot, destination as i32, &prefix::plain_message(&prefix::for_slot(slot), text))
                } else {
                    host::print_to_client(slot, destination as i32, text)
                }
            })
        }),
        "print_to_client",
    )
}

/// Sends text to one player's chat.
#[track_caller]
pub fn print_to_chat<'a>(player: &impl Player, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Chat, message);
}

/// Sends text to one player's console.
#[track_caller]
pub fn print_to_console<'a>(player: &impl Player, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Console, message);
}

/// Sends text to one player's center-screen text area.
#[track_caller]
pub fn print_to_center<'a>(player: &impl Player, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Center, message);
}

/// Sends text to one player's notification area.
#[track_caller]
pub fn print_to_notify<'a>(player: &impl Player, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Notify, message);
}

/// Sends text to one player's alert area.
#[track_caller]
pub fn print_to_alert<'a>(player: &impl Player, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Alert, message);
}

/// Sends text to all clients; deferred translations are formatted per language.
#[track_caller]
pub fn print_to_all_clients<'a>(destination: HudDestination, message: impl Into<Message<'a>>) {
    let result = match (destination, message.into()) {
        (HudDestination::Chat, message) => prefix::broadcast(message, prefix::plain_message),
        (_, Message::Text(text)) => host::print_to_all_clients(destination as i32, &text),
        (_, Message::Translation(translation)) => translation.send_to_all(
            |mut text| {
                text.truncate(host::truncate_text(&text).len());
                text
            },
            |slot, text| host::print_to_client(slot, destination as i32, text),
        ),
    };

    expect_api(result, "print_to_all_clients")
}

/// Sends text to every client's chat.
#[track_caller]
pub fn print_to_chat_all<'a>(message: impl Into<Message<'a>>) {
    print_to_all_clients(HudDestination::Chat, message);
}

/// Sends text to every client's console.
#[track_caller]
pub fn print_to_console_all<'a>(message: impl Into<Message<'a>>) {
    print_to_all_clients(HudDestination::Console, message);
}

/// Sends text to every client's center-screen text area.
#[track_caller]
pub fn print_to_center_all<'a>(message: impl Into<Message<'a>>) {
    print_to_all_clients(HudDestination::Center, message);
}

/// Sends text to every client's notification area.
#[track_caller]
pub fn print_to_notify_all<'a>(message: impl Into<Message<'a>>) {
    print_to_all_clients(HudDestination::Notify, message);
}

/// Sends text to every client's alert area.
#[track_caller]
pub fn print_to_alert_all<'a>(message: impl Into<Message<'a>>) {
    print_to_all_clients(HudDestination::Alert, message);
}
