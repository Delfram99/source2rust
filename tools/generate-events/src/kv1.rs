use std::collections::BTreeMap;

use crate::Result;

pub type Events = BTreeMap<String, Event>;

#[derive(Debug, Default)]
pub struct Event {
    pub description: String,
    pub fields: BTreeMap<String, Field>,
}

#[derive(Debug)]
pub struct Field {
    pub kind: String,
    pub description: String,
}

impl Event {
    pub fn merge(&mut self, other: Self) {
        if !other.description.is_empty() {
            self.description = other.description;
        }

        for (name, mut field) in other.fields {
            if field.description.is_empty()
                && let Some(previous) = self.fields.get(&name)
                && previous.kind == field.kind
            {
                field.description.clone_from(&previous.description);
            }
            self.fields.insert(name, field);
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Token {
    Text(String),
    Open,
    Close,
    Comment(String),
}

struct LocatedToken {
    token: Token,
    line: usize,
    end_line: usize,
}

fn tokenize(text: &str) -> Result<Vec<LocatedToken>> {
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    let mut tokens = Vec::new();
    let mut line = 1;

    while let Some(ch) = chars.next() {
        let start = line;
        let token = match ch {
            '\n' => {
                line += 1;
                continue;
            }
            ch if ch.is_whitespace() => continue,
            '/' if chars.peek() == Some(&'/') => {
                chars.next();
                let mut value = String::new();

                while let Some(ch) = chars.next_if(|ch| *ch != '\n') {
                    value.push(ch);
                }

                Token::Comment(value.trim().to_owned())
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut closed = false;
                let mut value = String::new();

                while let Some(ch) = chars.next() {
                    if ch == '*' && chars.peek() == Some(&'/') {
                        chars.next();
                        closed = true;
                        break;
                    }

                    if ch == '\n' {
                        line += 1;
                    }
                    value.push(ch);
                }

                if !closed {
                    return Err("unterminated comment".into());
                }

                Token::Comment(value.trim().to_owned())
            }
            '{' => Token::Open,
            '}' => Token::Close,
            '"' => {
                let mut value = String::new();
                loop {
                    match chars.next().ok_or("unterminated string")? {
                        '"' => break,
                        '\\' => value.push(chars.next().ok_or("unterminated escape")?),
                        ch => {
                            if ch == '\n' {
                                line += 1;
                            }
                            value.push(ch);
                        }
                    }
                }

                Token::Text(value)
            }
            ch => {
                let mut value = String::from(ch);
                while let Some(ch) = chars.next_if(|ch| !ch.is_whitespace() && !['{', '}', '"'].contains(ch)) {
                    value.push(ch);
                }

                Token::Text(value)
            }
        };

        tokens.push(LocatedToken {
            token,
            line: start,
            end_line: line,
        });
    }

    Ok(tokens)
}

type Tokens = std::iter::Peekable<std::vec::IntoIter<LocatedToken>>;

fn comments(tokens: &mut Tokens) -> Vec<LocatedToken> {
    let mut result = Vec::new();
    while let Some(comment) = tokens.next_if(|item| matches!(item.token, Token::Comment(_))) {
        result.push(comment);
    }

    result
}

fn text(tokens: &mut Tokens) -> Result<(String, usize)> {
    comments(tokens);
    match tokens.next() {
        Some(LocatedToken {
            token: Token::Text(text),
            end_line,
            ..
        }) => Ok((text, end_line)),
        _ => Err("expected a name or field type".into()),
    }
}

fn open(tokens: &mut Tokens) -> Result<()> {
    comments(tokens);
    if tokens.next().is_some_and(|item| item.token == Token::Open) {
        Ok(())
    } else {
        Err("expected '{'".into())
    }
}

fn trailing_description(tokens: &mut Tokens, line: usize) -> String {
    match tokens.next_if(|item| item.line == line && matches!(item.token, Token::Comment(_))) {
        Some(LocatedToken {
            token: Token::Comment(text),
            ..
        }) => text,
        _ => String::new(),
    }
}

fn leading_description(comments: Vec<LocatedToken>, line: usize) -> String {
    let mut next_line = line;
    let mut lines = Vec::new();

    for item in comments.into_iter().rev() {
        let Token::Comment(text) = item.token else { break };
        // Ignore section separators and commented-out event declarations.
        if item.end_line + 1 != next_line || text.is_empty() || text.contains(['/', '{', '}', '"']) {
            break;
        }

        next_line = item.line;
        lines.push(text);
    }

    lines.reverse();
    lines.join(" ")
}

pub fn parse(input: &str) -> Result<Events> {
    let mut tokens = tokenize(input)?.into_iter().peekable();
    text(&mut tokens)?;
    open(&mut tokens)?;

    let mut events = Events::new();
    loop {
        let leading = comments(&mut tokens);
        if tokens.next_if(|item| item.token == Token::Close).is_some() {
            break;
        }

        let (name, event) = parse_event(&mut tokens, leading)?;
        events.entry(name).or_default().merge(event);
    }

    comments(&mut tokens);
    if tokens.next().is_some() {
        return Err("unexpected data after event definitions".into());
    }

    Ok(events)
}

fn parse_event(tokens: &mut Tokens, leading: Vec<LocatedToken>) -> Result<(String, Event)> {
    let (name, line) = text(tokens)?;
    let mut description = trailing_description(tokens, line);
    if description.is_empty() {
        description = leading_description(leading, line);
    }

    open(tokens)?;
    let mut event = Event {
        description,
        ..Event::default()
    };

    loop {
        comments(tokens);
        if tokens.next_if(|item| item.token == Token::Close).is_some() {
            break;
        }

        let (key, _) = text(tokens)?;
        let (kind, line) = text(tokens)?;
        let description = trailing_description(tokens, line);
        let metadata = matches!(key.as_str(), "local" | "reliable" | "unreliable") && matches!(kind.as_str(), "0" | "1");
        if !metadata {
            event.fields.insert(key, Field { kind, description });
        }
    }

    Ok((name, event))
}
