use std::collections::HashSet;
use std::ffi::CStr;
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use libloading::Library;
use source2rust_abi::{API_VERSION, S2RGetPluginApi, S2RGetPluginDependency, S2RHostApi, S2RPluginApi};

use super::{ActivePlugin, dependencies, discovery};
use crate::dispatch::listener_dispatch;

struct LoadedPlugin {
    id: usize,
    slot: usize,
    name: String,
    version: String,
    path: PathBuf,
    api: S2RPluginApi,
    library: Library,
    _shadow: tempfile::TempPath,
    dependencies: Vec<String>,
}

impl LoadedPlugin {
    fn unload(self) {
        crate::interfaces::begin_unload(self.id);
        {
            let _active = ActivePlugin::enter(self.id);
            unsafe { self.api.on_unload.expect("validated on_unload")() };
        }

        crate::interfaces::clear_plugin(self.id);
        crate::timers::clear_plugin(self.id);
        crate::menus::clear_plugin(self.id);
        crate::tasks::clear_plugin(self.id);
        unsafe { source2rust_host::convars::clear_plugin(self.id) };
        listener_dispatch::clear_plugin(self.id);
        unsafe { source2rust_host::events::commands::clear_plugin(self.id) };
        unsafe { source2rust_host::events::game_events::clear_plugin(self.id) };
        unsafe { source2rust_host::events::entity_outputs::clear_plugin(self.id) };
        unsafe { source2rust_host::user_messages::clear_plugin(self.id) };
        source2rust_host::engine::clear_plugin_resources(self.id);
        source2rust_host::gamedata::clear_plugin(self.id);
        source2rust_host::native_functions::clear_plugin(self.id);
        source2rust_host::typed_hooks::clear_plugin(self.id);
        match self.library.close() {
            Ok(()) => log::info!("Unloaded plugin '{}'", self.name),
            Err(error) => log::error!("Cannot close plugin '{}': {error}", self.path.display()),
        }
        crate::interfaces::finish_unload(self.id);
    }
}

pub(super) struct PluginManager {
    plugins: Vec<LoadedPlugin>,
    slots: Vec<Slot>,
    directory: PathBuf,
    host: S2RHostApi,
    next_owner: usize,
}

struct Slot {
    path: PathBuf,
    name: String,
    version: String,
    failed: bool,
}

impl PluginManager {
    pub(super) fn load(host: &S2RHostApi, directory: &Path) -> std::io::Result<Self> {
        let paths = discovery::discover(directory)?;
        let total = paths.len();
        log::info!("Found {total} plugin(s).");

        let mut manager = Self {
            plugins: Vec::new(),
            slots: Vec::new(),
            directory: directory.canonicalize()?,
            host: *host,
            next_owner: 1,
        };
        let mut candidates = Vec::new();
        let mut names = HashSet::new();

        for path in paths {
            match manager.open_one(manager.slots.len() + 1, &path) {
                Ok(Some(plugin)) => {
                    if names.insert(plugin.name.clone()) {
                        manager.remember(&plugin);
                        candidates.push(Some(plugin));
                    } else {
                        log::error!("Cannot load plugin '{}': duplicate name '{}'", path.display(), plugin.name);
                    }
                }
                Ok(None) => {}
                Err(error) => log::error!("Cannot load plugin '{}': {error}", path.display()),
            }
        }

        let descriptors: Vec<_> = candidates
            .iter()
            .map(|plugin| {
                let plugin = plugin.as_ref().unwrap();
                (plugin.name.as_str(), plugin.dependencies.as_slice())
            })
            .collect();
        let (order, failures) = dependencies::load_order(&descriptors);
        for (id, error) in failures {
            log::error!("Cannot load plugin '{}': {error}", candidates[id].as_ref().unwrap().path.display());
            manager.slots[candidates[id].as_ref().unwrap().slot - 1].failed = true;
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
            log::info!("Loading plugin '{}'.", plugin.name);
            let success = {
                let _active = ActivePlugin::enter(plugin.id);
                unsafe { plugin.api.on_load.expect("validated on_load")(host) }
            };
            if !success {
                log::error!("Cannot load plugin '{}': on_load failed", plugin.path.display());
                manager.slots[plugin.slot - 1].failed = true;
                plugin.unload();
                continue;
            }
            log::info!("Plugin '{}' loaded successfully.", plugin.name);
            loaded_names.insert(plugin.name.clone());
            manager.plugins.push(plugin);
        }
        let loaded = manager.plugins.len();
        log::info!("Loaded {loaded}/{total} plugin(s).");
        Ok(manager)
    }

