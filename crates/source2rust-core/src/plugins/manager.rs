use std::collections::HashSet;
use std::ffi::CStr;
use std::fs::{File, Metadata};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use libloading::Library;
use source2rust_abi::{
    API_VERSION, S2RGetPluginApi, S2RGetPluginDependency, S2RGetPluginLifecycleApi, S2RHostApi, S2RPluginApi, S2RPluginLifecycleApi,
};
use unicode_width::UnicodeWidthStr;

use super::{ActivePlugin, dependencies, discovery};
use crate::dispatch::listener_dispatch;

struct LoadedPlugin {
    id: usize,
    slot: usize,
    name: String,
    version: String,
    author: String,
    description: String,
    path: PathBuf,
    api: S2RPluginApi,
    lifecycle: Option<S2RPluginLifecycleApi>,
    library: Library,
    _shadow: tempfile::TempPath,
    dependencies: Vec<String>,
    watch: FileWatch,
}

impl LoadedPlugin {
    fn load(&self, host: &S2RHostApi, hot_reload: bool) -> bool {
        let _active = ActivePlugin::enter(self.id);
        unsafe {
            match self.lifecycle {
                Some(api) => api.on_load.expect("validated lifecycle on_load")(host, hot_reload),
                None => self.api.on_load.expect("validated on_load")(host),
            }
        }
    }

    fn unload(self, hot_reload: bool) {
        crate::interfaces::begin_unload(self.id);
        {
            let _active = ActivePlugin::enter(self.id);
            unsafe {
                match self.lifecycle {
                    Some(api) => api.on_unload.expect("validated lifecycle on_unload")(hot_reload),
                    None => self.api.on_unload.expect("validated on_unload")(),
                }
            };
        }

        crate::extensions::clear_plugin(self.id);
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
    next_poll: Instant,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    length: u64,
    modified: SystemTime,
    created: Option<SystemTime>,
}

impl FileStamp {
    fn read(metadata: &Metadata) -> io::Result<Self> {
        Ok(Self {
            length: metadata.len(),
            modified: metadata.modified()?,
            created: metadata.created().ok(),
        })
    }
}

struct FileWatch {
    current: FileStamp,
    pending: Option<FileStamp>,
    blocked: Option<String>,
}

impl FileWatch {
    fn new(current: FileStamp) -> Self {
        Self {
            current,
            pending: None,
            blocked: None,
        }
    }

