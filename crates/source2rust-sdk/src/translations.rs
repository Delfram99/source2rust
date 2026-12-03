//! Localized messages from JSONC catalogs.
//!
//! # Catalog layout
//!
//! Put phrases in `addons/source2rust/translations/<catalog>/<language>.jsonc`.
//! For example, `my_plugin/en.jsonc`:
//!
//! ```json
//! {
//!   "welcome": "Hello, {0}!",
//!   "score": "{0} has {1} points."
//! }
//! ```
//!
//! Catalogs load with the framework. Restart the server after editing them;
//! packaging preserves existing translation files.
//!
//! # Send a translated message
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! const LANG: Localizer = Localizer::new("my_plugin");
//!
//! fn greet(player: &impl Player) {
//!     console::print_to_chat(player, LANG.message("welcome", &[&"player"]));
//!     console::print_to_chat_all(LANG.message("welcome", &[&"everyone"]));
//! }
//! ```
//!
//! [`Localizer::message`] borrows its arguments and defers formatting until output.
//! Broadcasts use each recipient's language and format once per language.
//! Creating a [`Localizer`] does not read files or allocate.
//!
//! # Choose a language
//!
//! | Method | Language | Result |
//! | --- | --- | --- |
//! | [`message`](Localizer::message) | Chosen by the output destination | Deferred [`Translation`] |
//! | [`for_player`](Localizer::for_player) | Player's cached language | Formatted `String` |
//! | [`for_command`](Localizer::for_command) | Caller's language, or server language for the server console | Formatted `String` |
//! | [`translate`](Localizer::translate) | Server language | Formatted `String` |
//! | [`t`](Localizer::t) | Explicit language | Formatted `String` |
//!
//! ```no_run
//! use source2rust_sdk::translations::Localizer;
//!
//! let lang = Localizer::new("my_plugin");
//! let message = lang.t("score", "en", &[&"player", &42]);
//! assert_eq!(message, "player has 42 points.");
//! ```
//!
//! Language codes such as `pt-br` and engine names such as `brazilian` are
//! case-insensitive. `schinese_pw` uses `zh-cn`. Until the asynchronous language
//! query completes, a player uses the server language.
//!
//! # Formatting and chat colors
//!
//! Arguments implement `Display`. Numbered placeholders (`{0}`, `{1}`, ...) are
//! substituted in one pass; inserted values are not parsed again as placeholders.
//! Use `{{` and `}}` for literal braces.
//!
//! Named color tags stay intact for the game SDK's chat formatter. In CS2, send
//! through `source2rust_cs2::console` to apply chat colors. Keep single braces:
//!
//! ```json
//! { "welcome": "{green}Hello, {lightblue}{0}{default}!" }
//! ```
//!
//! Chat tags do not format HTML destinations. Use the destination's own markup
//! and escape untrusted values appropriately.
//!
//! # Fallbacks and errors
//!
//! Lookup tries the requested language, the server language, then English.
//! Supply fallback phrases in the server-language or English catalog. A phrase
//! available only in some other player's language is not a universal fallback.
//! An empty translation is a valid result.
//!
//! A missing phrase or positional argument is a plugin error and panics instead
//! of displaying a key or placeholder. SDK callback boundaries catch and log the
//! panic; they do not roll back work already performed by the callback.

mod template;

use std::fmt::Display;

use smallvec::SmallVec;
use source2rust_host::{ApiError, players, translations as host};

use crate::{commands::TypedCommandInfo, expect_api, players::Player};
use template::render;

/// The framework catalog used for built-in command, targeting and menu messages.
pub const CORE: Localizer<'static> = Localizer::new("core");

/// A borrowed catalog name used to select and format already loaded phrases.
#[derive(Debug, Clone, Copy)]
pub struct Localizer<'a> {
    catalog: &'a str,
}

impl<'a> Localizer<'a> {
    /// Selects an already loaded catalog, without reading files or allocating memory.
    pub const fn new(catalog: &'a str) -> Self {
        Self { catalog }
    }

    /// Selects a phrase for console output or a command reply, without formatting it yet.
    pub const fn message<'b>(&self, key: &'b str, args: &'b [&'b dyn Display]) -> Translation<'b>
    where
        'a: 'b,
    {
        Translation {
            localizer: *self,
            key,
            args,
        }
    }

    /// Translates in the server language.
    #[track_caller]
    pub fn translate(&self, key: &str, args: &[&dyn Display]) -> String {
        self.t(key, "", args)
    }

    /// Accepts language codes (`pt-br`) or engine names (`brazilian`).
    #[track_caller]
    pub fn t(&self, key: &str, language: &str, args: &[&dyn Display]) -> String {
        expect_api(
            host::with_translation(self.catalog, language, key, |text| render(text, self.catalog, key, args)),
            "translations::t",
        )
    }

    /// Formats a phrase in the player's cached language, using the normal fallback chain.
    ///
    /// Panics if the player identity is stale or the phrase cannot be formatted.
    #[track_caller]
    pub fn for_player(&self, player: &impl Player, key: &str, args: &[&dyn Display]) -> String {
        let slot = expect_api(player.checked_slot(), "translations::for_player");
        self.for_slot(slot, key, args)
    }

    /// Formats a phrase for a command caller; server-console calls use the server language.
    #[track_caller]
    pub fn for_command(&self, command: &TypedCommandInfo<'_, impl Player>, key: &str, args: &[&dyn Display]) -> String {
        self.for_slot(command.caller_slot(), key, args)
    }

    #[track_caller]
    fn for_slot(&self, slot: i32, key: &str, args: &[&dyn Display]) -> String {
        expect_api(
            host::with_player_translation(self.catalog, slot, key, |text| render(text, self.catalog, key, args)),
            "translations::for_player",
        )
    }
}

/// A deferred phrase and borrowed arguments.
///
/// Pass this to a console output function or command reply to select the language
/// at delivery time. It does not own the arguments or hold a preformatted string.
#[derive(Clone, Copy)]
pub struct Translation<'a> {
    localizer: Localizer<'a>,
    key: &'a str,
    args: &'a [&'a dyn Display],
}

impl Translation<'_> {
    pub(crate) fn for_language(&self, language: &str) -> String {
        self.localizer.t(self.key, language, self.args)
    }

    #[doc(hidden)]
    pub fn for_slot(&self, slot: i32) -> String {
        self.localizer.for_slot(slot, self.key, self.args)
    }

    #[doc(hidden)]
    pub fn send_to_all(
        &self,
        prepare: impl Fn(String) -> String,
        send: impl FnMut(i32, &str) -> Result<(), ApiError>,
    ) -> Result<(), ApiError> {
        send_by_language(|language| prepare(self.for_language(language)), send)
    }
}

pub(crate) fn send_by_language(
    prepare: impl Fn(&str) -> String,
    mut send: impl FnMut(i32, &str) -> Result<(), ApiError>,
) -> Result<(), ApiError> {
    let mut messages: SmallVec<[(String, String); 4]> = SmallVec::new();

    for slot in 0..players::get_max_players()? {
        if !players::is_in_game(slot)? || players::is_fake_client(slot)? {
            continue;
        }

        players::with_client_language(slot, |language| {
            let index = match messages.iter().position(|(cached, _)| cached == language) {
                Some(index) => index,
                None => {
                    messages.push((language.to_owned(), prepare(language)));
                    messages.len() - 1
                }
            };

            send(slot, &messages[index].1)
        })??;
    }

    Ok(())
}