    fn open_one(&mut self, slot: usize, path: &Path) -> Result<Option<LoadedPlugin>, String> {
        let id = self.next_owner;
        self.next_owner = id.checked_add(1).ok_or("plugin owner IDs exhausted")?;
        let shadow = copy_library(path).map_err(|error| format!("cannot copy library: {error}"))?;
        let library = unsafe { open_library(&shadow) }.map_err(|error| error.to_string())?;
        let entry = match unsafe { library.get::<S2RGetPluginApi>(b"s2r_get_plugin_api\0") } {
            Ok(entry) => entry,
            Err(_) => {
                log::warn!("Skipping '{}': no s2r_get_plugin_api entry point", path.display());
                return Ok(None);
            }
        };

        let pointer = unsafe { entry(API_VERSION) };
        if pointer.is_null() {
            return Err(format!("plugin does not support API version {API_VERSION}"));
        }

        // Read the fixed header before accessing the rest of the table.
        let version = unsafe { (&raw const (*pointer).version).read() };
        let size = unsafe { (&raw const (*pointer).struct_size).read() };
        if version != API_VERSION || size as usize != size_of::<S2RPluginApi>() {
            return Err(format!("incompatible plugin API (version {version}, size {size})"));
        }

        let api = unsafe { pointer.read() };
        api.on_load.ok_or("missing on_load callback")?;
        if api.on_unload.is_none() {
            return Err("missing on_unload callback".into());
        }
        if api.info.name.is_null() {
            return Err("missing plugin name".into());
        }

        let name = unsafe { CStr::from_ptr(api.info.name) }
            .to_str()
            .map_err(|_| "plugin name is not UTF-8")?
            .to_owned();
        if name.trim().is_empty() || name.len() > 256 || name.chars().any(char::is_control) {
            return Err("plugin name must be 1-256 UTF-8 bytes without control characters".into());
        }
        let version = if api.info.version.is_null() {
            "-".to_owned()
        } else {
            unsafe { CStr::from_ptr(api.info.version) }
                .to_string_lossy()
                .chars()
                .filter(|c| !c.is_control())
                .take(64)
                .collect()
        };
        let mut dependencies = Vec::new();
        if let Ok(get_dependency) = unsafe { library.get::<S2RGetPluginDependency>(b"s2r_get_plugin_dependency\0") } {
            for index in 0.. {
                let dependency = unsafe { get_dependency(index) };
                if dependency.is_null() {
                    break;
                }
                let dependency = unsafe { CStr::from_ptr(dependency) }
                    .to_str()
                    .map_err(|_| "dependency name is not UTF-8")?;
                if dependency.trim().is_empty() {
                    return Err("empty dependency name".into());
                }
                dependencies.push(dependency.to_owned());
            }
        }

        Ok(Some(LoadedPlugin {
            id,
            slot,
            name,
            version,
            path: path.to_owned(),
            api,
            library,
            _shadow: shadow,
            dependencies,
        }))
    }

    fn remember(&mut self, plugin: &LoadedPlugin) {
        let slot = Slot {
            path: plugin.path.clone(),
            name: plugin.name.clone(),
            version: plugin.version.clone(),
            failed: false,
        };
        if plugin.slot > self.slots.len() {
            self.slots.push(slot);
        } else {
            self.slots[plugin.slot - 1] = slot;
        }
    }

    fn refresh(&mut self) -> Result<(), String> {
        for path in discovery::discover(&self.directory).map_err(|error| error.to_string())? {
            if self.slots.iter().any(|slot| slot.path == path) {
                continue;
            }
            match self.open_one(self.slots.len() + 1, &path) {
                Ok(Some(plugin)) => self.remember(&plugin),
                Ok(None) => {}
                Err(error) => log::error!("Cannot inspect plugin '{}': {error}", path.display()),
            }
        }
        Ok(())
    }

