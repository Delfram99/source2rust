use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{CString, c_void};
use std::path::{Path, PathBuf};

use libloading::Library;
use serde::Deserialize;
use source2rust_abi::{EXTENSION_ABI_VERSION, S2RExtensionApi, S2RGetExtensionApi, S2RHostApi};

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    name: String,
    interfaces: Vec<String>,
    #[serde(default)]
    dependencies: Vec<String>,
}

struct Loaded {
    name: String,
    api: S2RExtensionApi,
    library: Library,
}

struct State {
    directory: PathBuf,
    host: S2RHostApi,
    manifests: BTreeMap<String, Manifest>,
    providers: BTreeMap<String, String>,
    loaded: Vec<Loaded>,
    loading: BTreeSet<String>,
    sys_users: BTreeSet<usize>,
    stopping: bool,
}

#[derive(Default)]
struct Catalog {
    manifests: BTreeMap<String, Manifest>,
    providers: BTreeMap<String, String>,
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

pub(crate) fn initialize(host: &S2RHostApi, base: &Path) {
    let directory = base.join("addons/source2rust/extensions");
    let catalog = discover(&directory).unwrap_or_else(|error| {
        log::error!("Cannot discover extensions: {error}");
        Default::default()
    });
    STATE.with_borrow_mut(|state| {
        *state = Some(State {
            directory,
            host: *host,
            manifests: catalog.manifests,
            providers: catalog.providers,
            loaded: Vec::new(),
            loading: BTreeSet::new(),
            sys_users: BTreeSet::new(),
            stopping: false,
        })
    });
}

pub(crate) fn find(name: &str) -> *const c_void {
    let owner = crate::plugins::active_plugin();
    let provider = STATE.with_borrow(|state| state.as_ref()?.providers.get(name).cloned());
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
                && (name.starts_with("S2R.Sdk.") || name.starts_with("S2R.Bindings."))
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
            log::error!("Cannot close extension '{}': {error}", loaded.name);
        }
    }
    STATE.with_borrow_mut(|state| *state = None);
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

fn discover(directory: &Path) -> Result<Catalog, String> {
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

fn load(name: &str) -> Result<S2RExtensionApi, String> {
    if let Some(api) = STATE.with_borrow(|state| state.as_ref()?.loaded.iter().find(|e| e.name == name).map(|e| e.api)) {
        return Ok(api);
    }
    let (manifest, directory, host) = STATE.with_borrow_mut(|state| {
        let state = state.as_mut().ok_or("extension manager is not running")?;
        if state.stopping {
            return Err("extensions are shutting down".to_owned());
        }
        let manifest = state
            .manifests
            .get(name)
            .cloned()
            .ok_or_else(|| format!("extension '{name}' is not installed"))?;
        if !state.loading.insert(name.to_owned()) {
            return Err(format!("cyclic extension dependency involving '{name}'"));
        }
        Ok((manifest, state.directory.clone(), state.host))
    })?;
    let _loading = Loading(name.to_owned());
    for dependency in &manifest.dependencies {
        load(dependency)?;
    }
    let _lifecycle = crate::plugins::ActivePlugin::enter(0);
    let (platform, suffix) = if cfg!(windows) {
        ("win64", "dll")
    } else {
        ("linuxsteamrt64", "so")
    };
    let path = directory.join(platform).join(format!("{name}.{suffix}"));
    let path = std::fs::canonicalize(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let root = std::fs::canonicalize(&directory).map_err(|e| e.to_string())?;
    if !path.starts_with(root) {
        return Err(format!("extension '{name}' resolves outside extensions directory"));
    }
    let library = open_library(&path).map_err(|e| e.to_string())?;
    let entry = unsafe { library.get::<S2RGetExtensionApi>(b"s2r_extension_entry\0") }.map_err(|e| e.to_string())?;
    let pointer = unsafe { entry(EXTENSION_ABI_VERSION) };
    if pointer.is_null() || unsafe { (*pointer).size } != std::mem::size_of::<S2RExtensionApi>() as u32 {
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
        })
    });
    log::info!("Loaded extension '{name}'");
    Ok(api)
}

fn apis() -> Vec<S2RExtensionApi> {
    STATE.with_borrow(|state| state.as_ref().map(|s| s.loaded.iter().map(|e| e.api).collect()).unwrap_or_default())
}

