use std::collections::HashSet;
use std::ffi::CStr;
use std::path::{Path, PathBuf};

use libloading::Library;
use source2rust_abi::{API_VERSION, S2RGetPluginApi, S2RGetPluginDependency, S2RHostApi, S2RPluginApi};

use super::{ActivePlugin, dependencies, discovery};
use crate::dispatch::listener_dispatch;

struct LoadedPlugin {
    id: usize,
    name: String,
    path: PathBuf,
    api: S2RPluginApi,
    library: Library,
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
    }
}

pub(super) struct PluginManager {
    plugins: Vec<LoadedPlugin>,
}

impl PluginManager {
    pub(super) fn load(host: &S2RHostApi, directory: &Path) -> std::io::Result<Self> {
        let paths = discovery::discover(directory)?;
        let total = paths.len();
        log::info!("Found {total} plugin(s).");

        let mut manager = Self { plugins: Vec::new() };
        let mut candidates = Vec::new();
        let mut names = HashSet::new();

        for (index, path) in paths.into_iter().enumerate() {
            match Self::open_one(index + 1, &path) {
                Ok(Some(plugin)) => {
                    if names.insert(plugin.name.clone()) {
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
        }
        let mut loaded_names = HashSet::new();
        for id in order {
            let plugin = candidates[id].take().unwrap();
            if let Some(dependency) = plugin.dependencies.iter().find(|name| !loaded_names.contains(name.as_str())) {
                log::error!(
                    "Cannot load plugin '{}': required plugin '{dependency}' failed to load",
                    plugin.path.display()
                );
                continue;
            }
            log::info!("Loading plugin '{}'.", plugin.name);
            let success = {
                let _active = ActivePlugin::enter(plugin.id);
                unsafe { plugin.api.on_load.expect("validated on_load")(host) }
            };
            if !success {
                log::error!("Cannot load plugin '{}': on_load failed", plugin.path.display());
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

    fn open_one(id: usize, path: &Path) -> Result<Option<LoadedPlugin>, String> {
        let library = unsafe { open_library(path) }.map_err(|error| error.to_string())?;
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
        if name.trim().is_empty() {
            return Err("empty plugin name".into());
        }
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
            name,
            path: path.to_owned(),
            api,
            library,
            dependencies,
        }))
    }

    pub(super) fn unload(&mut self) {
        while let Some(plugin) = self.plugins.pop() {
            plugin.unload();
        }
    }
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
