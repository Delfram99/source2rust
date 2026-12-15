use super::*;
use source2rust_abi::API_VERSION;
use std::cell::RefCell;
use std::ffi::{CStr, c_char, c_void};
use unicode_width::UnicodeWidthStr;

unsafe extern "C" fn interface(_: *const c_char, _: i32) -> *const c_void {
    std::ptr::null()
}

unsafe extern "C" fn log(_: u32, _: *const c_char) {}

fn empty_manager(directory: &Path) -> PluginManager {
    let host = RSHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };

    Startup::discover(&host, directory, directory, false).unwrap().load()
}

#[test]
fn listing_discovers_files_without_opening_libraries() {
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path().canonicalize().unwrap();
    let mut manager = empty_manager(&directory);
    let subdirectory = directory.join("new");
    std::fs::create_dir(&subdirectory).unwrap();
    let path = subdirectory.join(if cfg!(windows) { "plugin.dll" } else { "plugin.so" });
    std::fs::write(&path, b"not a library").unwrap();
    let providers = directory.join("_bindings").join("platform");
    std::fs::create_dir_all(&providers).unwrap();
    std::fs::write(providers.join(path.file_name().unwrap()), b"not a gameplay plugin").unwrap();
    let output = manager.command("list", "").unwrap();
    assert!(output.contains(&path.strip_prefix(&directory).unwrap().to_string_lossy().to_string()));
    assert_eq!(manager.slots.len(), 1);
    assert_eq!(manager.slots[0].info.version, "-");
    assert!(!manager.slots[0].failed);
    assert_eq!(manager.next_owner, 1);
    assert_eq!(std::fs::read_dir(&subdirectory).unwrap().count(), 1);

    let error = manager.command("load", "#1").unwrap_err();
    #[cfg(unix)]
    assert!(error.contains("plugin.so: "), "{error}");
    #[cfg(windows)]
    assert!(error.contains("os error 193"), "{error}"); // ERROR_BAD_EXE_FORMAT
    assert!(manager.slots[0].failed);

    let next_owner = manager.next_owner;
    std::fs::remove_file(path).unwrap();
    let output = manager.list().unwrap();
    assert!(output.contains("0 known"));
    assert!(!output.contains("failed"));
    assert_eq!(manager.slots.len(), 1);
    assert_eq!(manager.select("load", "#1"), Ok(1));
    assert_eq!(manager.next_owner, next_owner);
    assert_eq!(std::fs::read_dir(&subdirectory).unwrap().count(), 0);
}

#[test]
fn moving_a_plugin_keeps_ids_stable_and_ignores_missing_unloaded_files() {
    let builds = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
    let library = crate::test_library::compile(builds.path(), "sample", &source, &[]);
    let directory = tempfile::tempdir().unwrap();
    let mut manager = empty_manager(directory.path());
    let file = format!("sample.{}", std::env::consts::DLL_EXTENSION);
    let original = manager.directory.join("sub").join(&file);
    let moved = manager.directory.join(&file);
    std::fs::create_dir(original.parent().unwrap()).unwrap();
    std::fs::copy(&library, &original).unwrap();

    assert_eq!(manager.command("load", "sample").unwrap(), "Loaded #1 Fixture (good)");
    std::fs::rename(&original, &moved).unwrap();

    // The running copy remains addressable even when its original file is gone.
    let listing = manager.list().unwrap();
    assert!(listing.contains("2 known"));
    assert!(listing.contains("Fixture"));
    assert_eq!(manager.select("unload", &file), Ok(1));
    assert_eq!(manager.command("unload", "sample").unwrap(), "Unloaded #1 Fixture");

    assert_eq!(manager.command("load", "sample").unwrap(), "Loaded #2 Fixture (good)");
    let listing = manager.list().unwrap();
    assert!(listing.contains("1 known"));
    assert_eq!(listing.matches("Fixture").count(), 1);
    assert_eq!(manager.command("reload", "Fixture").unwrap(), "Reloaded #2 Fixture (good)");

    assert_eq!(manager.command("unload", "Fixture").unwrap(), "Unloaded #2 Fixture");
    for (action, selector) in [("unload", "Fixture"), ("reload", "sample"), ("unload", "#2")] {
        assert_eq!(manager.command(action, selector).unwrap_err(), "Plugin #2 is not loaded; use load");
    }

    std::fs::rename(&moved, original).unwrap();
    assert!(manager.command("load", "#2").unwrap_err().contains("missing or is a link"));
    assert_eq!(manager.command("load", "Fixture").unwrap(), "Loaded #1 Fixture (good)");

    std::fs::copy(library, moved).unwrap();
    assert!(manager.command("load", "sample").unwrap_err().contains("Ambiguous"));
    manager.unload();
}