    fn list(&mut self) -> Result<String, String> {
        self.refresh()?;
        let mut output = format!("\nSource2Rust | {} loaded / {} known\n", self.plugins.len(), self.slots.len());
        let width = self.slots.iter().map(|slot| slot.name.chars().count()).max().unwrap_or(6).max(6);
        use std::fmt::Write;
        writeln!(output, "  {:>3}  {:width$}  {:<12}  State", "ID", "Plugin", "Version").unwrap();
        for (index, slot) in self.slots.iter().enumerate() {
            let state = if self.plugins.iter().any(|plugin| plugin.slot == index + 1) {
                "loaded"
            } else if slot.failed {
                "failed"
            } else {
                "unloaded"
            };
            writeln!(output, "  {:>3}  {:width$}  {:<12}  {state}", index + 1, slot.name, slot.version).unwrap();
        }
        output.push('\n');
        Ok(output)
    }

    fn select(&self, selector: &str) -> Result<usize, String> {
        if let Some(id) = selector.strip_prefix('#') {
            return id
                .parse::<usize>()
                .ok()
                .filter(|&id| id > 0 && id <= self.slots.len())
                .ok_or_else(|| format!("Unknown plugin ID '{selector}'"));
        }
        let numeric = selector.parse::<usize>().ok();
        let matches: Vec<_> = self
            .slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| {
                (numeric == Some(index + 1)
                    || slot.name.eq_ignore_ascii_case(selector)
                    || discovery::matches(&self.directory, &slot.path, selector))
                .then_some(index + 1)
            })
            .collect();
        match matches.as_slice() {
            [id] => Ok(*id),
            [] => Err(format!(
                "Unknown plugin '{selector}'; use 's2r plugins list' to see available plugins"
            )),
            _ => Err(format!(
                "Ambiguous plugin '{selector}' (IDs {matches:?}); use #ID or a relative file path"
            )),
        }
    }

    fn check_dependents(&self, index: usize) -> Result<(), String> {
        let target = &self.plugins[index];
        let consumers = crate::interfaces::consumers(target.id);
        let blockers: Vec<_> = self
            .plugins
            .iter()
            .filter(|plugin| plugin.id != target.id && (plugin.dependencies.contains(&target.name) || consumers.contains(&plugin.id)))
            .map(|plugin| format!("#{} {}", plugin.slot, plugin.name))
            .collect();
        if blockers.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "'{}' is required by {}; unload those plugins first",
                target.name,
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
        let slot = self.select(selector)?;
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
            self.plugins.remove(current.unwrap()).unload();
            self.slots[slot - 1].failed = false;
            return Ok(format!("Unloaded #{slot} {}", self.slots[slot - 1].name));
        }
        let path = self.slots[slot - 1].path.clone();
        // Only files still discoverable under the plugin directory may be loaded.
        if !discovery::discover(&self.directory)
            .map_err(|error| error.to_string())?
            .contains(&path)
        {
            return Err(format!("Plugin file '{}' is missing or is a link", path.display()));
        }
        let plugin = self.open_one(slot, &path)?.ok_or("library has no Source2Rust plugin entry point")?;
        if action == "reload" && plugin.name != self.slots[slot - 1].name {
            return Err("Reload cannot change a plugin's name; unload it and use load instead".into());
        }
        if self.plugins.iter().any(|loaded| loaded.slot != slot && loaded.name == plugin.name) {
            return Err(format!("Plugin name '{}' is already loaded", plugin.name));
        }
        for dependency in &plugin.dependencies {
            if dependency == &plugin.name || !self.plugins.iter().any(|loaded| loaded.slot != slot && &loaded.name == dependency) {
                return Err(format!("Required plugin '{dependency}' is not loaded"));
            }
        }
        if let Some(index) = current {
            self.plugins.remove(index).unload();
        }
        self.remember(&plugin);
        let success = {
            let _active = ActivePlugin::enter(plugin.id);
            unsafe { plugin.api.on_load.expect("validated on_load")(&self.host) }
        };
        if !success {
            self.slots[slot - 1].failed = true;
            plugin.unload();
            return Err(format!("Plugin #{slot} failed in on_load and is now unloaded; see the plugin log"));
        }
        let message = format!(
            "{} #{slot} {} ({})",
            if action == "reload" { "Reloaded" } else { "Loaded" },
            plugin.name,
            plugin.version
        );
        self.plugins.push(plugin);
        Ok(message)
    }

    pub(super) fn unload(&mut self) {
        while !self.plugins.is_empty() {
            let index = (0..self.plugins.len())
                .rev()
                .find(|&index| self.check_dependents(index).is_ok())
                .unwrap_or(self.plugins.len() - 1);
            self.plugins.remove(index).unload();
        }
    }
}

