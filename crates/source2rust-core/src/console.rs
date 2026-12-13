use std::fmt::{Arguments, Write};

pub(crate) const RESET: &str = "\x1b[0m";
const ORANGE: &str = "\x1b[1;38;2;255;165;0m";
const CYAN: &str = "\x1b[0;38;2;56;189;248m";
pub(crate) const WHITE: &str = "\x1b[0;38;2;238;238;238m";
pub(crate) const GRAY: &str = "\x1b[0;38;2;148;163;184m";
pub(crate) const GREEN: &str = "\x1b[0;38;2;0;190;0m";
const RED: &str = "\x1b[0;38;2;220;50;47m";

pub(crate) fn reply(result: Result<String, String>) {
    let (level, message) = match result {
        Ok(message) => ("INFO", message),
        Err(message) => ("ERROR", message),
    };

    let _ = source2rust_host::console::print_to_server(&format!("[Source2Rust][{level}] {}\n", message.trim_matches('\n')));
}

pub(crate) enum LoadState {
    Loaded,
    Unloaded,
    Failed,
}

pub(crate) struct ConsoleList {
    output: String,
    divider: String,
    id_width: usize,
}

impl ConsoleList {
    pub(crate) fn new(title: &str, loaded: usize, known: usize, max_id: usize, columns: &[(&str, usize)]) -> Self {
        let id_width = max_id.to_string().len().max(2);
        let mut output = format!("{ORANGE}{title}{GRAY} | {GREEN}{loaded} loaded{GRAY} / {WHITE}{known} known{RESET}\n");

        write!(output, "{CYAN}\u{a0}\u{a0}{:\u{a0}>id_width$}", "ID").unwrap();
        let mut divider = format!("{GRAY}\u{a0}\u{a0}{}", "-".repeat(id_width));

        for &(label, width) in columns {
            write!(output, "{GRAY} | {CYAN}{label:\u{a0}<width$}").unwrap();
            write!(divider, "-+-{}", "-".repeat(width)).unwrap();
        }

        writeln!(output, "{GRAY} | {CYAN}State{RESET}").unwrap();
        writeln!(divider, "-+---------{RESET}").unwrap();
        output.push_str(&divider);

        Self { output, divider, id_width }
    }

    pub(crate) fn row(&mut self, id: usize, cells: Arguments<'_>, state: LoadState) {
        let (color, label) = match state {
            LoadState::Loaded => (GREEN, "loaded"),
            LoadState::Unloaded => (GRAY, "unloaded"),
            LoadState::Failed => (RED, "failed"),
        };

        writeln!(
            self.output,
            "{CYAN}\u{a0}\u{a0}{id:\u{a0}>width$}{GRAY} | {WHITE}{cells}{GRAY} | {color}{label}{RESET}",
            width = self.id_width,
        )
        .unwrap();
    }

    pub(crate) fn description(&mut self, text: &str) {
        if !text.is_empty() {
            writeln!(self.output, "{GRAY}{}{text}{RESET}", "\u{a0}".repeat(self.id_width + 5)).unwrap();
        }
    }

    pub(crate) fn finish(mut self) -> String {
        self.output.push_str(&self.divider);
        self.output
    }
}