    fn observe(&mut self, stamp: Option<FileStamp>) -> bool {
        if stamp.is_none() || stamp == Some(self.current) {
            self.pending = None;
            self.blocked = None;
            return false;
        }
        if self.pending != stamp {
            self.pending = stamp;
            self.blocked = None;
            return false;
        }
        true
    }
}

struct Slot {
    path: PathBuf,
    name: String,
    version: String,
    author: String,
    description: String,
    failed: bool,
}

impl Slot {
    fn discovered(path: PathBuf, directory: &Path) -> Self {
        let name = path
            .strip_prefix(directory)
            .unwrap_or(&path)
            .to_string_lossy()
            .chars()
            .map(|c| if c.is_control() { '\u{fffd}' } else { c })
            .collect();
        Self {
            path,
            name,
            version: "-".into(),
            author: "-".into(),
            description: String::new(),
            failed: false,
        }
    }
}

impl PluginManager {
    pub(super) fn load(host: &S2RHostApi, directory: &Path, hot_reload: bool) -> std::io::Result<Self> {
        let paths = discovery::discover(directory)?;
        let total = paths.len();
        log::info!("Found {total} plugin(s).");

        let mut manager = Self {
            plugins: Vec::new(),
            slots: Vec::new(),
            directory: directory.canonicalize()?,
            host: *host,
            next_owner: 1,
            next_poll: Instant::now() + Duration::from_secs(1),
        };
        let mut candidates = Vec::new();
        let mut names = HashSet::new();

        for path in paths {
            manager.slots.push(Slot::discovered(path.clone(), &manager.directory));
            let slot = manager.slots.len();
            match manager.open_one(slot, &path) {
                Ok(Some(plugin)) => {
                    manager.remember(&plugin);
                    if names.insert(plugin.name.clone()) {
                        candidates.push(Some(plugin));
                    } else {
                        manager.slots[slot - 1].failed = true;
                        log::error!("Cannot load plugin '{}': duplicate name '{}'", path.display(), plugin.name);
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
            let success = plugin.load(host, hot_reload);
            if !success {
                log::error!("Cannot load plugin '{}': on_load failed", plugin.path.display());
                manager.slots[plugin.slot - 1].failed = true;
                plugin.unload(hot_reload);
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
        let (shadow, stamp) = copy_library(path).map_err(|error| format!("cannot copy library: {error}"))?;
        self.open_shadow(slot, path, shadow, stamp)
    }

    fn open_shadow(
        &mut self,
        slot: usize,
        path: &Path,
        shadow: tempfile::TempPath,
        stamp: FileStamp,
    ) -> Result<Option<LoadedPlugin>, String> {
        let id = self.next_owner;
        self.next_owner = id.checked_add(1).ok_or("plugin owner IDs exhausted")?;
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

        let lifecycle = match unsafe { library.get::<S2RGetPluginLifecycleApi>(b"s2r_get_plugin_lifecycle_api\0") } {
            Ok(entry) => {
                let pointer = unsafe { entry(API_VERSION) };
                if pointer.is_null() {
                    return Err("plugin does not support the lifecycle API version".into());
                }
                let version = unsafe { (&raw const (*pointer).version).read() };
                let size = unsafe { (&raw const (*pointer).struct_size).read() };
                if version != API_VERSION || size as usize != size_of::<S2RPluginLifecycleApi>() {
                    return Err(format!("incompatible lifecycle API (version {version}, size {size})"));
                }
                let api = unsafe { pointer.read() };
                if api.on_load.is_none() || api.on_unload.is_none() {
                    return Err("missing lifecycle callback".into());
                }
                Some(api)
            }
            Err(_) => None,
        };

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
        let author = unsafe { metadata_text(api.info.author, 128, "-") };
        let description = unsafe { metadata_text(api.info.description, 512, "") };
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
            author,
            description,
            path: path.to_owned(),
            api,
            lifecycle,
            library,
            _shadow: shadow,
            dependencies,
            watch: FileWatch::new(stamp),
        }))
    }

    fn remember(&mut self, plugin: &LoadedPlugin) {
        let slot = Slot {
            path: plugin.path.clone(),
            name: plugin.name.clone(),
            version: plugin.version.clone(),
            author: plugin.author.clone(),
            description: plugin.description.clone(),
            failed: false,
        };
        self.slots[plugin.slot - 1] = slot;
    }

    fn refresh(&mut self) -> Result<(), String> {
        for path in discovery::discover(&self.directory).map_err(|error| error.to_string())? {
            if self.slots.iter().any(|slot| slot.path == path) {
                continue;
            }
            self.slots.push(Slot::discovered(path, &self.directory));
        }
        Ok(())
    }

    fn list(&mut self) -> Result<String, String> {
        self.refresh()?;
        const RESET: &str = "\x1b[0m";
        const ORANGE: &str = "\x1b[1;38;2;255;165;0m";
        const CYAN: &str = "\x1b[0;38;2;56;189;248m";
        const WHITE: &str = "\x1b[0;38;2;238;238;238m";
        const GRAY: &str = "\x1b[0;38;2;148;163;184m";
        const GREEN: &str = "\x1b[0;38;2;0;190;0m";
        const RED: &str = "\x1b[0;38;2;220;50;47m";

        let name_width = self.slots.iter().map(|slot| slot.name.width()).max().unwrap_or(6).max(6);
        let version_width = self.slots.iter().map(|slot| slot.version.width()).max().unwrap_or(7).max(7);
        let author_width = self.slots.iter().map(|slot| slot.author.width()).max().unwrap_or(6).max(6);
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
        use std::fmt::Write;
        writeln!(
            output,
            "{CYAN}\u{a0}\u{a0}{:\u{a0}>id_width$}{GRAY} | {CYAN}{:\u{a0}<name_width$}{GRAY} | {CYAN}{:\u{a0}<version_width$}{GRAY} | {CYAN}{:\u{a0}<author_width$}{GRAY} | {CYAN}State{RESET}",
            "ID", "Plugin", "Version", "Author",
        )
        .unwrap();
        output.push_str(&divider);
        for (index, slot) in self.slots.iter().enumerate() {
            let (state, color) = if self.plugins.iter().any(|plugin| plugin.slot == index + 1) {
                ("loaded", GREEN)
            } else if slot.failed {
                ("failed", RED)
            } else {
                ("unloaded", GRAY)
            };
            writeln!(
                output,
                "{CYAN}\u{a0}\u{a0}{:\u{a0}>id_width$}{GRAY} | {WHITE}{}{name_padding}{GRAY} | {}{version_padding} | {}{author_padding} | {color}{state}{RESET}",
                index + 1,
                slot.name,
                slot.version,
                slot.author,
                name_padding = "\u{a0}".repeat(name_width - slot.name.width()),
                version_padding = "\u{a0}".repeat(version_width - slot.version.width()),
                author_padding = "\u{a0}".repeat(author_width - slot.author.width()),
            )
            .unwrap();
            if !slot.description.is_empty() {
                writeln!(
                    output,
                    "{GRAY}{}{description}{RESET}",
                    "\u{a0}".repeat(id_width + 5),
                    description = slot.description
                )
                .unwrap();
            }
        }
        output.push_str(&divider);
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
            self.plugins.remove(current.unwrap()).unload(true);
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
        if expected.is_some_and(|stamp| stamp != plugin.watch.current) {
            return Err("Plugin changed before reload; waiting for the file to settle".into());
        }
        if action == "reload" && plugin.name != self.slots[slot - 1].name {
            return Err("Reload cannot change a plugin's name; unload it and use load instead".into());
        }
        if current.is_none() {
            self.remember(&plugin);
        }
        self.check_candidate(&plugin)?;
        let rollback = current
            .map(|index| copy_library(&self.plugins[index]._shadow).map(|(shadow, _)| shadow))
            .transpose()
            .map_err(|error| format!("Cannot preserve the running plugin for rollback: {error}"))?;
        if let Some(index) = current {
            self.plugins.remove(index).unload(true);
        }
        self.remember(&plugin);
        let success = plugin.load(&self.host, true);
        if !success {
            let stamp = plugin.watch.current;
            self.slots[slot - 1].failed = true;
            plugin.unload(true);
            if let Some(shadow) = rollback {
                return Err(match self.restore(slot, &path, shadow, stamp) {
                    Ok(version) => format!("Plugin #{slot} failed in on_load; restored previous version ({version})"),
                    Err(error) => format!("Plugin #{slot} failed in on_load; rollback failed: {error}; plugin is now unloaded"),
                });
            }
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

    fn check_candidate(&self, plugin: &LoadedPlugin) -> Result<(), String> {
        let slot = plugin.slot;
        if self.plugins.iter().any(|loaded| loaded.slot != slot && loaded.name == plugin.name) {
            return Err(format!("Plugin name '{}' is already loaded", plugin.name));
        }
        for dependency in &plugin.dependencies {
            if dependency == &plugin.name || !self.plugins.iter().any(|loaded| loaded.slot != slot && &loaded.name == dependency) {
                return Err(format!("Required plugin '{dependency}' is not loaded"));
            }
        }
        Ok(())
    }

    fn restore(&mut self, slot: usize, path: &Path, shadow: tempfile::TempPath, stamp: FileStamp) -> Result<String, String> {
        let plugin = self
            .open_shadow(slot, path, shadow, stamp)?
            .ok_or("previous library has no Source2Rust entry point")?;
        self.check_candidate(&plugin)?;
        if !plugin.load(&self.host, true) {
            plugin.unload(true);
            return Err("previous version's on_load failed".into());
        }
        self.remember(&plugin);
        let version = plugin.version.clone();
        self.plugins.push(plugin);
        Ok(version)
    }

    pub(super) fn unload(&mut self) {
        while !self.plugins.is_empty() {
            let index = (0..self.plugins.len())
                .rev()
                .find(|&index| self.check_dependents(index).is_ok())
                .unwrap_or(self.plugins.len() - 1);
            self.plugins.remove(index).unload(false);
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
                .and_then(|metadata| FileStamp::read(&metadata))
                .ok();
            if plugin.watch.observe(stamp) {
                ready.push((plugin.slot, stamp.unwrap()));
            }
        }
        for (slot, stamp) in ready {
            let Some(index) = self.plugins.iter().position(|plugin| plugin.slot == slot) else {
                continue;
            };
            if let Err(error) = self.check_dependents(index) {
                let plugin = &mut self.plugins[index];
                if plugin.watch.blocked.as_ref() != Some(&error) {
                    log::warn!("Hot reload deferred: {error}");
                    plugin.watch.blocked = Some(error);
                }
                continue;
            }
            self.plugins[index].watch = FileWatch::new(stamp);
            match self.execute("reload", slot, Some(stamp)) {
                Ok(message) => log::info!("Hot reload: {message}"),
                Err(error) => log::error!("Hot reload #{slot}: {error}"),
            }
        }
    }
}

unsafe fn metadata_text(pointer: *const core::ffi::c_char, limit: usize, fallback: &str) -> String {
    if pointer.is_null() {
        return fallback.into();
    }
    let text: String = unsafe { CStr::from_ptr(pointer) }
        .to_string_lossy()
        .chars()
        .take(limit)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let text = text.trim();
    if text.is_empty() { fallback.into() } else { text.into() }
}

fn copy_library(path: &Path) -> io::Result<(tempfile::TempPath, FileStamp)> {
    let mut source = File::open(path)?;
    let before = FileStamp::read(&source.metadata()?)?;
    let suffix = format!(".{}", path.extension().unwrap_or_default().to_string_lossy());
    let mut copy = tempfile::Builder::new()
        .prefix(".source2rust-")
        .suffix(&suffix)
        .tempfile_in(path.parent().ok_or_else(|| io::Error::other("library has no parent"))?)?;
    let count = io::copy(&mut source, &mut copy)?;
    copy.flush()?;
    let after = FileStamp::read(&source.metadata()?)?;
    if count != before.length || before != after || before != FileStamp::read(&std::fs::metadata(path)?)? {
        return Err(io::Error::other("plugin changed while copying; finish the build and retry"));
    }
    Ok((copy.into_temp_path(), before))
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
    fn optional_metadata_is_bounded_and_safe_for_console_lines() {
        assert_eq!(unsafe { metadata_text(std::ptr::null(), 128, "-") }, "-");
        assert_eq!(unsafe { metadata_text(c" \t\n".as_ptr(), 512, "") }, "");
        assert_eq!(unsafe { metadata_text(c"Author\n\x1b[31m".as_ptr(), 128, "-") }, "Author  [31m");
        assert_eq!(unsafe { metadata_text(c"description".as_ptr(), 4, "") }, "desc");
    }

    #[test]
    fn listing_discovers_files_without_opening_libraries() {
        let directory = tempfile::tempdir().unwrap();
        let directory = directory.path().canonicalize().unwrap();
        let mut manager = PluginManager {
            plugins: Vec::new(),
            slots: Vec::new(),
            directory: directory.clone(),
            host: S2RHostApi {
                version: API_VERSION as i32,
                get_interface: interface,
                log,
            },
            next_owner: 1,
            next_poll: Instant::now(),
        };
        let subdirectory = directory.join("new");
        std::fs::create_dir(&subdirectory).unwrap();
        let path = subdirectory.join(if cfg!(windows) { "plugin.dll" } else { "plugin.so" });
        std::fs::write(&path, b"not a library").unwrap();
        let output = manager.command("list", "").unwrap();
        assert!(output.contains(&path.strip_prefix(&directory).unwrap().to_string_lossy().to_string()));
        assert_eq!(manager.slots.len(), 1);
        assert_eq!(manager.slots[0].version, "-");
        assert!(!manager.slots[0].failed);
        assert_eq!(manager.next_owner, 1);
        assert_eq!(std::fs::read_dir(&subdirectory).unwrap().count(), 1);

        assert!(manager.command("load", "#1").is_err());
        assert!(manager.slots[0].failed);
        let next_owner = manager.next_owner;
        std::fs::remove_file(path).unwrap();
        manager.list().unwrap();
        assert_eq!(manager.slots.len(), 1);
        assert_eq!(manager.select("#1"), Ok(1));
        assert_eq!(manager.next_owner, next_owner);
        assert_eq!(std::fs::read_dir(&subdirectory).unwrap().count(), 0);
    }

    #[test]
    fn discovered_filenames_cannot_inject_console_control_sequences() {
        let directory = Path::new("plugins");
        let slot = Slot::discovered(directory.join("plugin\x1b[31m\n.so"), directory);
        assert!(!slot.name.chars().any(char::is_control));
    }

    #[test]
    fn plugin_list_aligns_unicode_names_and_versions_by_display_width() {
        fn check_columns(output: &str, expected: &[usize]) -> usize {
            let plain: String = output
                .split('\x1b')
                .map(|part| {
                    if part.starts_with('[') {
                        part.split_once('m').unwrap().1
                    } else {
                        part
                    }
                })
                .collect();
            let mut rows = 0;
            for line in plain.lines().skip(1).filter(|line| line.contains('|')) {
                let positions: Vec<_> = line.match_indices('|').map(|(index, _)| line[..index].width()).collect();
                assert_eq!(positions, expected, "{line:?}");
                rows += 1;
            }
            rows
        }

        let directory = tempfile::tempdir().unwrap();
        let mut manager = PluginManager {
            plugins: Vec::new(),
            slots: Vec::new(),
            directory: directory.path().to_owned(),
            host: S2RHostApi {
                version: API_VERSION as i32,
                get_interface: interface,
                log,
            },
            next_owner: 1,
            next_poll: Instant::now(),
        };
        assert_eq!(check_columns(&manager.list().unwrap(), &[5, 14, 24, 33]), 1);
        let metadata = [
            ("ASCII", "1.0.0-rc.12"),
            (
                "\u{63d2}\u{4ef6}\u{6d4b}\u{8bd5}",
                "\u{7248}\u{672c}\u{ff11}\u{ff12}\u{ff13}\u{ff14}",
            ),
            ("Cafe\u{301}", "e\u{301}"),
            ("\u{1f469}\u{200d}\u{1f4bb}", "\u{1f1f8}\u{1f1f0}"),
            ("\u{420}\u{443}\u{441}\u{441}\u{43a}\u{438}\u{439}", "1.0"),
        ];
        for (index, (name, version)) in metadata.iter().enumerate() {
            manager.slots.push(Slot {
                path: directory.path().join(format!("plugin{index}.so")),
                name: (*name).into(),
                version: (*version).into(),
                author: (*name).into(),
                description: if index == 0 { "Optional description".into() } else { String::new() },
                failed: false,
            });
        }
        let output = manager.list().unwrap();
        assert_eq!(check_columns(&output, &[5, 16, 31, 42]), metadata.len() + 1);
        assert!(output.contains(&format!("{}Optional description", "\u{a0}".repeat(7))));
        for (name, version) in metadata {
            assert!(output.contains(name));
            assert!(output.contains(version));
        }
    }

    #[test]
    fn selectors_reject_ambiguity_and_keep_unloaded_ids() {
        let directory = tempfile::tempdir().unwrap();
        let directory = directory.path().to_owned();
        let mut manager = PluginManager {
            plugins: Vec::new(),
            slots: Vec::new(),
            directory: directory.clone(),
            next_owner: 1,
            next_poll: Instant::now(),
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
                author: "-".into(),
                description: String::new(),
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
        let (first, _) = copy_library(&original).unwrap();
        std::fs::write(&original, b"version two").unwrap();
        let (second, _) = copy_library(&original).unwrap();
        assert_ne!(first.to_path_buf(), second.to_path_buf());
        assert_eq!(std::fs::read(&first).unwrap(), b"version one");
        assert_eq!(std::fs::read(&second).unwrap(), b"version two");
        assert_eq!(discovery::discover(directory.path()).unwrap(), [original.canonicalize().unwrap()]);
        let path = first.to_path_buf();
        drop(first);
        assert!(!path.exists());
        assert!(second.exists());
    }

    #[test]
    fn watcher_waits_for_stable_changes_and_does_not_retry_the_same_binary() {
        let initial = FileStamp {
            length: 10,
            modified: SystemTime::UNIX_EPOCH,
            created: None,
        };
        let changed = FileStamp { length: 20, ..initial };
        let complete = FileStamp { length: 30, ..initial };
        let mut watch = FileWatch::new(initial);
        assert!(!watch.observe(Some(initial)));
        assert!(!watch.observe(Some(changed)));
        assert!(!watch.observe(Some(complete)));
        assert!(!watch.observe(None));
        assert!(!watch.observe(Some(complete)));
        assert!(watch.observe(Some(complete)));
        watch = FileWatch::new(complete);
        assert!(!watch.observe(Some(complete)));
        assert!(!watch.observe(Some(complete)));
        assert!(!watch.observe(Some(initial)));
        assert!(watch.observe(Some(initial)));
    }
}
