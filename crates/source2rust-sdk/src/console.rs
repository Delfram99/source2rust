//! Plain text transport. Game SDKs add their own chat formatting and HUD presentation.
use std::borrow::Cow;

use crate::{expect_api, players::Player, translations::Translation};
use source2rust_host::console as host;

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
    #[doc(hidden)]
    pub fn with_text<T>(self, slot: i32, use_text: impl FnOnce(&str) -> T) -> T {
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
pub fn print_to_client<'a>(player: &impl Player, destination: HudDestination, message: impl Into<Message<'a>>) {
    expect_api(
        player.checked_slot().and_then(|slot| {
            message
                .into()
                .with_text(slot, |text| host::print_to_client(slot, destination as i32, text))
        }),
        "print_to_client",
    )
}

#[track_caller]
pub fn print_to_chat<'a>(player: &impl Player, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Chat, message);
}

#[track_caller]
pub fn print_to_console<'a>(player: &impl Player, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Console, message);
}

#[track_caller]
pub fn print_to_center<'a>(player: &impl Player, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Center, message);
}

#[track_caller]
pub fn print_to_notify<'a>(player: &impl Player, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Notify, message);
}

#[track_caller]
pub fn print_to_alert<'a>(player: &impl Player, message: impl Into<Message<'a>>) {
    print_to_client(player, HudDestination::Alert, message);
}

#[track_caller]
pub fn print_to_all_clients<'a>(destination: HudDestination, message: impl Into<Message<'a>>) {
    let result = match message.into() {
        Message::Text(text) => host::print_to_all_clients(destination as i32, &text),
        Message::Translation(translation) => translation.send_to_all(
            |mut text| {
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
