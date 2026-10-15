//! JSONC catalogs in `addons/source2rust/translations/<catalog>/<language>.jsonc`.
//! Files load once with the framework. Missing phrases fall back through the server
//! language and English. Empty translations remain empty.
//! Include fallback phrases in the server-language or English catalog. A phrase present
//! only in another player's language cannot serve as the fallback for everyone else.
//! Missing phrases or positional arguments are plugin errors: SDK callback boundaries
//! catch the panic and log it on the server instead of printing a key or placeholder.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//! const LANG: Localizer = Localizer::new("my_plugin");
//! fn greet(player: &CCSPlayerController) {
//!     // en.jsonc: { "welcome": "{green}Hello, {0}!" }
//!     console::print_to_chat(player, LANG.message("welcome", &[&player.player_name()]));
//!     console::print_to_chat_all(LANG.message("welcome", &[&"everyone"]));
//!     info!("{}", LANG.t("welcome", "de", &[&player.player_name()]));
//! }
//! ```
//!
//! Arguments implement `Display`; `{0}`, `{1}`, etc. are substituted in one pass.
//! `{{` and `}}` escape braces. Color tags stay intact for the console's chat formatter.
//! Write tags directly in JSONC values, using single braces:
//! ```json
//! { "welcome": "{green}Hello, {lightblue}{0}{default}!" }
//! ```
//! Chat output and chat command replies apply these colors after substituting arguments.
//! For HTML destinations, use HTML markup instead of chat color tags.
//! `translate()` uses the server language; `for_command()` uses the caller's cached language.
//! `message()` defers translation until sending. Broadcasts use each recipient's language
//! and format the message once per language.
//! Player language falls back to the server until the asynchronous client query completes.
//! Engine names and case-insensitive language codes are accepted. Core catalogs include:
//! `bg`, `cs`, `da`, `de`, `el`, `en`, `es`, `es-419`, `fi`, `fr`, `hu`, `id`, `it`,
//! `ja`, `ko`, `nl`, `no`, `pl`, `pt`, `pt-br`, `ro`, `ru`, `sv`, `th`, `tr`, `uk`,
//! `vi`, `zh-cn`, `zh-tw`. The Perfect World variant `schinese_pw` uses `zh-cn`.
//! Packaging preserves existing translation files; restart the server after editing them.

use std::fmt::{Display, Write};

use crate::{CCSPlayerController, commands::CommandInfo, expect_api};
use smallvec::SmallVec;
use source2rust_host::{ApiError, players, translations as host};

pub const CORE: Localizer<'static> = Localizer::new("core");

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
    pub fn message<'b>(&self, key: &'b str, args: &'b [&'b dyn Display]) -> Translation<'b>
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

    #[track_caller]
    pub fn for_player(&self, player: &CCSPlayerController, key: &str, args: &[&dyn Display]) -> String {
        let slot = expect_api(player.checked_slot(), "translations::for_player");
        self.for_slot(slot, key, args)
    }

    #[track_caller]
    pub fn for_command(&self, command: &CommandInfo<'_>, key: &str, args: &[&dyn Display]) -> String {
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

#[derive(Clone, Copy)]
pub struct Translation<'a> {
    localizer: Localizer<'a>,
    key: &'a str,
    args: &'a [&'a dyn Display],
}

impl Translation<'_> {
    pub(crate) fn for_slot(&self, slot: i32) -> String {
        self.localizer.for_slot(slot, self.key, self.args)
    }

    pub(crate) fn send_to_all(
        &self,
        prepare: impl Fn(String) -> String,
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
                        let text = self.localizer.t(self.key, language, self.args);
                        messages.push((language.to_owned(), prepare(text)));
                        messages.len() - 1
                    }
                };
                send(slot, &messages[index].1)
            })??;
        }
        Ok(())
    }
}

fn render(template: Option<&str>, catalog: &str, key: &str, args: &[&dyn Display]) -> String {
    let template =
        template.unwrap_or_else(|| panic!("Translation '{catalog}/{key}' was not found for the requested or fallback languages"));
    let mut output = String::with_capacity(template.len());
    let mut rest = template;
    let mut can_close = true;
    while let Some(index) = rest.find(['{', '}']) {
        output.push_str(&rest[..index]);
        rest = &rest[index..];
        if rest.starts_with("{{") || rest.starts_with("}}") {
            output.push(rest.as_bytes()[0] as char);
            rest = &rest[2..];
            continue;
        }
        if rest.starts_with('{') && can_close {
            if let Some(close) = rest.find('}') {
                let token = &rest[1..close];
                if !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_digit()) {
                    let value = token.parse::<usize>().ok().and_then(|index| args.get(index)).unwrap_or_else(|| {
                        panic!(
                            "Translation '{catalog}/{key}' requires argument {{{token}}}, but only {} arguments were supplied",
                            args.len()
                        )
                    });
                    write!(output, "{value}").expect("translation argument formatting failed");
                } else {
                    output.push_str(&rest[..=close]);
                }
                rest = &rest[close + 1..];
                continue;
            }
            // No closing brace remains. Keep processing escapes without rescanning the tail.
            can_close = false;
        }
        output.push(rest.as_bytes()[0] as char);
        rest = &rest[1..];
    }
    output.push_str(rest);
    output
}

#[cfg(test)]
mod tests {
    use super::render;

    #[test]
    fn arguments_are_not_reinterpreted_as_placeholders() {
        assert_eq!(render(Some("{0}: {1} / {0}"), "test", "key", &[&"{1}", &42]), "{1}: 42 / {1}");
        assert_eq!(
            render(Some("{green}{{0}} {unknown} }} {"), "test", "key", &[]),
            "{green}{0} {unknown} } {"
        );
        assert_eq!(render(Some(""), "test", "key", &[]), "");
        let unclosed = "{text".repeat(10000);
        assert_eq!(render(Some(&unclosed), "test", "key", &[]), unclosed);
        assert_eq!(render(Some("{text {{escaped"), "test", "key", &[]), "{text {escaped");
    }
}
