use std::ffi::CStr;
use std::path::{Path, PathBuf};

use libloading::Library;
use source2rust_abi::{API_VERSION, RSGetPluginApi, RSGetPluginDependency, RSHostApi, RSPluginApi, RSPluginInfo};

use super::PluginInfo;
use super::shadow::{FileStamp, FileWatch, ShadowLibrary};
use crate::dispatch::listener_dispatch;
use crate::plugins::ActivePlugin;

pub(super) struct LoadedPlugin {
    pub(super) id: usize,
    pub(super) slot: usize,
    pub(super) info: PluginInfo,
    pub(super) path: PathBuf,
    api: RSPluginApi,
    library: Library,
    // The library must close before Windows can remove the shadow file.
    shadow: ShadowLibrary,
    pub(super) dependencies: Vec<String>,
    pub(super) watch: FileWatch,
}

impl LoadedPlugin {
    pub(super) fn open(id: usize, slot: usize, path: &Path, shadow: ShadowLibrary, stamp: FileStamp) -> Result<Option<Self>, String> {
        // SAFETY: The installed plugin and its native dependencies are trusted to run in the host.
        let library = unsafe { crate::library::open(shadow.path()) }.map_err(|error| error.to_string())?;

        // SAFETY: This reserved symbol has the RSGetPluginApi signature in the plugin ABI.
        let entry = match unsafe { library.get::<RSGetPluginApi>(b"rs_get_plugin_api\0") } {
            Ok(entry) => entry,
            Err(_) => {
                log::warn!("Skipping '{}': no rs_get_plugin_api entry point", path.display());
                return Ok(None);
            }
        };

        // SAFETY: The entry point belongs to the open library and accepts ABI version probes.
        let pointer = unsafe { entry(API_VERSION) };
        if pointer.is_null() {
            return Err(format!("plugin does not support API version {API_VERSION}"));
        }

        // SAFETY: A non-null result guarantees the two header fields even for an incompatible table.
        let (version, size) = unsafe { ((&raw const (*pointer).version).read(), (&raw const (*pointer).struct_size).read()) };
        if version != API_VERSION || size as usize != size_of::<RSPluginApi>() {
            return Err(format!("incompatible plugin API (version {version}, size {size})"));
        }

        // SAFETY: The version and size match, and the owning library is still open.
        let api = unsafe { pointer.read() };
        api.on_load.ok_or("missing on_load callback")?;
        api.on_unload.ok_or("missing on_unload callback")?;
        api.on_finalize.ok_or("missing on_finalize callback")?;

        // SAFETY: The ABI lends metadata strings until the library closes. Copy them now.
        let info = unsafe { PluginInfo::from_abi(api.info) }?;

        // SAFETY: Optional exports in an installed plugin follow its negotiated ABI.
        let dependencies = unsafe { read_dependencies(&library) }?;

        Ok(Some(Self {
            id,
            slot,
            info,
            path: path.to_owned(),
            api,
            library,
            shadow,
            dependencies,
            watch: FileWatch::new(stamp),
        }))
    }

    pub(super) fn load(&self, host: &RSHostApi, directory: &Path, hot_reload: bool) -> bool {
        crate::logging::register_plugin(self.id, super::display_path(&self.path, directory));

        let _active = ActivePlugin::enter(self.id);
        // SAFETY: open validated the callback and self keeps its library loaded.
        unsafe { self.api.on_load.expect("validated on_load")(host, hot_reload) }
    }