#[test]
fn discovered_filenames_cannot_inject_console_control_sequences() {
    let directory = Path::new("plugins");
    let slot = Slot::discovered(directory.join("plugin\x1b[31m\n.so"), directory);
    assert!(!slot.info.name.chars().any(char::is_control));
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
    let mut manager = empty_manager(directory.path());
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
        let path = manager.directory.join(format!("plugin{index}.{}", std::env::consts::DLL_EXTENSION));
        std::fs::write(&path, b"").unwrap();
        manager.slots.push(Slot {
            path,
            info: PluginInfo {
                name: (*name).into(),
                version: (*version).into(),
                author: (*name).into(),
                description: if index == 0 { "Optional description".into() } else { String::new() },
            },
            on_disk: true,
            failed: false,
            last_used_sys: false,
        });
    }
    let output = manager.list().unwrap();
    assert_eq!(check_columns(&output, &[5, 16, 31, 42]), metadata.len() + 1);
    assert!(output.contains(&format!("{}Optional description", "\u{a0}".repeat(7))));

    for (name, version) in metadata {
        assert!(output.contains(name));
        assert!(output.contains(version));
    }
    assert!(!output.contains("[Sys]"));
    manager.slots[1].last_used_sys = true;
    let output = manager.list().unwrap();
    assert_eq!(output.matches("[Sys]").count(), 1);
    assert_eq!(check_columns(&output, &[5, 22, 37, 48]), metadata.len() + 1);
    manager.slots[1].failed = true;
    assert!(!manager.list().unwrap().contains("[Sys]"));
}

#[test]
fn selectors_prefer_exact_plugin_names_over_case_insensitive_matches() {
    let directory = tempfile::tempdir().unwrap();
    let mut manager = empty_manager(directory.path());
    for (file, name) in [("first.so", "FrameCheck"), ("second.so", "framecheck")] {
        let mut slot = Slot::discovered(manager.directory.join(file), &manager.directory);
        slot.info.name = name.into();
        manager.slots.push(slot);
    }

    for action in ["load", "unload", "reload"] {
        assert_eq!(manager.select(action, "FrameCheck"), Ok(1));
        assert_eq!(manager.select(action, "framecheck"), Ok(2));
        assert!(manager.select(action, "FRAMECHECK").unwrap_err().contains("Ambiguous"));
    }
}

#[test]
fn selectors_reject_ambiguity_and_keep_unloaded_ids() {
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path().canonicalize().unwrap();
    let mut manager = empty_manager(&directory);
    for (file, name) in [("a/plugin.so", "My Plugin"), ("b/plugin.so", "1"), ("c/third.so", "Third")] {
        manager.slots.push(Slot {
            path: directory.join(file),
            info: PluginInfo {
                name: name.into(),
                version: "1".into(),
                author: "-".into(),
                description: String::new(),
            },
            on_disk: true,
            failed: false,
            last_used_sys: false,
        });
    }
    assert_eq!(manager.select("load", "#1"), Ok(1));
    assert!(manager.select("load", "1").unwrap_err().contains("Ambiguous"));
    assert_eq!(manager.select("load", "my plugin"), Ok(1));
    assert_eq!(manager.select("load", "a/plugin.so"), Ok(1));
    assert_eq!(manager.select("load", "a\\plugin.so"), Ok(1));
    assert_eq!(manager.select("load", "third"), Ok(3));
    assert!(manager.select("load", "plugin.so").unwrap_err().contains("Ambiguous"));
    assert!(manager.command("unload", "plugin.so").unwrap_err().contains("Ambiguous"));
    assert!(manager.command("unload", "unknown").unwrap_err().contains("Unknown plugin"));

    for selector in ["0", "#0", "#4", "../plugin.so", ""] {
        assert!(manager.select("load", selector).is_err());
    }
    assert!(manager.command("unload", "#1").unwrap_err().contains("not loaded"));
    assert_eq!(manager.select("load", "#3"), Ok(3));
}

