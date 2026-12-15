use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use source2rust_abi::RSHostApi;

use super::{dependencies, discovery};
use binary::LoadedPlugin;
use shadow::{FileStamp, FileWatch, ShadowLibrary, copy_library};

mod binary;
mod listing;
pub(super) mod shadow;

pub(super) struct PluginManager {
    plugins: Vec<LoadedPlugin>,
    slots: Vec<Slot>,
    directory: PathBuf,
    game_directory: PathBuf,
    host: RSHostApi,
    next_owner: usize,
    next_poll: Instant,
}

#[derive(Clone)]
struct PluginInfo {
    name: String,
    version: String,
    author: String,
    description: String,
}

struct Slot {
    path: PathBuf,
    info: PluginInfo,
    on_disk: bool,
    failed: bool,
    last_used_sys: bool,
}

impl Slot {
    fn discovered(path: PathBuf, directory: &Path) -> Self {
        let name = display_path(&path, directory);
        Self {
            path,
            info: PluginInfo {
                name,
                version: "-".into(),
                author: "-".into(),
                description: String::new(),
            },
            on_disk: true,
            failed: false,
            last_used_sys: false,
        }
    }
}

fn display_path(path: &Path, directory: &Path) -> String {
    path.strip_prefix(directory)
        .unwrap_or(path)
        .to_string_lossy()
        .replace(char::is_control, "\u{fffd}")
}

pub(super) struct Startup {
    manager: PluginManager,
    paths: Vec<PathBuf>,
    hot_reload: bool,
}

impl Startup {
    pub(super) fn discover(host: &RSHostApi, directory: &Path, game_directory: &Path, hot_reload: bool) -> std::io::Result<Self> {
        let paths = discovery::discover(directory)?;

        let manager = PluginManager {
            plugins: Vec::new(),
            slots: Vec::new(),
            directory: directory.canonicalize()?,
            game_directory: game_directory.to_owned(),
            host: *host,
            next_owner: 1,
            next_poll: Instant::now() + Duration::from_secs(1),
        };

        Ok(Self {
            manager,
            paths,
            hot_reload,
        })
    }

    pub(super) fn load(self) -> PluginManager {
        let Self {
            mut manager,
            paths,
            hot_reload,
        } = self;

        let total = paths.len();
        log::info!("Found {total} plugin(s).");

        let mut candidates = Vec::new();
        let mut names = HashSet::new();

        for path in paths {
            manager.slots.push(Slot::discovered(path.clone(), &manager.directory));
            let slot = manager.slots.len();

            let candidate = manager.snapshot(&path).and_then(|(mut shadow, stamp)| {
                shadow
                    .share_imports(candidates.iter().flatten(), None)
                    .map_err(|error| error.message)?;
                manager.open_shadow(slot, &path, shadow, stamp)
            });
            match candidate {
                Ok(Some(plugin)) => {
                    manager.remember(&plugin);

                    if names.insert(plugin.info.name.clone()) {
                        candidates.push(Some(plugin));
                    } else {
                        manager.slots[slot - 1].failed = true;
                        log::error!("Cannot load plugin '{}': duplicate name '{}'", path.display(), plugin.info.name);
                    }
                }
                Ok(None) => manager.slots[slot - 1].failed = true,
                Err(error) => {
                    manager.slots[slot - 1].failed = true;
                    log::error!("Cannot load plugin '{}': {error}", path.display());
                }
            }
        }

        let descriptors: Vec<_> = candidates
            .iter()
            .map(|plugin| {
                let plugin = plugin.as_ref().unwrap();
                (plugin.info.name.as_str(), plugin.dependencies.as_slice())
            })
            .collect();
        let (order, failures) = dependencies::load_order(&descriptors);

        for (id, error) in failures {
            let plugin = candidates[id].as_ref().unwrap();
            log::error!("Cannot load plugin '{}': {error}", plugin.path.display());
            manager.slots[plugin.slot - 1].failed = true;
        }

        let mut loaded_names = HashSet::new();
        for id in order {
            let plugin = candidates[id].take().unwrap();

            if let Some(dependency) = plugin.dependencies.iter().find(|name| !loaded_names.contains(name.as_str())) {
                log::error!(
                    "Cannot load plugin '{}': required plugin '{dependency}' failed to load",
                    plugin.path.display()
                );
                manager.slots[plugin.slot - 1].failed = true;
                continue;
            }

            log::info!("Loading plugin '{}'.", plugin.info.name);
            if !plugin.load(&manager.host, &manager.directory, hot_reload) {
                log::error!("Cannot load plugin '{}': on_load failed", plugin.path.display());
                manager.slots[plugin.slot - 1].failed = true;
                plugin.unload(hot_reload);
                continue;
            }

            log::info!("Plugin '{}' loaded successfully.", plugin.info.name);
            loaded_names.insert(plugin.info.name.clone());
            manager.plugins.push(plugin);
        }

        let loaded = manager.plugins.len();
        log::info!("Loaded {loaded}/{total} plugin(s).");

        manager
    }
}

