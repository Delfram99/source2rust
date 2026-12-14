use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::ffi::{CString, c_void};
use std::path::{Path, PathBuf};

use libloading::Library;
use source2rust_abi::{EXTENSION_ABI_VERSION, RSExtensionApi, RSGetExtensionApi, RSHostApi};

mod catalog;
mod listing;

use catalog::Catalog;
pub(crate) use listing::list;

struct Loaded {
    name: String,
    api: RSExtensionApi,
    library: Library,
    _shadow: Option<crate::plugins::ShadowLibrary>,
}

struct State {
    game_directory: PathBuf,
    host: RSHostApi,
    catalog: Catalog,
    loaded: Vec<Loaded>,
    loading: BTreeSet<String>,
    sys_users: BTreeSet<usize>,
    stopping: bool,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    static CALL_DEPTH: Cell<usize> = const { Cell::new(0) };
}

struct CallScope;

impl CallScope {
    fn enter() -> Self {
        CALL_DEPTH.set(CALL_DEPTH.get() + 1);
        Self
    }
}

impl Drop for CallScope {
    fn drop(&mut self) {
        CALL_DEPTH.set(CALL_DEPTH.get() - 1);
    }
}

struct Loading(String);

impl Drop for Loading {
    fn drop(&mut self) {
        STATE.with_borrow_mut(|state| {
            if let Some(state) = state {
                state.loading.remove(&self.0);
            }
        });
    }
}

pub(crate) fn initialize(host: &RSHostApi, base: &Path) {
    let directory = base.join("addons/source2rust");
    let catalog = catalog::discover(&directory.join("extensions")).unwrap_or_else(|error| {
        log::error!("Cannot discover extensions: {error}");
        Default::default()
    });

    STATE.with_borrow_mut(|state| {
        *state = Some(State {
            game_directory: base.to_owned(),
            host: *host,
            catalog,
            loaded: Vec::new(),
            loading: BTreeSet::new(),
            sys_users: BTreeSet::new(),
            stopping: false,
        })
    });
}

pub(crate) fn find(name: &str) -> *const c_void {
    let owner = crate::plugins::active_plugin();
    let provider = STATE.with_borrow(|state| {
        let state = state.as_ref()?;
        shared_binding_id(name)
            .map(|id| format!("bindings:{id}"))
            .or_else(|| state.catalog.providers.get(name).cloned())
    });
    let Some(provider) = provider else {
        return std::ptr::null();
    };

    let loaded = STATE.with_borrow(|state| state.as_ref().is_some_and(|s| s.loaded.iter().any(|e| e.name == provider)));
    if !loaded && !crate::plugins::can_register(owner) {
        return std::ptr::null();
    }

    match load(&provider) {
        Ok(api) => {
            let interface = CString::new(name).expect("validated interface name");

            let _call = CallScope::enter();
            let result = unsafe { api.get_interface.unwrap()(interface.as_ptr()) };

            if result.is_null() {
                log::error!("Extension '{provider}' does not provide its declared interface {name:?}");
            } else if name.ends_with(".Api001")
                && (name.starts_with("RS.Sdk.") || name.starts_with("RS.Bindings."))
                && crate::plugins::can_register(owner)
            {
                STATE.with_borrow_mut(|state| state.as_mut().unwrap().sys_users.insert(owner));
            }
            result
        }
        Err(error) => {
            log::error!("Cannot load extension '{provider}': {error}");
            std::ptr::null()
        }
    }
}

