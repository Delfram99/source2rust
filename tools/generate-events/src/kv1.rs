use std::collections::BTreeMap;

use crate::Result;

pub type Events = BTreeMap<String, BTreeMap<String, String>>;

#[derive(Debug, PartialEq, Eq)]
enum Token {
    Text(String),
    Open,
    Close,
}

fn tokenize(text: &str) -> Result<Vec<Token>> {
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    let mut tokens = Vec::new();
    while let Some(ch) = chars.next() {
        match ch {
            ch if ch.is_whitespace() => {}
            '/' if chars.peek() == Some(&'/') => {
                for ch in chars.by_ref() {
                    if ch == '\n' {
                        break;
                    }
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut closed = false;
                while let Some(ch) = chars.next() {
                    if ch == '*' && chars.peek() == Some(&'/') {
                        chars.next();
                        closed = true;
                        break;
                    }
                }
                if !closed {
                    return Err("unterminated comment".into());
                }
            }
            '{' => tokens.push(Token::Open),
            '}' => tokens.push(Token::Close),
            '"' => {
                let mut value = String::new();
                loop {
                    match chars.next().ok_or("unterminated string")? {
                        '"' => break,
                        '\\' => value.push(chars.next().ok_or("unterminated escape")?),
                        ch => value.push(ch),
                    }
                }
                tokens.push(Token::Text(value));
            }
            ch => {
                let mut value = String::from(ch);
                while chars.peek().is_some_and(|ch| !ch.is_whitespace() && !['{', '}', '"'].contains(ch)) {
                    value.push(chars.next().unwrap());
                }
                tokens.push(Token::Text(value));
            }
        }
    }
    Ok(tokens)
}

fn text(tokens: &mut impl Iterator<Item = Token>) -> Result<String> {
    match tokens.next() {
        Some(Token::Text(text)) => Ok(text),
        _ => Err("expected a name or field type".into()),
    }
}

fn open(tokens: &mut impl Iterator<Item = Token>) -> Result<()> {
    if tokens.next() == Some(Token::Open) {
        Ok(())
    } else {
        Err("expected '{'".into())
    }
}

pub fn parse(input: &str) -> Result<Events> {
    let mut tokens = tokenize(input)?.into_iter().peekable();
    text(&mut tokens)?;
    open(&mut tokens)?;
    let mut events = Events::new();
    while tokens.peek() != Some(&Token::Close) {
        let name = text(&mut tokens)?;
        open(&mut tokens)?;
        let fields = events.entry(name).or_default();
        while tokens.peek() != Some(&Token::Close) {
            let key = text(&mut tokens)?;
            let kind = text(&mut tokens)?;
            let metadata = matches!(key.as_str(), "local" | "reliable" | "unreliable") && matches!(kind.as_str(), "0" | "1");
            if !metadata {
                fields.insert(key, kind);
            }
        }
        tokens.next();
    }
    tokens.next();
    if tokens.next().is_some() {
        return Err("unexpected data after event definitions".into());
    }
    Ok(events)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fields_and_rejects_truncated_input() {
        let input = r#"events { test { "local" "1" userid player_pawn /* field */ amount long } }"#;
        let events = parse(input).unwrap();
        assert_eq!(events["test"].len(), 2);
        assert_eq!(events["test"]["userid"], "player_pawn");
        assert!(parse(&input[..input.len() - 1]).is_err());
        assert!(parse("events { event { key \"broken }").is_err());
        assert!(parse("events { /*").is_err());
    }
}