fn open_library(path: &Path) -> Result<Library, libloading::Error> {
    #[cfg(windows)]
    {
        use libloading::os::windows::{LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, Library};
        unsafe { Library::load_with_flags(path, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS).map(Into::into) }
    }
    #[cfg(unix)]
    {
        unsafe {
            libloading::os::unix::Library::open(Some(path), libloading::os::unix::RTLD_NOW | libloading::os::unix::RTLD_LOCAL)
                .map(Into::into)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{CStr, c_char};

    thread_local! { static EVENTS: RefCell<Vec<(String, bool)>> = const { RefCell::new(Vec::new()) }; }

    unsafe extern "C" fn query(name: *const c_char, _: i32) -> *const c_void {
        find(unsafe { CStr::from_ptr(name) }.to_str().unwrap())
    }

    unsafe extern "C" fn log(_: u32, text: *const c_char) {
        EVENTS.with_borrow_mut(|events| events.push((unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned(), busy())));
    }

    fn host() -> S2RHostApi {
        S2RHostApi {
            version: 1,
            get_interface: query,
            log,
        }
    }

    fn manifest(directory: &Path, name: &str, dependencies: &[&str]) {
        std::fs::create_dir_all(directory).unwrap();
        std::fs::write(
            directory.join(format!("{name}.json")),
            serde_json::to_vec(&serde_json::json!({
                "name": name, "interfaces": [format!("test.{name}")], "dependencies": dependencies,
            }))
            .unwrap(),
        )
        .unwrap();
    }

    fn fixture(directory: &Path, name: &str, interface: &str, dependency: &str, size: &str, success: bool) {
        let target = if cfg!(windows) {
            "x86_64-pc-windows-msvc"
        } else {
            "x86_64-unknown-linux-gnu"
        };
        let platform = if cfg!(windows) { "win64" } else { "linuxsteamrt64" };
        let output = directory.join(platform);
        std::fs::create_dir_all(&output).unwrap();
        let source = output.join(format!("{name}.cpp"));
        let header = env!("S2R_ABI_HEADER").replace('\\', "/");
        std::fs::write(
            &source,
            format!(
                r#"
#include "{header}"
#include <cstring>
static S2RHostApi host;
static int value;
static bool load(const S2RHostApi* api) {{
    host = *api; host.log(1, "load {name}");
    return {success} && (!*"{dependency}" || host.get_interface("{dependency}", 1));
}}
static void unload() {{ host.log(1, "unload {name}"); }}
static void clear(uintptr_t) {{ host.log(1, "clear {name}"); }}
static bool busy() {{ return false; }}
static const void* query(const char* name) {{ return std::strcmp(name, "{interface}") ? nullptr : &value; }}
#ifdef _WIN32
#define EXPORT __declspec(dllexport)
#else
#define EXPORT __attribute__((visibility("default")))
#endif
extern "C" EXPORT const S2RExtensionApi* s2r_extension_entry(uint32_t version) {{
    static const S2RExtensionApi api{{{size}, EXTENSION_ABI_VERSION, load, unload, query, busy, clear}};
    return version == EXTENSION_ABI_VERSION ? &api : nullptr;
}}
"#
            ),
        )
        .unwrap();
        let compiler = cc::Build::new()
            .cpp(true)
            .target(target)
            .host(target)
            .opt_level(0)
            .cargo_metadata(false)
            .get_compiler();
        let mut command = compiler.to_command();
        command.current_dir(&output);
        if cfg!(windows) {
            command
                .args(["/nologo", "/std:c++20", "/EHsc", "/MD", "/LD"])
                .arg(&source)
                .arg("/link")
                .arg(format!("/OUT:{name}.dll"))
                .arg(format!("/IMPLIB:{name}.lib"));
        } else {
            command
                .args(["-std=c++20", "-shared", "-fPIC"])
                .arg(&source)
                .arg("-o")
                .arg(format!("{name}.so"));
        }
        let result = command.output().unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }

    #[test]
    fn lazy_loading_keeps_dependencies_alive_and_rejects_bad_extensions() {
        let base = tempfile::tempdir().unwrap();
        let directory = base.path().join("addons/source2rust/extensions");
        for (name, dependencies) in [("base", vec![]), ("leaf", vec!["base"]), ("bad", vec![]), ("failed", vec![])] {
            manifest(&directory, name, &dependencies);
        }
        fixture(&directory, "base", "test.base", "", "sizeof(S2RExtensionApi)", true);
        fixture(&directory, "leaf", "test.leaf", "test.base", "sizeof(S2RExtensionApi)", true);
        fixture(&directory, "bad", "test.bad", "", "8", true);
        fixture(&directory, "failed", "test.failed", "", "sizeof(S2RExtensionApi)", false);
        EVENTS.with_borrow_mut(Vec::clear);
        initialize(&host(), base.path());
        assert!(EVENTS.with_borrow(Vec::is_empty));
        assert!(find("test.leaf").is_null());
        let _owner = crate::plugins::ActivePlugin::enter(42);
        assert!(find("test.unknown").is_null());
        assert!(find("test.bad").is_null());
        assert!(EVENTS.with_borrow(Vec::is_empty));
        assert!(find("test.failed").is_null());
        assert!(find("test.failed").is_null());
        EVENTS.with_borrow_mut(Vec::clear);
        let first = find("test.leaf");
        assert!(!first.is_null());
        assert_eq!(crate::plugins::active_plugin(), 42);
        assert_eq!(find("test.leaf"), first);
        assert!(!busy());
        STATE.with_borrow_mut(|_| assert!(crate::exports::s2r_extensions_busy()));
        clear_plugin(42);
        assert_eq!(find("test.leaf"), first);
        shutdown();
        assert!(!busy());
        let events = EVENTS.take();
        assert_eq!(
            events.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(),
            ["load base", "load leaf", "clear leaf", "clear base", "unload leaf", "unload base"]
        );
        assert!(events.iter().all(|(_, busy)| *busy));
    }

    #[test]
    fn only_plugins_that_obtain_a_sys_resolver_are_marked() {
        let base = tempfile::tempdir().unwrap();
        let directory = base.path().join("addons/source2rust/extensions");
        std::fs::create_dir_all(&directory).unwrap();
        for (provider, interface) in [
            ("stock", "S2R.Sdk.cs2.Api001"),
            ("custom", "S2R.Bindings.cs2.test.Api001"),
            ("other", "Other.Api001"),
        ] {
            std::fs::write(
                directory.join(format!("{provider}.json")),
                serde_json::json!({
                    "name": provider, "interfaces": [interface, format!("S2R.Bindings.cs2.{provider}.Api001")],
                })
                .to_string(),
            )
            .unwrap();
            fixture(&directory, provider, interface, "", "sizeof(S2RExtensionApi)", true);
        }
        initialize(&host(), base.path());
        let _owner = crate::plugins::ActivePlugin::enter(1);
        assert!(!find("Other.Api001").is_null());
        assert!(find("S2R.Bindings.cs2.stock.Api001").is_null());
        assert!(!uses_sys(1));
        assert!(!find("S2R.Sdk.cs2.Api001").is_null());
        assert!(uses_sys(1));
        {
            let _core = crate::plugins::ActivePlugin::enter(0);
            assert!(!find("S2R.Sdk.cs2.Api001").is_null());
            assert!(!uses_sys(0));
        }
        let _next = crate::plugins::ActivePlugin::enter(2);
        assert!(!uses_sys(2));
        assert!(!find("S2R.Bindings.cs2.test.Api001").is_null());
        clear_plugin(1);
        assert!(!uses_sys(1));
        assert!(uses_sys(2));
        shutdown();
        assert!(!uses_sys(2));
    }

    #[test]
    fn manifests_reject_conflicts_traversal_and_dependency_cycles_without_loading() {
        let base = tempfile::tempdir().unwrap();
        let directory = base.path().join("addons/source2rust/extensions");
        manifest(&directory, "a", &["b"]);
        manifest(&directory, "b", &["a"]);
        initialize(&host(), base.path());
        assert!(load("a").err().unwrap().contains("cyclic"));
        assert!(!busy());
        assert!(load("missing").err().unwrap().contains("not installed"));
        shutdown();
        std::fs::write(directory.join("b.json"), r#"{"name":"b","interfaces":["test.a"]}"#).unwrap();
        assert!(!discover(&directory).unwrap().providers.contains_key("test.a"));
        std::fs::write(
            directory.join("b.json"),
            r#"{"name":"b","interfaces":["test.b"],"dependencies":["../a"]}"#,
        )
        .unwrap();
        let catalog = discover(&directory).unwrap();
        assert!(catalog.providers.contains_key("test.a"));
        assert!(!catalog.manifests.contains_key("b"));
        std::fs::write(directory.join("broken.json"), "{").unwrap();
        assert!(discover(&directory).unwrap().providers.contains_key("test.a"));
    }
}