impl PluginManager {
    fn snapshot(&self, path: &Path) -> Result<(ShadowLibrary, FileStamp), String> {
        copy_library(path, &self.game_directory).map_err(|error| format!("cannot copy library: {error}"))
    }

    fn open_shadow(&mut self, slot: usize, path: &Path, shadow: ShadowLibrary, stamp: FileStamp) -> Result<Option<LoadedPlugin>, String> {
        let id = self.next_owner;
        self.next_owner = id.checked_add(1).ok_or("plugin owner IDs exhausted")?;
        LoadedPlugin::open(id, slot, path, shadow, stamp)
    }

    fn remember(&mut self, plugin: &LoadedPlugin) {
        let slot = Slot {
            path: plugin.path.clone(),
            info: plugin.info.clone(),
            on_disk: true,
            failed: false,
            last_used_sys: false,
        };
        self.slots[plugin.slot - 1] = slot;
    }

    fn refresh(&mut self) -> Result<(), String> {
        let paths = discovery::discover(&self.directory).map_err(|error| error.to_string())?;

        // Keep the slot reserved so a returning file gets its original ID.
        for slot in &mut self.slots {
            slot.on_disk = false;
        }

        for path in paths {
            if let Some(slot) = self.slots.iter_mut().find(|slot| slot.path == path) {
                slot.on_disk = true;
            } else {
                self.slots.push(Slot::discovered(path, &self.directory));
            }
        }

        Ok(())
    }

    fn select(&self, action: &str, selector: &str) -> Result<usize, String> {
        if let Some(id) = selector.strip_prefix('#') {
            return id
                .parse::<usize>()
                .ok()
                .filter(|&id| id > 0 && id <= self.slots.len())
                .ok_or_else(|| format!("Unknown plugin ID '{selector}'"));
        }

        let numeric = selector.parse::<usize>().ok();
        let is_loaded = |id| self.plugins.iter().any(|plugin| plugin.slot == id);
        let mut matches: Vec<_> = self
            .slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| {
                let id = index + 1;
                if numeric == Some(id) {
                    return Some(id);
                }

                if !slot.info.name.eq_ignore_ascii_case(selector) && !discovery::matches(&self.directory, &slot.path, selector) {
                    return None;
                }

                (slot.on_disk || is_loaded(id)).then_some(id)
            })
            .collect();

        // Prefer exact spelling only among case variants. Keep file and ID matches.
        if matches.len() > 1 {
            let name = |id: usize| self.slots[id - 1].info.name.as_str();
            if matches.iter().any(|&id| name(id) == selector) {
                matches.retain(|&id| name(id) == selector || !name(id).eq_ignore_ascii_case(selector));
            }
        }

        // Prefer the running copy after a move, but keep known unloaded plugins for diagnostics.
        if action != "load" && matches.len() > 1 {
            let preferred = |&id: &usize| numeric == Some(id) || is_loaded(id);
            if matches.iter().any(preferred) {
                matches.retain(preferred);
            }
        }