fn shared_binding_id(interface: &str) -> Option<&str> {
    let (id, table) = interface.strip_prefix("RS.Bindings.cs2.")?.split_once('.')?;
    (matches!(table, "Api001" | "Diagnostics001") && id.len() == 64 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
        .then_some(id)
}

pub(crate) fn uses_sys(owner: usize) -> bool {
    STATE.with_borrow(|state| state.as_ref().is_some_and(|state| state.sys_users.contains(&owner)))
}

pub(crate) fn busy() -> bool {
    CALL_DEPTH.get() != 0
        || STATE.with_borrow(|s| {
            s.as_ref()
                .is_some_and(|s| s.stopping || !s.loading.is_empty() || s.loaded.iter().any(|e| unsafe { e.api.is_busy.unwrap()() }))
        })
}

pub(crate) fn clear_plugin(owner: usize) {
    STATE.with_borrow_mut(|state| {
        if let Some(state) = state {
            state.sys_users.remove(&owner);
        }
    });

    let _call = CallScope::enter();

    let _lifecycle = crate::plugins::ActivePlugin::enter(0);
    for api in apis().iter().rev() {
        unsafe { api.clear_plugin.unwrap()(owner) };
    }
}

pub(crate) fn shutdown() {
    let _lifecycle = crate::plugins::ActivePlugin::enter(0);

    STATE.with_borrow_mut(|state| {
        if let Some(state) = state {
            state.stopping = true;
        }
    });

    loop {
        let loaded = STATE.with_borrow_mut(|state| state.as_mut()?.loaded.pop());
        let Some(loaded) = loaded else {
            break;
        };

        unsafe { loaded.api.on_unload.unwrap()() };
        if let Err(error) = loaded.library.close() {
            log::error!(
                "Cannot close extension '{}': {}",
                loaded.name,
                crate::library::describe_error(error)
            );
        }
    }

    STATE.with_borrow_mut(|state| *state = None);
}

fn load(name: &str) -> Result<RSExtensionApi, String> {
    if let Some(api) = STATE.with_borrow(|state| state.as_ref()?.loaded.iter().find(|e| e.name == name).map(|e| e.api)) {
        return Ok(api);
    }

    let (dependencies, directory, game_directory, host) = STATE.with_borrow_mut(|state| {
        let state = state.as_mut().ok_or("extension manager is not running")?;
        if state.stopping {
            return Err("extensions are shutting down".to_owned());
        }

        let framework = state.game_directory.join("addons/source2rust");
        let (dependencies, directory) = if name.starts_with("bindings:") {
            (Vec::new(), framework.join("plugins").join(crate::plugins::BINDINGS_DIRECTORY))
        } else {
            let manifest = state
                .catalog
                .manifests
                .get(name)
                .ok_or_else(|| format!("extension '{name}' is not installed"))?;
            (manifest.dependencies.clone(), framework.join("extensions"))
        };
        if !state.loading.insert(name.to_owned()) {
            return Err(format!("cyclic extension dependency involving '{name}'"));
        }
        Ok((dependencies, directory, state.game_directory.clone(), state.host))
    })?;

    let _loading = Loading(name.to_owned());
    for dependency in &dependencies {
        load(dependency)?;
    }

    let _lifecycle = crate::plugins::ActivePlugin::enter(0);
    let (platform, suffix) = if cfg!(windows) {
        ("win64", "dll")
    } else {
        ("linuxsteamrt64", "so")
    };

    let filename = name.strip_prefix("bindings:").unwrap_or(name);
    let path = directory.join(platform).join(format!("{filename}.{suffix}"));
    let path = std::fs::canonicalize(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let root = std::fs::canonicalize(&directory).map_err(|e| e.to_string())?;
    if !path.starts_with(root) {
        return Err(format!("extension '{name}' resolves outside {}", directory.display()));
    }

    // Another plugin package may overwrite this shared file while the server is running.
    let shadow = if name.starts_with("bindings:") {
        Some(crate::plugins::copy_library(&path, &game_directory).map_err(|e| e.to_string())?.0)
    } else {
        None
    };
    let load_path = shadow.as_ref().map_or(path.as_path(), |copy| copy.path());
    // SAFETY: Installed extensions and their native initializers must satisfy the host ABI.
    let library = unsafe { crate::library::open(load_path) }?;
    let entry = unsafe { library.get::<RSGetExtensionApi>(b"rs_extension_entry\0") }.map_err(crate::library::describe_error)?;
    let pointer = unsafe { entry(EXTENSION_ABI_VERSION) };
    if pointer.is_null() || unsafe { (*pointer).size } != std::mem::size_of::<RSExtensionApi>() as u32 {
        return Err(format!("extension '{name}' has an incompatible ABI"));
    }

    let api = unsafe { *pointer };
    if api.version != EXTENSION_ABI_VERSION
        || api.on_load.is_none()
        || api.on_unload.is_none()
        || api.get_interface.is_none()
        || api.is_busy.is_none()
        || api.clear_plugin.is_none()
    {
        return Err(format!("extension '{name}' has an invalid API"));
    }

    if !unsafe { api.on_load.unwrap()(&host) } {
        return Err(format!("extension '{name}' initialization failed"));
    }

    STATE.with_borrow_mut(|state| {
        state.as_mut().unwrap().loaded.push(Loaded {
            name: name.to_owned(),
            api,
            library,
            _shadow: shadow,
        })
    });

    log::info!("Loaded extension '{name}'");
    Ok(api)
}

fn apis() -> Vec<RSExtensionApi> {
    STATE.with_borrow(|state| state.as_ref().map(|s| s.loaded.iter().map(|e| e.api).collect()).unwrap_or_default())
}

#[cfg(test)]
mod tests;