fn watched_plugin(directory: &Path) -> (PluginManager, PathBuf) {
    let mut manager = empty_manager(directory);
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
    let path = crate::test_library::compile(directory, "sample", &source, &[]);
    manager.command("load", "sample").unwrap();
    (manager, path)
}

fn poll_changes(manager: &mut PluginManager, polls: usize) {
    for _ in 0..polls {
        manager.next_poll = Instant::now();
        manager.poll_changes();
    }
}

#[test]
fn optional_interface_calls_do_not_reverse_a_declared_dependency() {
    use crate::{interfaces, plugins::ActivePlugin};
    use std::ptr::{null, null_mut};

    unsafe extern "C" fn ping(_: *mut c_void, _: u32, _: *const c_void, _: *mut c_void) -> bool {
        true
    }

    unsafe extern "C" fn release(_: *mut c_void) {}

    let directory = tempfile::tempdir().unwrap();
    let (mut manager, _) = watched_plugin(directory.path());
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
    crate::test_library::compile(directory.path(), "module", &source, &["DEPENDS_ON_FIXTURE"]);
    manager.command("load", "module").unwrap();

    // Module requires Fixture, but Fixture can optionally call back into Module.
    {
        let _module = ActivePlugin::enter(manager.plugins[1].id);
        assert!(interfaces::register("ping", 1, "()", null_mut(), ping, release));
    }
    {
        let _fixture = ActivePlugin::enter(manager.plugins[0].id);
        let handle = interfaces::find("ping", 1, "()");
        assert_ne!(handle, 0);
        // SAFETY: ping has no arguments or output.
        assert!(unsafe { interfaces::invoke(handle, 0, null(), null_mut()) });
    }

    for action in ["reload", "unload"] {
        assert!(manager.command(action, "Fixture").unwrap_err().contains("required by #2 Module"));
        manager.command(action, "Module").unwrap();
    }
    manager.command("unload", "Fixture").unwrap();
}

#[cfg(windows)]
#[test]
fn hot_reload_picks_up_a_locked_dll_after_release() {
    use std::os::windows::fs::OpenOptionsExt;

    let directory = tempfile::tempdir().unwrap();
    let (mut manager, path) = watched_plugin(directory.path());
    let original = manager.plugins[0].id;

    let file = std::fs::File::options().write(true).open(&path).unwrap();
    let modified = file.metadata().unwrap().modified().unwrap();
    file.set_modified(modified + Duration::from_secs(2)).unwrap();
    drop(file);

    let lock = std::fs::File::options().read(true).share_mode(0).open(&path).unwrap();
    assert!(std::fs::symlink_metadata(&path).is_ok());
    assert!(std::fs::File::open(&path).is_err());
    poll_changes(&mut manager, 3);
    assert_eq!(manager.plugins[0].id, original);

    drop(lock);
    poll_changes(&mut manager, 5);
    assert_eq!(manager.plugins[0].id, original + 1);
    manager.unload();
}

