use unicode_width::UnicodeWidthStr;

use super::PluginManager;
use crate::console::{ConsoleList, GRAY, LoadState};

impl PluginManager {
    pub(super) fn list(&mut self) -> Result<String, String> {
        self.refresh()?;

        let rows: Vec<_> = self
            .slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| {
                let id = index + 1;
                let loaded = self.plugins.iter().find(|plugin| plugin.slot == id);
                if loaded.is_none() && !slot.on_disk {
                    return None;
                }

                let uses_sys = loaded.map_or(slot.last_used_sys && !slot.failed, |plugin| crate::extensions::uses_sys(plugin.id));
                let suffix = if uses_sys { " [Sys]" } else { "" };
                Some((id, slot, loaded.is_some(), suffix))
            })
            .collect();

        let name_width = rows
            .iter()
            .map(|(_, slot, _, suffix)| slot.info.name.width() + suffix.len())
            .max()
            .unwrap_or(6)
            .max(6);
        let version_width = rows
            .iter()
            .map(|(_, slot, _, _)| slot.info.version.width())
            .max()
            .unwrap_or(7)
            .max(7);
        let author_width = rows
            .iter()
            .map(|(_, slot, _, _)| slot.info.author.width())
            .max()
            .unwrap_or(6)
            .max(6);

        let mut table = ConsoleList::new(
            "Plugins",
            self.plugins.len(),
            rows.len(),
            rows.last().map_or(0, |row| row.0),
            &[("Plugin", name_width), ("Version", version_width), ("Author", author_width)],
        );

        for (id, slot, loaded, suffix) in rows {
            let state = if loaded {
                LoadState::Loaded
            } else if slot.failed {
                LoadState::Failed
            } else {
                LoadState::Unloaded
            };

            table.row(
                id,
                format_args!(
                    "{}{GRAY}{suffix}{name_padding} | {}{version_padding} | {}{author_padding}",
                    slot.info.name,
                    slot.info.version,
                    slot.info.author,
                    name_padding = "\u{a0}".repeat(name_width - slot.info.name.width() - suffix.len()),
                    version_padding = "\u{a0}".repeat(version_width - slot.info.version.width()),
                    author_padding = "\u{a0}".repeat(author_width - slot.info.author.width()),
                ),
                state,
            );
            table.description(&slot.info.description);
        }

        Ok(table.finish())
    }
}