        match matches.as_slice() {
            [id] => Ok(*id),
            [] => Err(format!(
                "Unknown plugin '{selector}'; use 'rs plugins list' to see available plugins"
            )),
            _ => Err(format!(
                "Ambiguous plugin '{selector}' (IDs {matches:?}); use #ID or a relative file path"
            )),
        }
    }

    fn check_dependents(&self, index: usize) -> Result<(), String> {
        let target = &self.plugins[index];
        let blockers: Vec<_> = self
            .plugins
            .iter()
            .filter(|plugin| plugin.dependencies.contains(&target.info.name))
            .map(|plugin| format!("#{} {}", plugin.slot, plugin.info.name))
            .collect();

        if blockers.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "'{}' is required by {}; unload those plugins first",
                target.info.name,
                blockers.join(", ")
            ))
        }
    }

    pub(super) fn command(&mut self, action: &str, selector: &str) -> Result<String, String> {
        if !matches!(action, "list" | "load" | "unload" | "reload") {
            return Err(format!("Unknown plugin action '{action}'"));
        }

        if action == "list" {
            return self.list();
        }

        if action == "load" {
            self.refresh()?;
        }

        let slot = self.select(action, selector)?;
        let result = self.execute(action, slot, None);

        if action == "load" && result.is_err() && !self.plugins.iter().any(|plugin| plugin.slot == slot) {
            self.slots[slot - 1].failed = true;
        }

        result
    }

    fn execute(&mut self, action: &str, slot: usize, expected: Option<FileStamp>) -> Result<String, String> {
        let current = self.plugins.iter().position(|plugin| plugin.slot == slot);

        if action == "load" && current.is_some() {
            return Err(format!("Plugin #{slot} is already loaded; use reload"));
        }

        if action != "load" && current.is_none() {
            return Err(format!("Plugin #{slot} is not loaded; use load"));
        }

        if let Some(index) = current {
            self.check_dependents(index)?;
        }

        if action == "unload" {
            let plugin = self.plugins.remove(current.unwrap());
            self.slots[slot - 1].last_used_sys = crate::extensions::uses_sys(plugin.id);
            plugin.unload(true);
            self.slots[slot - 1].failed = false;

            return Ok(format!("Unloaded #{slot} {}", self.slots[slot - 1].info.name));
        }

        // Load already refreshed the catalog before selection. Reload can also come from the file watcher.
        if action == "reload" {
            self.refresh()?;
        }

        let target = &self.slots[slot - 1];
        if !target.on_disk {
            return Err(format!("Plugin file '{}' is missing or is a link", target.path.display()));
        }

        let path = target.path.clone();
        let (mut shadow, stamp) = self.snapshot(&path)?;

        if expected.is_some_and(|expected| stamp != expected) {
            return Err("Plugin changed before reload; waiting for the file to settle".into());
        }

        let watched = current.filter(|_| expected.is_some());
        let previous = watched.map(|index| &self.plugins[index].shadow);
        if let Err(error) = shadow.share_imports(self.plugins.iter().filter(|plugin| plugin.slot != slot), previous) {
            if let Some(index) = watched {
                return Err(self.plugins[index].watch.defer(error));
            }
            return Err(error.message);
        }

        // Consume a stable change only when we can actually try loading it.
        if let Some(index) = watched {
            self.plugins[index].watch = FileWatch::new(stamp);
        }

        let mut rollback = None;

        // Both loaders can reuse a dependency by name. Release local imports
        // before opening the new image, retaining the previous files for rollback.
        if let Some(index) = current
            && self.plugins[index].shadow.has_local_dependencies()
        {
            rollback = Some(self.plugins.remove(index).unload(true));
        }

        let activate = || {
            let plugin = self
                .open_shadow(slot, &path, shadow, stamp)?
                .ok_or("library has no Source2Rust plugin entry point")?;

            if current.is_none() {
                self.remember(&plugin);
            } else if plugin.info.name != self.slots[slot - 1].info.name {
                return Err("Reload cannot change a plugin's name; unload it and use load instead".into());
            }

            self.check_candidate(&plugin)?;

            if let Some(index) = current {
                rollback.get_or_insert_with(|| self.plugins.remove(index).unload(true));
                self.remember(&plugin);
            }

            if !plugin.load(&self.host, &self.directory, true) {
                plugin.unload(true);
                if current.is_none() {
                    return Err(format!("Plugin #{slot} failed in on_load and is now unloaded; see the plugin log"));
                }
                return Err(format!("Plugin #{slot} failed in on_load"));
            }

            Ok(plugin)
        };

        let plugin = activate().map_err(|error| {
            let Some(shadow) = rollback else { return error };
            self.slots[slot - 1].failed = true;
            match self.restore(slot, &path, shadow, stamp) {
                Ok(version) => format!("{error}; restored previous version ({version})"),
                Err(reason) => format!("{error}; rollback failed: {reason}; plugin is now unloaded"),
            }
        })?;

        let message = format!(
            "{} #{slot} {} ({})",
            if action == "reload" { "Reloaded" } else { "Loaded" },
            plugin.info.name,
            plugin.info.version
        );
        self.plugins.push(plugin);
        Ok(message)
    }

    fn check_candidate(&self, plugin: &LoadedPlugin) -> Result<(), String> {
        let slot = plugin.slot;
        if self
            .plugins
            .iter()
            .any(|loaded| loaded.slot != slot && loaded.info.name == plugin.info.name)
        {
            return Err(format!("Plugin name '{}' is already loaded", plugin.info.name));
        }

        for dependency in &plugin.dependencies {
            if dependency == &plugin.info.name
                || !self
                    .plugins
                    .iter()
                    .any(|loaded| loaded.slot != slot && &loaded.info.name == dependency)
            {
                return Err(format!("Required plugin '{dependency}' is not loaded"));
            }
        }

        Ok(())
    }

    fn restore(&mut self, slot: usize, path: &Path, mut shadow: ShadowLibrary, stamp: FileStamp) -> Result<String, String> {
        // Linux may keep a finalized library mapped after dlclose. Load the saved
        // bytes from a fresh file, but keep watching the rejected build's stamp.
        #[cfg(target_os = "linux")]
        {
            shadow = shadow
                .fresh_image()
                .map_err(|error| format!("cannot copy previous library: {error}"))?;
        }

        shadow.share_imports(self.plugins.iter(), None).map_err(|error| error.message)?;
        let plugin = self
            .open_shadow(slot, path, shadow, stamp)?
            .ok_or("previous library has no Source2Rust entry point")?;
        self.check_candidate(&plugin)?;

        if !plugin.load(&self.host, &self.directory, true) {
            plugin.unload(true);
            return Err("previous version's on_load failed".into());
        }

        self.remember(&plugin);
        let version = plugin.info.version.clone();
        self.plugins.push(plugin);
        Ok(version)
    }

    pub(super) fn unload(&mut self) {
        // Startup, reload and rollback always append a plugin after its required providers.
        while let Some(plugin) = self.plugins.pop() {
            plugin.unload(false);
        }
    }

    pub(super) fn poll_changes(&mut self) {
        let now = Instant::now();
        if now < self.next_poll {
            return;
        }

        self.next_poll = now + Duration::from_secs(1);

        let mut ready = Vec::new();
        for plugin in &mut self.plugins {
            let stamp = std::fs::symlink_metadata(&plugin.path)
                .ok()
                .filter(|metadata| metadata.is_file() && !discovery::is_link(metadata))
                .and_then(|metadata| FileStamp::read(&metadata).ok());

            if plugin.watch.observe(stamp) {
                ready.push((plugin.slot, stamp.unwrap(), plugin.watch.waiting_for));
            }
        }

        for (slot, stamp, blocker) in ready {
            // A reload gives the blocker a new owner ID, even if it keeps its slot.
            if blocker.is_some_and(|id| self.plugins.iter().any(|plugin| plugin.id == id)) {
                continue;
            }

            match self.execute("reload", slot, Some(stamp)) {
                Ok(message) => log::info!("Hot reload: {message}"),
                Err(error) => {
                    let Some(plugin) = self
                        .plugins
                        .iter_mut()
                        .find(|plugin| plugin.slot == slot && plugin.watch.current != stamp)
                    else {
                        log::error!("Hot reload #{slot}: {error}");
                        continue;
                    };

                    if plugin.watch.last_error.as_ref() != Some(&error) {
                        log::warn!("Hot reload #{slot} deferred: {error}");
                        plugin.watch.last_error = Some(error);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