#[test]
fn hot_reload_rejects_a_broken_library_once_and_accepts_its_replacement() {
    let directory = tempfile::tempdir().unwrap();
    let (mut manager, path) = watched_plugin(directory.path());
    let original = manager.plugins[0].id;
    let next_owner = manager.next_owner;
    let good = std::fs::read(&path).unwrap();

    std::fs::write(&path, b"not a library").unwrap();
    poll_changes(&mut manager, 5);
    assert_eq!(manager.plugins[0].id, original);
    assert_eq!(manager.next_owner, next_owner + 1);

    std::fs::write(&path, good).unwrap();
    poll_changes(&mut manager, 5);
    assert_eq!(manager.plugins[0].id, next_owner + 1);
    manager.unload();
}

#[test]
fn hot_reload_checks_the_snapshot_before_opening_a_changed_library() {
    let directory = tempfile::tempdir().unwrap();
    let (mut manager, path) = watched_plugin(directory.path());
    let next_owner = manager.next_owner;

    std::fs::write(&path, b"first change").unwrap();
    let expected = FileStamp::read(&path.metadata().unwrap()).unwrap();
    std::fs::write(&path, b"still being written").unwrap();

    let error = manager.execute("reload", 1, Some(expected)).unwrap_err();
    assert!(error.contains("changed before reload"));
    assert_eq!(manager.next_owner, next_owner);
    manager.unload();
}

#[test]
fn failed_reload_restores_the_running_binary_and_finalizes_each_owner() {
    thread_local! {
        static EVENTS: RefCell<Vec<(usize, String, String)>> = const { RefCell::new(Vec::new()) };
    }

    unsafe extern "C" fn record(_: u32, message: *const c_char) {
        // SAFETY: The fixture binaries pass static NUL-terminated event names.
        let message = unsafe { CStr::from_ptr(message) }.to_str().unwrap();
        let tag = crate::exports::rs_plugin_log_tag();
        let filename = if tag.is_null() {
            String::new()
        } else {
            // SAFETY: The active plugin owns the NUL-terminated tag throughout this callback.
            unsafe { CStr::from_ptr(tag) }.to_string_lossy().into_owned()
        };
        EVENTS.with_borrow_mut(|events| events.push((crate::plugins::active_plugin(), message.to_owned(), filename)));
    }

    let builds = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
    let good = crate::test_library::compile(builds.path(), "good", &source, &[]);
    let bad = crate::test_library::compile(builds.path(), "bad", &source, &["REJECT_LOAD"]);
    let newer = crate::test_library::compile(builds.path(), "newer", &source, &["NEWER_API"]);

    let plugins = tempfile::tempdir().unwrap();
    let relative = format!("vendor/fixture.{}", std::env::consts::DLL_EXTENSION);
    let installed = plugins.path().join(&relative);
    std::fs::create_dir(installed.parent().unwrap()).unwrap();
    std::fs::copy(&good, &installed).unwrap();

    let host = RSHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log: record,
    };

    let mut manager = Startup::discover(&host, plugins.path(), plugins.path(), false).unwrap().load();
    let initial_owner = manager.plugins[0].id;

    // Keep the finalized image mapped so reopening its path would reuse its TLS.
    #[cfg(target_os = "linux")]
    let (original, _retained) = {
        let path = manager.plugins[0].shadow.path();
        // SAFETY: This is a second handle to the fixture we just built and loaded.
        (path.to_owned(), unsafe { crate::library::open(path) }.unwrap())
    };

    // An incompatible replacement must fail before unloading the running plugin.
    std::fs::copy(newer, &installed).unwrap();
    let error = manager.command("reload", "#1").unwrap_err();
    assert!(error.contains("unsupported plugin API"), "{error}");
    assert_eq!(manager.plugins[0].id, initial_owner);

    std::fs::copy(bad, &installed).unwrap();
    let error = manager.command("reload", "#1").unwrap_err();
    assert!(error.contains("restored previous version (good)"), "{error}");
    assert_eq!(manager.plugins.len(), 1);

    let restored_owner = manager.plugins[0].id;
    assert_ne!(restored_owner, initial_owner);
    assert_eq!(manager.slots[0].info.version, "good");

    #[cfg(target_os = "linux")]
    {
        assert_ne!(manager.plugins[0].shadow.path(), original);
        assert!(!original.exists());
    }

    // The failed update is still installed. Polling must not retry it.
    poll_changes(&mut manager, 3);
    assert_eq!(manager.plugins[0].id, restored_owner);

    std::fs::copy(good, &installed).unwrap();
    assert_eq!(manager.command("reload", "#1").unwrap(), "Reloaded #1 Fixture (good)");

    let final_owner = manager.plugins[0].id;
    manager.unload();
    assert_eq!(std::fs::read_dir(installed.parent().unwrap()).unwrap().count(), 1);

    let events = EVENTS.take();
    let expected = [
        ["cold load", "hot unload", "finalize"],
        ["rejected load", "hot unload", "finalize"],
        ["hot load", "hot unload", "finalize"],
        ["hot load", "shutdown", "finalize"],
    ];

    let (cycles, remainder) = events.as_chunks::<3>();
    assert!(remainder.is_empty());
    assert_eq!(cycles.len(), expected.len());

    let mut owners = HashSet::new();
    for (cycle, expected) in cycles.iter().zip(expected) {
        let owner = cycle[0].0;
        assert!(owner != 0 && owners.insert(owner));

        for ((actual_owner, event, filename), expected_event) in cycle.iter().zip(expected) {
            assert_eq!(*actual_owner, owner);
            assert_eq!(event, expected_event);
            assert_eq!(filename, &relative);
        }

        let _active = crate::plugins::ActivePlugin::enter(owner);
        assert!(crate::exports::rs_plugin_log_tag().is_null());
    }

    assert_eq!(
        [cycles[0][0].0, cycles[2][0].0, cycles[3][0].0],
        [initial_owner, restored_owner, final_owner]
    );
}

