use std::ffi::CStr;
use std::path::{Path, PathBuf};

use libloading::Library;
use source2rust_abi::{API_VERSION, MIN_PLUGIN_API_VERSION, RSGetPluginDependency, RSHostApi, RSPluginApi, RSPluginEntry, RSPluginInfo};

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
    pub(super) shadow: ShadowLibrary,
    pub(super) dependencies: Vec<String>,
    pub(super) watch: FileWatch,
}

impl LoadedPlugin {
    pub(super) fn open(id: usize, slot: usize, path: &Path, shadow: ShadowLibrary, stamp: FileStamp) -> Result<Option<Self>, String> {
        // SAFETY: The installed plugin and its native dependencies are trusted to run in the host.
        let library = unsafe { crate::library::open(shadow.path()) }?;

        // SAFETY: The plugin ABI defines this symbol with the RSPluginEntry signature.
        let entry = match unsafe { library.get::<RSPluginEntry>(b"rs_plugin_entry\0") } {
            Ok(entry) => entry,
            Err(_) => {
                log::warn!("Skipping '{}': no rs_plugin_entry entry point", path.display());
                return Ok(None);
            }
        };

        // SAFETY: The entry belongs to the open library and follows the plugin ABI.
        let api = unsafe { read_plugin_api(entry(), MIN_PLUGIN_API_VERSION..=API_VERSION) }?;
        api.on_load.ok_or("missing on_load callback")?;
        api.on_unload.ok_or("missing on_unload callback")?;
        api.on_finalize.ok_or("missing on_finalize callback")?;

        // SAFETY: The ABI lends metadata strings until the library closes. Copy them now.
        let info = unsafe { PluginInfo::from_abi(api.info) }?;

        // SAFETY: The plugin ABI has been validated before reading optional exports.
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
            Err(error) => log::error!(
                "Cannot close plugin '{}': {}",
                self.path.display(),
                crate::library::describe_error(error)
            ),
        }
        crate::interfaces::finish_unload(self.id);
        self.shadow
    }
}

/// # Safety
/// The pointer must be null or point to a readable ABI header. A matching header promises
/// a complete lifecycle table valid while the plugin library is open.
unsafe fn read_plugin_api(pointer: *const RSPluginApi, supported: std::ops::RangeInclusive<u32>) -> Result<RSPluginApi, String> {
    if pointer.is_null() {
        return Err("rs_plugin_entry returned null".into());
    }

    // SAFETY: Only the first two fields are guaranteed until the header is validated.
    let (version, size) = unsafe { ((&raw const (*pointer).version).read(), (&raw const (*pointer).struct_size).read()) };
    if !supported.contains(&version) {
        return Err(format!("unsupported plugin API {version} (host supports {supported:?})"));
    }
    if size as usize != size_of::<RSPluginApi>() {
        return Err(format!("invalid RSPluginApi size {size} (expected {})", size_of::<RSPluginApi>()));
    }

    // SAFETY: Both fields match the full lifecycle contract.
    Ok(unsafe { pointer.read() })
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
    fn a_breaking_revision_excludes_the_previous_plugin_binary() {
        let directory = tempfile::tempdir().unwrap();
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
        let path = crate::test_library::compile(directory.path(), "previous", &source, &[]);
        let previous = API_VERSION;
        let next = previous + 1;

        // SAFETY: The fixture implements RSPluginEntry and its table lives until the library closes.
        unsafe {
            let library = crate::library::open(&path).unwrap();
            let entry = library.get::<RSPluginEntry>(b"rs_plugin_entry\0").unwrap();
            let table = entry();
            assert_eq!(read_plugin_api(table, previous..=next).unwrap().version, previous);
            assert!(read_plugin_api(table, next..=next).is_err());
        }
    }

    #[test]
    fn refuses_null_and_truncated_lifecycle_tables() {
        // A rejected table must never be read beyond these two fields.
        #[repr(C, align(8))]
        struct Header(u32, u32);
        let short = Header(2, size_of::<Header>() as u32);

        // SAFETY: Both inputs are null or a readable header with an incompatible size.
        unsafe {
            assert!(read_plugin_api(std::ptr::null(), 1..=2).is_err());
            assert!(read_plugin_api(std::ptr::from_ref(&short).cast(), 1..=2).is_err());
        }
    }

    #[test]
    fn optional_metadata_is_bounded_and_safe_for_console_lines() {
        assert_eq!(unsafe { metadata_text(std::ptr::null(), 128, "-") }, "-");
        assert_eq!(unsafe { metadata_text(c" \t\n".as_ptr(), 512, "") }, "");
        assert_eq!(unsafe { metadata_text(c"Author\n\x1b[31m".as_ptr(), 128, "-") }, "Author  [31m");
        assert_eq!(unsafe { metadata_text(c"description".as_ptr(), 4, "") }, "desc");
    }
}