    pub(super) fn unload(self, hot_reload: bool) -> ShadowLibrary {
        crate::interfaces::begin_unload(self.id);
        {
            let _active = ActivePlugin::enter(self.id);
            // SAFETY: The library and its owner resources remain live through on_unload.
            unsafe { self.api.on_unload.expect("validated on_unload")(hot_reload) };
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

        {
            let _active = ActivePlugin::enter(self.id);
            // SAFETY: The owner resources have been released while the library is still open.
            unsafe { self.api.on_finalize.expect("validated on_finalize")() };
        }

        crate::logging::remove_plugin(self.id);
        match self.library.close() {
            Ok(()) => log::info!("Unloaded plugin '{}'", self.info.name),
            Err(error) => log::error!("Cannot close plugin '{}': {error}", self.path.display()),
        }
        crate::interfaces::finish_unload(self.id);
        self.shadow
    }
}

impl PluginInfo {
    /// # Safety
    /// Every non-null pointer must refer to a NUL-terminated string valid for this call.
    unsafe fn from_abi(info: RSPluginInfo) -> Result<Self, String> {
        if info.name.is_null() {
            return Err("missing plugin name".into());
        }

        // SAFETY: The required name is non-null and borrowed from the live plugin.
        let name = unsafe { CStr::from_ptr(info.name) }
            .to_str()
            .map_err(|_| "plugin name is not UTF-8")?
            .to_owned();
        if name.trim().is_empty() || name.len() > 256 || name.chars().any(char::is_control) {
            return Err("plugin name must be 1-256 UTF-8 bytes without control characters".into());
        }

        let version = if info.version.is_null() {
            "-".to_owned()
        } else {
            // SAFETY: The optional string is present and valid under the same ABI contract.
            unsafe { CStr::from_ptr(info.version) }
                .to_string_lossy()
                .chars()
                .filter(|c| !c.is_control())
                .take(64)
                .collect()
        };

        // SAFETY: Both optional pointers follow the same string contract.
        let (author, description) = unsafe { (metadata_text(info.author, 128, "-"), metadata_text(info.description, 512, "")) };

        Ok(Self {
            name,
            version,
            author,
            description,
        })
    }
}

/// # Safety
/// If exported, rs_get_plugin_dependency must return a valid plugin-owned C string
/// for each dependency, followed by null.
unsafe fn read_dependencies(library: &Library) -> Result<Vec<String>, String> {
    // SAFETY: The optional symbol has this signature under the plugin ABI.
    let Ok(get_dependency) = (unsafe { library.get::<RSGetPluginDependency>(b"rs_get_plugin_dependency\0") }) else {
        return Ok(Vec::new());
    };

    let mut dependencies = Vec::new();
    for index in 0.. {
        // SAFETY: The export accepts consecutive indices up to its null sentinel.
        let pointer = unsafe { get_dependency(index) };
        if pointer.is_null() {
            break;
        }

        // SAFETY: A non-null name is borrowed from the still-loaded library.
        let dependency = unsafe { CStr::from_ptr(pointer) }
            .to_str()
            .map_err(|_| "dependency name is not UTF-8")?;
        if dependency.trim().is_empty() {
            return Err("empty dependency name".into());
        }
        dependencies.push(dependency.to_owned());
    }

    Ok(dependencies)
}

/// # Safety
/// A non-null pointer must be a NUL-terminated string valid for this call.
unsafe fn metadata_text(pointer: *const core::ffi::c_char, limit: usize, fallback: &str) -> String {
    if pointer.is_null() {
        return fallback.into();
    }

    // SAFETY: The null case was handled above and the caller guarantees the string lifetime.
    let text: String = unsafe { CStr::from_ptr(pointer) }
        .to_string_lossy()
        .chars()
        .take(limit)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let text = text.trim();
    if text.is_empty() { fallback.into() } else { text.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_metadata_is_bounded_and_safe_for_console_lines() {
        assert_eq!(unsafe { metadata_text(std::ptr::null(), 128, "-") }, "-");
        assert_eq!(unsafe { metadata_text(c" \t\n".as_ptr(), 512, "") }, "");
        assert_eq!(unsafe { metadata_text(c"Author\n\x1b[31m".as_ptr(), 128, "-") }, "Author  [31m");
        assert_eq!(unsafe { metadata_text(c"description".as_ptr(), 4, "") }, "desc");
    }
}