#[test]
fn older_plugin_uses_the_original_table_prefix_on_load_and_reload() {
    use source2rust_abi::RSConsoleApi;
    use std::{cell::Cell, sync::LazyLock};

    #[repr(C)]
    struct ExtendedConsole {
        previous: RSConsoleApi,
        extra: unsafe extern "C" fn(),
    }

    thread_local! {
        static CALLS: Cell<usize> = const { Cell::new(0) };
    }

    unsafe extern "C" fn old_slot(message: *const c_char, duration: i32) {
        // SAFETY: The fixture passes a string literal to the callback.
        if duration == 17 && unsafe { CStr::from_ptr(message) } == c"old slot" {
            CALLS.set(CALLS.get() + 1);
        }
    }

    unsafe extern "C" fn extra() {}

    unsafe extern "C" fn get_interface(name: *const c_char, version: i32) -> *const c_void {
        static TABLE: LazyLock<ExtendedConsole> = LazyLock::new(|| ExtendedConsole {
            previous: RSConsoleApi {
                print_center_html_all: Some(old_slot),
                ..Default::default()
            },
            extra,
        });

        // SAFETY: The fixture provides a NUL-terminated static interface name.
        if version == API_VERSION as i32 && unsafe { CStr::from_ptr(name) } == c"RSConsoleApi" {
            std::ptr::from_ref(&*TABLE).cast()
        } else {
            std::ptr::null()
        }
    }

    let builds = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
    let fixture = crate::test_library::compile(builds.path(), "previous", &source, &["PROBE_CONSOLE_API"]);

    let directory = tempfile::tempdir().unwrap();
    std::fs::copy(&fixture, directory.path().join(fixture.file_name().unwrap())).unwrap();

    // The fixture sees the actual host revision but requests its own SDK revision.
    let newer = RSHostApi {
        version: API_VERSION as i32 + 1,
        get_interface,
        log,
    };

    let mut manager = Startup::discover(&newer, directory.path(), directory.path(), false).unwrap().load();
    assert_eq!(manager.plugins.len(), 1);
    assert!(manager.command("reload", "#1").is_ok());

    manager.unload();
    assert_eq!(CALLS.get(), 2);
}
