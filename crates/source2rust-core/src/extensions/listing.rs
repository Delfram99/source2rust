use std::collections::BTreeMap;

use super::STATE;
use crate::console::{ConsoleList, LoadState};

pub(crate) fn list() -> Result<String, String> {
    STATE.with_borrow(|state| {
        let state = state.as_ref().ok_or("Extension manager is not running")?;

        let mut rows: BTreeMap<_, _> = state
            .catalog
            .manifests
            .keys()
            .map(|name| (name.as_str(), LoadState::Unloaded))
            .collect();
        // Loaded providers can also come from plugins/_bindings, without a manifest.
        rows.extend(state.loaded.iter().map(|extension| (extension.name.as_str(), LoadState::Loaded)));

        let name_width = rows.keys().map(|name| name.len()).max().unwrap_or(0).max("Extension".len());
        let mut table = ConsoleList::new(
            "Extensions",
            state.loaded.len(),
            rows.len(),
            rows.len(),
            &[("Extension", name_width)],
        );

        for (index, (name, status)) in rows.into_iter().enumerate() {
            table.row(index + 1, format_args!("{name:\u{a0}<name_width$}"), status);
        }

        Ok(table.finish())
    })
}
