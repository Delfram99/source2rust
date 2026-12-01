use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::Result;

#[derive(Deserialize)]
struct Declaration {
    declaration: String,
    status: String,
    reason: String,
}

#[derive(Deserialize)]
struct Report {
    declarations: Vec<Declaration>,
    public_api: BTreeMap<String, String>,
    operation_contracts: BTreeMap<String, String>,
    ergonomic_api: BTreeMap<String, String>,
}

pub(super) struct CoverageChanges {
    pub messages: Vec<String>,
    pub breaking: bool,
}

pub(super) fn coverage_changes(previous: &str, current: &str) -> Result<CoverageChanges> {
    let previous: Report = serde_json::from_str(previous)?;
    let current: Report = serde_json::from_str(current)?;
    let mut changes = CoverageChanges {
        messages: Vec::new(),
        breaking: false,
    };

    for (name, signature) in &previous.ergonomic_api {
        if current.ergonomic_api.get(name) != Some(signature) {
            changes.messages.push(format!("~ ergonomic API: {name}"));
            changes.breaking = true;
        }
    }

    for (name, signature) in &previous.public_api {
        match current.public_api.get(name) {
            Some(new) if new == signature => {}
            new => {
                changes
                    .messages
                    .push(format!("~ {name}: {signature} -> {}", new.map_or("removed", String::as_str)));
                changes.breaking = true;
            }
        }
    }

    let available_contracts: BTreeSet<_> = current.operation_contracts.values().collect();
    for (name, id) in &previous.operation_contracts {
        if !available_contracts.contains(id) {
            changes.messages.push(format!("~ operation ABI: {name}"));
            changes.breaking = true;
        }
    }

    let previous = index_declarations(previous.declarations);
    let current = index_declarations(current.declarations);
    let supported = |status: &str| matches!(status, "generated" | "adapted");

    for (name, old) in &previous {
        match current.get(name) {
            None => {
                changes.messages.push(format!("- {}: {name}", old.status));
                changes.breaking |= supported(&old.status);
            }
            Some(new) if old.status != new.status || old.reason != new.reason => {
                changes
                    .messages
                    .push(format!("~ {name}: {} -> {} ({})", old.status, new.status, new.reason));
                changes.breaking |= supported(&old.status) || new.status == "unsupported";
            }
            _ => {}
        }
    }

    for (name, new) in &current {
        if !previous.contains_key(name) {
            changes.messages.push(format!("+ {}: {name} ({})", new.status, new.reason));
            changes.breaking |= new.status == "unsupported";
        }
    }

    Ok(changes)
}

fn index_declarations(entries: Vec<Declaration>) -> BTreeMap<String, Declaration> {
    entries.into_iter().map(|entry| (entry.declaration.clone(), entry)).collect()
}
