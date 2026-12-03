use std::{borrow::Cow, cell::Cell};

use super::{HudDestination, Message};
use crate::translations::{Translation, send_by_language};
use source2rust_host::{ApiError, console as host};

#[derive(Clone, Copy)]
pub enum ChatPrefix {
    Text(&'static str),
    Translation(Translation<'static>),
}

impl From<&'static str> for ChatPrefix {
    fn from(text: &'static str) -> Self {
        Self::Text(text)
    }
}

impl From<Translation<'static>> for ChatPrefix {
    fn from(phrase: Translation<'static>) -> Self {
        Self::Translation(phrase)
    }
}

#[derive(Clone, Copy)]
struct Prefix {
    value: ChatPrefix,
    plain: fn(&str) -> Cow<'_, str>,
}

thread_local! {
    static PREFIX: Cell<Prefix> = const { Cell::new(Prefix { value: ChatPrefix::Text(""), plain: |s| Cow::Borrowed(s) }) };
}

pub fn install(value: impl Into<ChatPrefix>, plain: fn(&str) -> Cow<'_, str>) {
    PREFIX.set(Prefix {
        value: value.into(),
        plain,
    });
}

pub fn for_slot(slot: i32) -> Cow<'static, str> {
    match PREFIX.get().value {
        ChatPrefix::Text(text) => Cow::Borrowed(text),
        ChatPrefix::Translation(phrase) => Cow::Owned(phrase.for_slot(slot)),
    }
}

pub(crate) fn plain_message<'a>(prefix: &str, text: &'a str) -> Cow<'a, str> {
    let prefix = (PREFIX.get().plain)(prefix);
    let label = prefix.trim();
    if label.is_empty() {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(format!("{label} {text}"))
    }
}

pub fn broadcast(message: Message<'_>, format_chat: impl for<'a> Fn(&str, &'a str) -> Cow<'a, str>) -> Result<(), ApiError> {
    let prefix = PREFIX.get().value;
    let chat = HudDestination::Chat as i32;

    if let (ChatPrefix::Text(label), Message::Text(text)) = (prefix, &message) {
        return host::print_to_all_clients(chat, &format_chat(label, text));
    }

    send_by_language(
        |language| {
            let label = match prefix {
                ChatPrefix::Text(text) => Cow::Borrowed(text),
                ChatPrefix::Translation(phrase) => Cow::Owned(phrase.for_language(language)),
            };
            let body = match &message {
                Message::Text(text) => Cow::Borrowed(text.as_ref()),
                Message::Translation(phrase) => Cow::Owned(phrase.for_language(language)),
            };

            let mut text = match format_chat(&label, &body) {
                Cow::Borrowed(text) if std::ptr::eq(text, body.as_ref()) => body.into_owned(),
                formatted => formatted.into_owned(),
            };
            text.truncate(host::truncate_text(&text).len());
            text
        },
        |slot, text| host::print_to_client(slot, chat, text),
    )
}
