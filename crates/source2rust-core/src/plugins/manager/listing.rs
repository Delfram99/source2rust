use std::fmt::Write;

use unicode_width::UnicodeWidthStr;

use super::PluginManager;

const RESET: &str = "\x1b[0m";
const ORANGE: &str = "\x1b[1;38;2;255;165;0m";
const CYAN: &str = "\x1b[0;38;2;56;189;248m";
const WHITE: &str = "\x1b[0;38;2;238;238;238m";
const GRAY: &str = "\x1b[0;38;2;148;163;184m";
const GREEN: &str = "\x1b[0;38;2;0;190;0m";
const RED: &str = "\x1b[0;38;2;220;50;47m";

impl PluginManager {
    pub(super) fn list(&mut self) -> Result<String, String> {
        self.refresh()?;

        let rows: Vec<_> = self
            .slots
            .iter()
            .enumerate()
            .map(|(index, slot)| {
                let loaded = self.plugins.iter().find(|plugin| plugin.slot == index + 1);
                let uses_sys = loaded.map_or(slot.last_used_sys && !slot.failed, |plugin| crate::extensions::uses_sys(plugin.id));
                let suffix = if uses_sys { " [Sys]" } else { "" };
                (slot, loaded.is_some(), suffix)
            })
            .collect();

        let name_width = rows
            .iter()
            .map(|(slot, _, suffix)| slot.info.name.width() + suffix.len())
            .max()
            .unwrap_or(6)
            .max(6);
        let version_width = self.slots.iter().map(|slot| slot.info.version.width()).max().unwrap_or(7).max(7);
        let author_width = self.slots.iter().map(|slot| slot.info.author.width()).max().unwrap_or(6).max(6);
        let id_width = self.slots.len().to_string().len().max(2);

        let divider = format!(
            "{GRAY}\u{a0}\u{a0}{}-+-{}-+-{}-+-{}-+---------{RESET}\n",
            "-".repeat(id_width),
            "-".repeat(name_width),
            "-".repeat(version_width),
            "-".repeat(author_width),
        );

        let mut output = format!(
            "{ORANGE}Plugins{GRAY} | {GREEN}{} loaded{GRAY} / {WHITE}{} known{RESET}\n",
            self.plugins.len(),
            self.slots.len(),
        );
        writeln!(
            output,
            "{CYAN}\u{a0}\u{a0}{:\u{a0}>id_width$}{GRAY} | {CYAN}{:\u{a0}<name_width$}{GRAY} | {CYAN}{:\u{a0}<version_width$}{GRAY} | {CYAN}{:\u{a0}<author_width$}{GRAY} | {CYAN}State{RESET}",
            "ID", "Plugin", "Version", "Author",
        )
        .unwrap();
        output.push_str(&divider);

        for (index, (slot, loaded, suffix)) in rows.into_iter().enumerate() {
            let (state, color) = if loaded {
                ("loaded", GREEN)
            } else if slot.failed {
                ("failed", RED)
            } else {
                ("unloaded", GRAY)
            };

            writeln!(
                output,
                "{CYAN}\u{a0}\u{a0}{:\u{a0}>id_width$}{GRAY} | {WHITE}{}{GRAY}{suffix}{name_padding} | {}{version_padding} | {}{author_padding} | {color}{state}{RESET}",
                index + 1,
                slot.info.name,
                slot.info.version,
                slot.info.author,
                name_padding = "\u{a0}".repeat(name_width - slot.info.name.width() - suffix.len()),
                version_padding = "\u{a0}".repeat(version_width - slot.info.version.width()),
                author_padding = "\u{a0}".repeat(author_width - slot.info.author.width()),
            )
            .unwrap();

            if !slot.info.description.is_empty() {
                writeln!(
                    output,
                    "{GRAY}{}{description}{RESET}",
                    "\u{a0}".repeat(id_width + 5),
                    description = slot.info.description
                )
                .unwrap();
            }
        }

        output.push_str(&divider);
        Ok(output)
    }
}
