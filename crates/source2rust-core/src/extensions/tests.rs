use super::catalog::discover;
use super::*;
use crate::console::{GRAY, GREEN, RESET, WHITE};
use std::ffi::{CStr, c_char};

thread_local! {
    static EVENTS: RefCell<Vec<(String, bool)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn query(name: *const c_char, _: i32) -> *const c_void {
    find(unsafe { CStr::from_ptr(name) }.to_str().unwrap())
}

unsafe extern "C" fn log(_: u32, text: *const c_char) {
    EVENTS.with_borrow_mut(|events| events.push((unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned(), busy())));
}

fn host() -> RSHostApi {
    RSHostApi {
        version: 1,
        get_interface: query,
        log,
    }
}

fn assert_listing(expected: &[(&str, bool)]) {
    let output = list().unwrap();
    let loaded = expected.iter().filter(|(_, loaded)| *loaded).count();
    let mut lines = output.lines();

    let title = lines.next().unwrap();
    assert!(title.contains(&format!("{GREEN}{loaded} loaded")));
    assert!(title.contains(&format!("{WHITE}{} known", expected.len())));
    assert!(lines.next().unwrap().contains("Extension"));
    let divider = lines.next().unwrap();

    for &(name, loaded) in expected {
        let line = lines.next().unwrap();
        let (_, columns) = line.split_once(WHITE).unwrap();
        let (actual_name, status) = columns.split_once(GRAY).unwrap();
        assert_eq!(actual_name.trim_end(), name);

        let (color, label) = if loaded { (GREEN, "loaded") } else { (GRAY, "unloaded") };
        assert_eq!(status, format!(" | {color}{label}{RESET}"));
    }

    assert_eq!(lines.next(), Some(divider));
    assert_eq!(lines.next(), None);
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
    let platform = if cfg!(windows) { "win64" } else { "linuxsteamrt64" };
    let output = directory.join(platform);
    std::fs::create_dir_all(&output).unwrap();
    let source = output.join(format!("{name}.cpp"));
    std::fs::write(
        &source,
        format!(
            r#"
#include "rust_abi.hpp"
#include <cstring>
static RSHostApi host;
static int value;
static bool load(const RSHostApi* api) {{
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
extern "C" EXPORT const RSExtensionApi* rs_extension_entry(uint32_t version) {{
    static const RSExtensionApi api{{{size}, EXTENSION_ABI_VERSION, load, unload, query, busy, clear}};
    return version == EXTENSION_ABI_VERSION ? &api : nullptr;
}}
"#
        ),
    )
    .unwrap();
    crate::test_library::compile(&output, name, &source, &[]);
}

#[test]
fn lazy_loading_keeps_dependencies_alive_and_rejects_bad_extensions() {
    let base = tempfile::tempdir().unwrap();
    let directory = base.path().join("addons/source2rust/extensions");
    for (name, dependencies) in [("base", vec![]), ("leaf", vec!["base"]), ("bad", vec![]), ("failed", vec![])] {
        manifest(&directory, name, &dependencies);
    }
    fixture(&directory, "base", "test.base", "", "sizeof(RSExtensionApi)", true);
    fixture(&directory, "leaf", "test.leaf", "test.base", "sizeof(RSExtensionApi)", true);
    fixture(&directory, "bad", "test.bad", "", "8", true);
    fixture(&directory, "failed", "test.failed", "", "sizeof(RSExtensionApi)", false);
    EVENTS.with_borrow_mut(Vec::clear);
    initialize(&host(), base.path());
    assert_listing(&[("bad", false), ("base", false), ("failed", false), ("leaf", false)]);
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
    assert_listing(&[("bad", false), ("base", true), ("failed", false), ("leaf", true)]);
    assert_eq!(crate::plugins::active_plugin(), 42);
    assert_eq!(find("test.leaf"), first);
    assert!(!busy());
    STATE.with_borrow_mut(|_| assert!(crate::exports::rs_extensions_busy()));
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
fn ten_plugins_share_one_binding_library_and_other_contracts_stay_separate() {
    let base = tempfile::tempdir().unwrap();
    let directory = base.path().join("addons/source2rust/plugins/_bindings");
    let id = "a".repeat(64);
    let other_id = "b".repeat(64);
    let interface = format!("RS.Bindings.cs2.{id}.Api001");
    let other = format!("RS.Bindings.cs2.{other_id}.Api001");
    initialize(&host(), base.path());
    assert_listing(&[]);
    let _owner = crate::plugins::ActivePlugin::enter(1);
    assert!(find(&interface).is_null());

    fixture(&directory, &id, &interface, "", "sizeof(RSExtensionApi)", true);
    fixture(&directory, &other_id, &other, "", "sizeof(RSExtensionApi)", true);
    EVENTS.with_borrow_mut(Vec::clear);
    let first = find(&interface);
    assert!(!first.is_null());
    let platform = if cfg!(windows) { "win64" } else { "linuxsteamrt64" };
    let installed = directory.join(platform).join(&id).with_extension(std::env::consts::DLL_EXTENSION);
    std::fs::write(&installed, std::fs::read(&installed).unwrap()).unwrap();

    for owner in 1..=10 {
        let _owner = crate::plugins::ActivePlugin::enter(owner);
        assert_eq!(find(&interface), first);
        assert!(uses_sys(owner));
    }

    clear_plugin(1);
    assert!(!uses_sys(1));
    let _next = crate::plugins::ActivePlugin::enter(2);
    assert!(uses_sys(2));
    assert_eq!(find(&interface), first);
    let second = find(&other);
    assert!(!second.is_null());
    assert_ne!(second, first);
    assert_listing(&[(&format!("bindings:{id}"), true), (&format!("bindings:{other_id}"), true)]);
    shutdown();

    let events = EVENTS.take().into_iter().map(|(name, _)| name).collect::<Vec<_>>();
    assert_eq!(
        events,
        [
            format!("load {id}"),
            format!("clear {id}"),
            format!("load {other_id}"),
            format!("unload {other_id}"),
            format!("unload {id}")
        ]
    );
    for malformed in ["RS.Bindings.cs2.../lib.Api001", &format!("RS.Bindings.cs2.{id}.Other")] {
        assert!(shared_binding_id(malformed).is_none());
    }
}

#[test]
fn only_plugins_that_obtain_a_sys_resolver_are_marked() {
    let base = tempfile::tempdir().unwrap();
    let directory = base.path().join("addons/source2rust/extensions");
    std::fs::create_dir_all(&directory).unwrap();
    for (provider, interface) in [
        ("stock", "RS.Sdk.cs2.Api001"),
        ("custom", "RS.Bindings.cs2.test.Api001"),
        ("other", "Other.Api001"),
    ] {
        std::fs::write(
            directory.join(format!("{provider}.json")),
            serde_json::json!({
                "name": provider, "interfaces": [interface, format!("RS.Bindings.cs2.{provider}.Api001")],
            })
            .to_string(),
        )
        .unwrap();
        fixture(&directory, provider, interface, "", "sizeof(RSExtensionApi)", true);
    }
    initialize(&host(), base.path());
    let _owner = crate::plugins::ActivePlugin::enter(1);
    assert!(!find("Other.Api001").is_null());
    assert!(find("RS.Bindings.cs2.stock.Api001").is_null());
    assert!(!uses_sys(1));
    assert!(!find("RS.Sdk.cs2.Api001").is_null());
    assert!(uses_sys(1));
    {
        let _core = crate::plugins::ActivePlugin::enter(0);
        assert!(!find("RS.Sdk.cs2.Api001").is_null());
        assert!(!uses_sys(0));
    }
    let _next = crate::plugins::ActivePlugin::enter(2);
    assert!(!uses_sys(2));
    assert!(!find("RS.Bindings.cs2.test.Api001").is_null());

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
