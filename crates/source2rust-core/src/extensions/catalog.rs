use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Manifest {
    name: String,
    interfaces: Vec<String>,
    #[serde(default)]
    pub(super) dependencies: Vec<String>,
}

#[derive(Default)]
pub(super) struct Catalog {
    pub(super) manifests: BTreeMap<String, Manifest>,
    pub(super) providers: BTreeMap<String, String>,
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

fn read_manifest(path: &Path) -> Result<Manifest, String> {
    let manifest: Manifest = serde_json::from_slice(&std::fs::read(path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    if !valid_name(&manifest.name)
        || path.file_stem().and_then(|s| s.to_str()) != Some(&manifest.name)
        || manifest.interfaces.is_empty()
        || manifest.dependencies.iter().any(|d| !valid_name(d))
    {
        return Err("invalid name, dependencies or empty interface list".into());
    }

    let mut interfaces = BTreeSet::new();

    for interface in &manifest.interfaces {
        if interface.is_empty()
            || interface.len() > 256
            || !interface
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b':' | b'.'))
            || !interfaces.insert(interface)
        {
            return Err(format!("invalid or repeated interface {interface:?}"));
        }
    }

    Ok(manifest)
}

pub(super) fn discover(directory: &Path) -> Result<Catalog, String> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Default::default()),
        Err(error) => return Err(error.to_string()),
    };

    let mut catalog = Catalog::default();
    let mut conflicts = BTreeSet::new();

    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }

        let manifest = match read_manifest(&path) {
            Ok(manifest) => manifest,
            Err(error) => {
                log::error!("Ignoring extension manifest {}: {error}", path.display());
                continue;
            }
        };

        for interface in &manifest.interfaces {
            if catalog.providers.insert(interface.clone(), manifest.name.clone()).is_some() {
                conflicts.insert(interface.clone());
            }
        }
        catalog.manifests.insert(manifest.name.clone(), manifest);
    }

    for interface in conflicts {
        catalog.providers.remove(&interface);
        log::error!("Multiple extension providers for {interface}; interface disabled");
    }

    Ok(catalog)
}
