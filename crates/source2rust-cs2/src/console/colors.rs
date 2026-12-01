use std::borrow::Cow;

/// CS2 chat color codes for use in `format!()` and chat messages.
pub struct ChatColor;

impl ChatColor {
    /// Chat control code for default.
    pub const DEFAULT: &str = "\x01";
    /// Chat control code for white. Alias of `DEFAULT`.
    pub const WHITE: &str = Self::DEFAULT;
    /// Chat control code for dark red.
    pub const DARK_RED: &str = "\x02";
    /// Chat control code for light purple.
    pub const LIGHT_PURPLE: &str = "\x03";
    /// Chat control code for green.
    pub const GREEN: &str = "\x04";
    /// Chat control code for olive.
    pub const OLIVE: &str = "\x05";
    /// Chat control code for lime.
    pub const LIME: &str = "\x06";
    /// Chat control code for red.
    pub const RED: &str = "\x07";
    /// Chat control code for grey.
    pub const GREY: &str = "\x08";
    /// Chat control code for yellow.
    pub const YELLOW: &str = "\x09";
    /// Chat control code for light yellow. Alias of `YELLOW`.
    pub const LIGHT_YELLOW: &str = Self::YELLOW;
    /// Chat control code for silver.
    pub const SILVER: &str = "\x0A";
    /// Chat control code for blue grey. Alias of `SILVER`.
    pub const BLUE_GREY: &str = Self::SILVER;
    /// Chat control code for light blue.
    pub const LIGHT_BLUE: &str = "\x0B";
    /// Chat control code for blue. Alias of `LIGHT_BLUE`.
    pub const BLUE: &str = Self::LIGHT_BLUE;
    /// Chat control code for dark blue.
    pub const DARK_BLUE: &str = "\x0C";
    /// Chat control code for purple.
    pub const PURPLE: &str = "\x0E";
    /// Chat control code for magenta. Alias of `PURPLE`.
    pub const MAGENTA: &str = Self::PURPLE;
    /// Chat control code for light red.
    pub const LIGHT_RED: &str = "\x0F";
    /// Chat control code for gold.
    pub const GOLD: &str = "\x10";
    /// Chat control code for orange. Alias of `GOLD`.
    pub const ORANGE: &str = Self::GOLD;

    /// Spectator: light purple; T: orange; CT: light blue; other: white.
    pub const fn for_team(team: i32) -> &'static str {
        match team {
            1 => Self::LIGHT_PURPLE,
            2 => Self::ORANGE,
            3 => Self::LIGHT_BLUE,
            _ => Self::WHITE,
        }
    }
}

fn tag_color(tag: &[u8]) -> Option<&'static str> {
    let mut lower = [0; 12];
    if tag.len() > lower.len() {
        return None;
    }

    for (output, byte) in lower.iter_mut().zip(tag) {
        *output = byte.to_ascii_lowercase();
    }

    match &lower[..tag.len()] {
        b"default" | b"white" => Some(ChatColor::DEFAULT),
        b"darkred" | b"dark_red" => Some(ChatColor::DARK_RED),
        b"lightpurple" | b"light_purple" => Some(ChatColor::LIGHT_PURPLE),
        b"green" => Some(ChatColor::GREEN),
        b"olive" => Some(ChatColor::OLIVE),
        b"lime" => Some(ChatColor::LIME),
        b"red" => Some(ChatColor::RED),
        b"grey" | b"gray" => Some(ChatColor::GREY),
        b"yellow" | b"lightyellow" | b"light_yellow" => Some(ChatColor::YELLOW),
        b"silver" | b"bluegrey" | b"blue_grey" | b"bluegray" | b"blue_gray" => Some(ChatColor::SILVER),
        b"blue" | b"lightblue" | b"light_blue" => Some(ChatColor::BLUE),
        b"darkblue" | b"dark_blue" => Some(ChatColor::DARK_BLUE),
        b"purple" | b"magenta" => Some(ChatColor::PURPLE),
        b"lightred" | b"light_red" => Some(ChatColor::LIGHT_RED),
        b"gold" | b"orange" => Some(ChatColor::GOLD),
        _ => None,
    }
}

/// Replaces chat tags such as `{green}` and `{default}` with color codes.
/// Names are ASCII case-insensitive and accept underscores, e.g. `{Light_Blue}`.
/// Unknown tags remain unchanged; unchanged text is borrowed without allocating.
/// Chat output functions already apply this automatically.
pub fn colorize(message: &str) -> Cow<'_, str> {
    replace_tags(message, false)
}

pub(crate) fn prepare_chat(message: &str) -> Cow<'_, str> {
    replace_tags(message, true)
}

fn replace_tags(message: &str, chat: bool) -> Cow<'_, str> {
    let prefix = chat && !message.starts_with(' ');
    let mut output: Option<String> = None;
    let mut opening = None;
    let mut copied = 0;
    let mut has_color = false;

    for (index, byte) in message.bytes().enumerate() {
        has_color |= matches!(byte, 0x01..=0x0C | 0x0E..=0x10);
        match byte {
            b'{' => opening = Some(index),
            b'}' => {
                let Some(start) = opening.take() else { continue };
                let Some(color) = tag_color(&message.as_bytes()[start + 1..index]) else {
                    continue;
                };

                let text = output.get_or_insert_with(|| {
                    let mut text = String::with_capacity(message.len() + usize::from(prefix));
                    if prefix {
                        text.push(' ');
                    }
                    text
                });

                text.push_str(&message[copied..start]);
                text.push_str(color);
                copied = index + 1;
            }
            _ => {}
        }
    }

    if let Some(mut output) = output {
        output.push_str(&message[copied..]);
        Cow::Owned(output)
    } else if prefix && has_color {
        let mut output = String::with_capacity(message.len() + 1);
        output.push(' ');
        output.push_str(message);
        Cow::Owned(output)
    } else {
        Cow::Borrowed(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_preserve_unknown_text_utf8_and_unmatched_braces() {
        let plain = "caf\u{e9} \u{1f3ae} {unknown} {unclosed";
        assert!(matches!(colorize(plain), Cow::Borrowed(_)));
        assert!(matches!(prepare_chat(plain), Cow::Borrowed(_)));
        assert_eq!(colorize("{GrEeN}caf\u{e9}{default} \u{1f3ae}"), "\x04caf\u{e9}\x01 \u{1f3ae}");
        assert_eq!(
            colorize("{Light_Blue}CT {blue_gray}x {unknown} {red"),
            "\x0BCT \x0Ax {unknown} {red"
        );
        assert_eq!(colorize("{{red}} } {"), "{\x07} } {");
        assert_eq!(
            colorize("{this_tag_is_longer_than_any_color}{green}"),
            "{this_tag_is_longer_than_any_color}\x04"
        );
    }

    #[test]
    fn chat_prefix_is_added_once_for_tags_and_raw_codes() {
        assert_eq!(prepare_chat("{green}Ready{default}"), " \x04Ready\x01");
        assert_eq!(prepare_chat("\x04Ready\x01"), " \x04Ready\x01");
        assert_eq!(prepare_chat("Ready: \x04yes"), " Ready: \x04yes");
        assert_eq!(prepare_chat(" {green}Ready"), " \x04Ready");
        assert!(matches!(prepare_chat(" \x04Ready"), Cow::Borrowed(_)));
        assert!(matches!(prepare_chat(""), Cow::Borrowed(_)));
        assert_eq!(prepare_chat(&colorize("{red}Stop")), " \x07Stop");
    }
}
