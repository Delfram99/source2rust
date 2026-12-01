use std::fmt::{Display, Write};

pub(super) fn render(template: Option<&str>, catalog: &str, key: &str, args: &[&dyn Display]) -> String {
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
                write_placeholder(&mut output, &rest[..=close], catalog, key, args);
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

fn write_placeholder(output: &mut String, placeholder: &str, catalog: &str, key: &str, args: &[&dyn Display]) {
    let token = &placeholder[1..placeholder.len() - 1];
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        output.push_str(placeholder);
        return;
    }

    let value = token.parse::<usize>().ok().and_then(|index| args.get(index)).unwrap_or_else(|| {
        panic!(
            "Translation '{catalog}/{key}' requires argument {{{token}}}, but only {} arguments were supplied",
            args.len()
        )
    });
    write!(output, "{value}").expect("translation argument formatting failed");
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
