#![cfg(all(target_os = "linux", target_env = "gnu"))]

use source2rust_abi::*;
use std::ffi::{CStr, c_char, c_void};
use std::path::PathBuf;
use std::process::Command;
use std::sync::LazyLock;

unsafe extern "C" fn register(_: i32, _: *const c_void, _: i32) -> bool {
    true
}

unsafe extern "C" fn log(_: u32, _: *const c_char) {}

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    // SAFETY: The SDK requests static NUL-terminated interface names.
    let name = unsafe { CStr::from_ptr(name) }.to_bytes();
    if name == b"RSListenerApi" {
        static LISTENERS: RSListenerApi = RSListenerApi {
            register_listener_with_priority: Some(register),
            unregister_listener: None,
        };
        return std::ptr::from_ref(&LISTENERS).cast();
    }

    macro_rules! tables {
        ($($api:ident),*) => { $(if name == stringify!($api).as_bytes() {
            static API: LazyLock<$api> = LazyLock::new($api::default);
            return std::ptr::from_ref(&*API).cast();
        })* };
    }
    tables!(
        RSPlayerApi,
        RSSchemaApi,
        RSEventApi,
        RSCommandApi,
        RSConsoleApi,
        RSLogApi,
        RSAdminApi,
        RSGameDataApi,
        RSInterfaceApi,
        RSNativeFunctionApi,
        RSTypedHookApi,
        RSTimerApi,
        RSConVarApi,
        RSEntityApi,
        RSTransmitApi,
        RSUserMessageApi,
        RSEngineApi,
        RSKeyValuesApi,
        RSTranslationApi
    );
    std::ptr::null()
}

fn build_fixture() -> PathBuf {
    let output = Command::new(env!("CARGO"))
        .args([
            "build",
            "--locked",
            "--offline",
            "--example",
            "plugin_tls_fixture",
            "--message-format=json-render-diagnostics",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|message| message["reason"] == "compiler-artifact" && message["target"]["name"] == "plugin_tls_fixture")
        .map(|message| PathBuf::from(message["filenames"][0].as_str().unwrap()))
        .expect("missing plugin fixture")
}

#[test]
#[ignore = "builds a plugin cdylib and checks the Linux loader"]
fn unload_releases_the_library_before_the_game_thread_exits() {
    let path = build_fixture().canonicalize().unwrap();
    let host = RSHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };

    let dir = tempfile::tempdir_in(path.parent().unwrap()).unwrap();
    let other = dir.path().join("other.so");
    std::fs::copy(&path, &other).unwrap();

    // SAFETY: Both libraries are copies of this fixture. The static tables
    // outlive every callback and no code pointer is used after close.
    unsafe {
        let resident = libloading::Library::new(&other).unwrap();
        let entry = resident.get::<RSPluginEntry>(b"rs_plugin_entry\0").unwrap();
        let tls_alive = resident.get::<extern "C" fn() -> bool>(b"fixture_tls_alive\0").unwrap();
        let active = &*entry();
        assert!(active.on_load.unwrap()(&host, true));
        assert!(tls_alive());

        for hot_reload in [false, true, true] {
            let library = libloading::Library::new(&path).unwrap();
            let entry = library.get::<RSPluginEntry>(b"rs_plugin_entry\0").unwrap();
            let api = &*entry();
            assert!(api.on_load.unwrap()(&host, hot_reload));
            api.on_unload.unwrap()(hot_reload);
            api.on_finalize.unwrap()();
            library.close().unwrap();

            let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
            assert!(!maps.contains(path.to_str().unwrap()), "plugin still mapped after dlclose");
            assert!(maps.contains(other.to_str().unwrap()), "unloaded the wrong plugin");
        }

        // The second plugin must still be able to shut down its own Tokio runtime.
        active.on_unload.unwrap()(true);
        assert!(tls_alive());
        active.on_finalize.unwrap()();
        assert!(!tls_alive(), "TLS destructors must run before dlclose takes the loader lock");
        resident.close().unwrap();
    }
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
    assert!(!maps.contains(other.to_str().unwrap()), "second plugin still mapped");
    // The test thread exits here. A stale pthread destructor would crash the runner.
}