fn copy_library(path: &Path) -> io::Result<tempfile::TempPath> {
    let mut source = File::open(path)?;
    let before = source.metadata()?;
    let suffix = format!(".{}", path.extension().unwrap_or_default().to_string_lossy());
    let mut copy = tempfile::Builder::new()
        .prefix(".source2rust-")
        .suffix(&suffix)
        .tempfile_in(path.parent().ok_or_else(|| io::Error::other("library has no parent"))?)?;
    let count = io::copy(&mut source, &mut copy)?;
    copy.flush()?;
    let after = source.metadata()?;
    if count != before.len() || before.len() != after.len() || before.modified()? != after.modified()? {
        return Err(io::Error::other("plugin changed while copying; finish the build and retry"));
    }
    Ok(copy.into_temp_path())
}

unsafe fn open_library(path: &Path) -> Result<Library, libloading::Error> {
    #[cfg(windows)]
    {
        use libloading::os::windows::{LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, Library};
        unsafe { Library::load_with_flags(path, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS) }.map(Into::into)
    }
    #[cfg(not(windows))]
    {
        use libloading::os::unix::{Library, RTLD_LOCAL, RTLD_NOW};
        unsafe { Library::open(Some(path), RTLD_NOW | RTLD_LOCAL) }.map(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{c_char, c_void};

    unsafe extern "C" fn interface(_: *const c_char, _: i32) -> *const c_void {
        std::ptr::null()
    }
    unsafe extern "C" fn log(_: u32, _: *const c_char) {}

    #[test]
    fn selectors_reject_ambiguity_and_keep_unloaded_ids() {
        let directory = tempfile::tempdir().unwrap();
        let directory = directory.path().to_owned();
        let mut manager = PluginManager {
            plugins: Vec::new(),
            slots: Vec::new(),
            directory: directory.clone(),
            next_owner: 1,
            host: S2RHostApi {
                version: API_VERSION as i32,
                get_interface: interface,
                log,
            },
        };
        for (file, name) in [("a/plugin.so", "My Plugin"), ("b/plugin.so", "1"), ("c/third.so", "Third")] {
            manager.slots.push(Slot {
                path: directory.join(file),
                name: name.into(),
                version: "1".into(),
                failed: false,
            });
        }
        assert_eq!(manager.select("#1"), Ok(1));
        assert!(manager.select("1").unwrap_err().contains("Ambiguous"));
        assert_eq!(manager.select("my plugin"), Ok(1));
        assert_eq!(manager.select("a/plugin.so"), Ok(1));
        assert_eq!(manager.select("a\\plugin.so"), Ok(1));
        assert_eq!(manager.select("third"), Ok(3));
        assert!(manager.select("plugin.so").unwrap_err().contains("Ambiguous"));
        for selector in ["0", "#0", "#4", "../plugin.so", ""] {
            assert!(manager.select(selector).is_err());
        }
        assert!(manager.command("unload", "#1").unwrap_err().contains("not loaded"));
        assert_eq!(manager.select("#3"), Ok(3));
    }

    #[test]
    fn shadow_copies_are_independent_hidden_and_removed_on_drop() {
        let directory = tempfile::tempdir().unwrap();
        let original = directory.path().join(if cfg!(windows) { "plugin.dll" } else { "plugin.so" });
        std::fs::write(&original, b"version one").unwrap();
        let first = copy_library(&original).unwrap();
        std::fs::write(&original, b"version two").unwrap();
        let second = copy_library(&original).unwrap();
        assert_ne!(first.to_path_buf(), second.to_path_buf());
        assert_eq!(std::fs::read(&first).unwrap(), b"version one");
        assert_eq!(std::fs::read(&second).unwrap(), b"version two");
        assert_eq!(discovery::discover(directory.path()).unwrap(), [original.canonicalize().unwrap()]);
        let path = first.to_path_buf();
        drop(first);
        assert!(!path.exists());
        assert!(second.exists());
    }
}
