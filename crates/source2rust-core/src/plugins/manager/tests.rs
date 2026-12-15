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
            stamp: FileStamp::for_file(&path),
            previous_name: None,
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
            stamp: None,
            previous_name: None,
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

fn assert_no_recopies(manager: &mut PluginManager) {
    let before = shadow::FILE_COPIES.get();
    poll_changes(manager, 10);
    assert_eq!(shadow::FILE_COPIES.get(), before);
}

fn touch_library(path: &Path) {
    let file = std::fs::File::options().write(true).open(path).unwrap();
    let modified = file.metadata().unwrap().modified().unwrap();
    file.set_modified(modified + Duration::from_secs(2)).unwrap();
}

#[test]
fn replaced_plugin_forgets_the_unloaded_name_but_keeps_its_slot() {
    let directory = tempfile::tempdir().unwrap();
    let (mut manager, path) = watched_plugin(directory.path());
    manager.command("unload", "Fixture").unwrap();

    let builds = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
    let replacement = crate::test_library::compile(builds.path(), "other", &source, &["SECOND_FIXTURE"]);
    std::fs::copy(replacement, &path).unwrap();
    touch_library(&path);

    let next_owner = manager.next_owner;
    let listing = manager.list().unwrap();
    assert!(!listing.contains("Fixture"));
    assert!(listing.contains(path.file_name().unwrap().to_str().unwrap()));
    assert!(manager.command("load", "Fixture").is_err());
    assert_eq!(manager.next_owner, next_owner);
    assert_eq!(manager.command("load", "#1").unwrap(), "Loaded #1 Another (good)");

    touch_library(&path);
    assert!(manager.list().unwrap().contains("Another"));
    manager.command("unload", "Another").unwrap();
    assert!(!manager.list().unwrap().contains("Another"));
    assert_eq!(manager.command("load", "sample").unwrap(), "Loaded #1 Another (good)");
    manager.unload();
}

#[test]
fn modified_plugin_still_loads_by_its_matching_file_stem() {
    let directory = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
    let path = crate::test_library::compile(directory.path(), "Fixture", &source, &[]);
    let mut manager = empty_manager(directory.path());
    manager.command("unload", "Fixture").unwrap();

    touch_library(&path);
    assert_eq!(manager.command("load", "Fixture").unwrap(), "Loaded #1 Fixture (good)");
    manager.unload();
}

#[test]
fn replaced_plugin_cannot_use_its_old_name_as_a_file_stem() {
    let builds = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
    let replacement = crate::test_library::compile(builds.path(), "other", &source, &["SECOND_FIXTURE"]);

    for stem in ["fixture", "Fixture"] {
        let directory = tempfile::tempdir().unwrap();
        let path = crate::test_library::compile(directory.path(), stem, &source, &[]);
        let mut manager = empty_manager(directory.path());
        manager.command("unload", stem).unwrap();

        std::fs::copy(&replacement, &path).unwrap();
        touch_library(&path);
        manager.list().unwrap();

        // A second change must not replace the original name with the display path.
        touch_library(&path);
        let error = manager.command("load", stem).unwrap_err();
        assert!(error.contains("to 'Another'"), "{error}");
        assert!(manager.plugins.is_empty());

        let file = path.file_name().unwrap().to_str().unwrap();
        assert_eq!(manager.command("load", file).unwrap(), "Loaded #1 Another (good)");
        manager.unload();
    }
}

#[test]
fn replaced_plugin_checks_the_actual_name_before_activation() {
    let directory = tempfile::tempdir().unwrap();
    let (mut manager, _) = watched_plugin(directory.path());
    manager.command("unload", "Fixture").unwrap();

    // Simulate a replacement that preserved the file stamp.
    manager.slots[0].info.name = "Previous".into();
    assert!(manager.command("load", "Previous").is_err());
    assert!(manager.plugins.is_empty());
    assert!(!manager.list().unwrap().contains("Previous"));
    assert_eq!(manager.command("load", "sample").unwrap(), "Loaded #1 Fixture (good)");
    manager.command("unload", "#1").unwrap();
    assert_eq!(manager.command("load", "fixture").unwrap(), "Loaded #1 Fixture (good)");
    manager.unload();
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

fn build_dependency(dir: &Path, library: &str, function: &str, version: &str) -> PathBuf {
    let export = if cfg!(windows) { "__declspec(dllexport)" } else { "" };
    let source = dir.join("version.cpp");
    let code = format!(r#"extern "C" {export} const char* {function}() {{ return "{version}"; }}"#);
    std::fs::write(&source, code).unwrap();
    crate::test_library::compile(dir, library, &source, &[])
}

#[test]
fn shared_dependency_updates_wait_for_the_last_consumer() {
    use crate::test_library::compile_linked;
    use std::fs;

    let builds = tempfile::tempdir().unwrap();
    let package = tempfile::tempdir().unwrap();
    let dir = package.path();
    let build = |version| build_dependency(builds.path(), "rs_shared", "helper", version);
    let initial = build("one");
    let library = dir.join(initial.file_name().unwrap());
    fs::copy(&initial, &library).unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
    let args: &[&str] = if cfg!(windows) {
        &["rs_shared.lib"]
    } else {
        &["-L.", "-l:rs_shared.so", "-Wl,-rpath,$ORIGIN"]
    };
    for (name, flags) in [
        ("a", &["PROBE_LOCAL_DEPENDENCY"][..]),
        ("b", &["PROBE_LOCAL_DEPENDENCY", "SECOND_FIXTURE"][..]),
    ] {
        let plugin = compile_linked(builds.path(), name, &fixture, flags, args);
        fs::copy(&plugin, dir.join(plugin.file_name().unwrap())).unwrap();
    }

    let mut manager = empty_manager(dir);
    assert_eq!(manager.plugins.len(), 2);
    assert_eq!(manager.slots.len(), 2);
    let listing = manager.list().unwrap();
    assert!(listing.contains("2 known"));
    assert!(!listing.contains("rs_shared"));
    assert!(manager.command("load", "rs_shared").unwrap_err().contains("Unknown plugin"));

    let original = manager.plugins[0].shadow.path().parent().unwrap().to_owned();
    manager.command("reload", "Another").unwrap();
    let owner = manager.plugins[0].id;

    // The loaded copy must not mask a missing file on disk.
    fs::remove_file(&library).unwrap();
    assert!(manager.command("reload", "Fixture").unwrap_err().contains("rs_shared"));

    // A deployment may replace the plugin before restoring the same dependency.
    let previous = manager.plugins[1].id;
    touch_library(&manager.plugins[1].path);
    poll_changes(&mut manager, 2);
    assert_eq!(manager.plugins[1].id, previous);
    assert_no_recopies(&mut manager);
    fs::copy(&initial, &library).unwrap();
    poll_changes(&mut manager, 1);
    assert_ne!(manager.plugins[1].id, previous);
    assert_eq!(manager.plugins[0].id, owner);

    let compatible = fs::read(&initial).unwrap();
    let replacement = build("two");
    fs::copy(&replacement, &library).unwrap();
    let error = manager.command("reload", "Fixture").unwrap_err();
    assert!(error.contains("rs_shared") && error.contains("Another"), "{error}");
    assert_eq!(manager.plugins[0].id, owner);
    assert_eq!(manager.plugins[0].info.version, "one");

    // Replacing the conflicting file can unblock the reload without unloading its owner.
    let waiting = manager.plugins[1].id;
    touch_library(&manager.plugins[1].path);
    poll_changes(&mut manager, 2);
    assert_no_recopies(&mut manager);
    assert_eq!(manager.plugins[1].id, waiting);
    assert_eq!(manager.plugins[1].info.version, "one");
    fs::write(&library, compatible).unwrap();
    touch_library(&library);
    poll_changes(&mut manager, 1);
    assert_ne!(manager.plugins[1].id, waiting);
    assert_eq!(manager.plugins[0].id, owner);

    // The first user may unload while the other one still uses its library.
    fs::copy(&replacement, &library).unwrap();
    touch_library(&manager.plugins[1].path);
    poll_changes(&mut manager, 2);
    assert_no_recopies(&mut manager);
    manager.command("unload", "Fixture").unwrap();
    assert!(manager.command("load", "Fixture").unwrap_err().contains("rs_shared"));
    poll_changes(&mut manager, 1);
    assert_eq!(manager.plugins[0].info.version, "two");
    assert!(!original.exists());
    manager.command("load", "Fixture").unwrap();
    assert_eq!(manager.plugins[1].info.version, "two");
    let current = manager.plugins[0].shadow.path().parent().unwrap().to_owned();
    manager.unload();
    assert!(!current.exists());
}

#[test]
fn reload_updates_local_dependencies_and_releases_the_old_snapshot() {
    use crate::test_library::compile_linked;
    use std::env::consts::DLL_EXTENSION;
    use std::fs;
    #[cfg(windows)]
    use std::os::windows::fs::OpenOptionsExt;

    let package = tempfile::tempdir().unwrap();
    let dir = &package.path().join("plugins");
    fs::create_dir(dir).unwrap();
    let mut manager = empty_manager(package.path());
    let builds = tempfile::tempdir().unwrap();
    let source = builds.path().join("fixture.cpp");
    let export = if cfg!(windows) { "__declspec(dllexport)" } else { "" };
    let build_leaf = |version| build_dependency(builds.path(), "rs_leaf", "leaf", version);

    // The plugin reports the version returned by a transitive dependency.
    let initial = build_leaf("one");
    fs::write(
        &source,
        format!(
            r#"extern "C" const char* leaf();
extern "C" {export} const char* helper() {{ return leaf(); }}"#
        ),
    )
    .unwrap();

    // Only the plugin declares a search path. The helper relies on inherited RPATH.
    let leaf_args: &[&str] = if cfg!(windows) {
        &["rs_leaf.lib"]
    } else {
        &["-L.", "-l:rs_leaf.so"]
    };
    let helper = compile_linked(builds.path(), "rs_helper", &source, &[], leaf_args);
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
    let args: &[&str] = if cfg!(windows) {
        &["rs_helper.lib"]
    } else {
        &["-L.", "-l:rs_helper.so", "-Wl,--disable-new-dtags,-rpath,$ORIGIN:$ORIGIN/../lib"]
    };
    let sample = compile_linked(builds.path(), "sample", &fixture, &["PROBE_LOCAL_DEPENDENCY"], args);

    // Exercise both $ORIGIN and $ORIGIN/../lib on Linux.
    let leaf_path = if cfg!(windows) { "rs_leaf.dll" } else { "../lib/rs_leaf.so" };
    let leaf = dir.join(leaf_path);
    #[cfg(target_os = "linux")]
    {
        fs::create_dir(package.path().join("lib-v1")).unwrap();
        std::os::unix::fs::symlink("lib-v1", package.path().join("lib")).unwrap();
    }
    fs::copy(initial, &leaf).unwrap();
    fs::copy(&helper, dir.join(helper.file_name().unwrap())).unwrap();
    let installed = dir.join(sample.file_name().unwrap());
    fs::copy(&sample, &installed).unwrap();

    #[cfg(target_os = "linux")]
    {
        // The same layout with RUNPATH must only copy the direct import.
        let args = ["-L.", "-l:rs_helper.so", "-Wl,--enable-new-dtags,-rpath,$ORIGIN:$ORIGIN/../lib"];
        let direct = compile_linked(builds.path(), "direct", &fixture, &["PROBE_LOCAL_DEPENDENCY"], &args);
        let path = dir.join("direct.so");
        fs::copy(direct, &path).unwrap();
        let (snapshot, _) = copy_library(&path, package.path()).unwrap();
        let parent = snapshot.path().parent().unwrap();
        assert!(parent.join("rs_helper.so").is_file() && !parent.join("rs_helper.so").is_symlink());
        assert_eq!(parent.join(leaf_path).canonicalize().unwrap(), leaf.canonicalize().unwrap());
        fs::remove_file(path).unwrap();
    }

    let other = dir.join("unrelated").with_extension(DLL_EXTENSION);
    fs::write(&other, b"busy").unwrap();
    #[cfg(windows)]
    let _lock = fs::File::options().read(true).share_mode(0).open(&other).unwrap();
    manager.command("load", "sample").unwrap();
    assert_eq!(manager.plugins[0].info.version, "one");
    let first = manager.plugins[0].shadow.path().parent().unwrap().to_owned();
    let unrelated = first.join(other.file_name().unwrap());
    assert!(!unrelated.exists() || unrelated.is_symlink());
    for copy in [first.join(helper.file_name().unwrap()), first.join(leaf_path)] {
        assert!(copy.is_file() && !copy.is_symlink(), "{}", copy.display());
    }
    assert_ne!(first.join(leaf_path).canonicalize().unwrap(), leaf.canonicalize().unwrap());

    fs::copy(build_leaf("two"), &leaf).unwrap();
    manager.command("reload", "sample").unwrap();
    assert_eq!(manager.plugins[0].info.version, "two");
    assert!(!first.exists());

    // Failure before on_load must restore the whole previous snapshot.
    let second = manager.plugins[0].shadow.path().parent().unwrap().to_owned();
    fs::remove_file(&leaf).unwrap();
    assert!(second.join(leaf_path).is_file());
    let error = manager.command("reload", "sample").unwrap_err();
    assert!(error.contains("restored previous version (two)"), "{error}");
    assert_eq!(manager.plugins[0].info.version, "two");

    // A later hot reload must pick up the replacement after rollback.
    fs::rename(build_leaf("three"), &leaf).unwrap();
    touch_library(&installed);
    poll_changes(&mut manager, 3);
    assert_eq!(manager.plugins[0].info.version, "three");
    assert!(!second.exists());
    // Even a single consumer must stay loaded during a partial deployment.
    let running = manager.plugins[0].id;
    fs::remove_file(&leaf).unwrap();
    touch_library(&installed);
    poll_changes(&mut manager, 2);
    assert_eq!(manager.plugins[0].id, running);
    assert_no_recopies(&mut manager);
    fs::rename(build_leaf("four"), &leaf).unwrap();
    poll_changes(&mut manager, 1);
    assert_eq!(manager.plugins[0].info.version, "four");

    let last = manager.plugins[0].shadow.path().parent().unwrap().to_owned();
    manager.unload();
    assert!(!last.exists());
}

#[cfg(target_os = "linux")]
#[test]
fn rpath_parent_of_a_symlink_uses_the_link_target_in_the_snapshot() {
    use crate::test_library::compile_linked;
    use std::fs;

    let package = tempfile::tempdir().unwrap();
    let root = package.path();
    let mut manager = empty_manager(root);
    let builds = tempfile::tempdir().unwrap();
    let build = builds.path();
    fs::create_dir_all(root.join("v1/helpers")).unwrap();
    fs::create_dir(root.join("v1/lib")).unwrap();
    std::os::unix::fs::symlink("v1/helpers", root.join("current")).unwrap();

    let leaf = build_dependency(build, "rs_nested", "leaf", "one");
    let installed = root.join("v1/lib/rs_nested.so");
    fs::copy(leaf, &installed).unwrap();
    let source = build.join("helper.cpp");
    fs::write(
        &source,
        r#"extern "C" const char* leaf(); extern "C" const char* helper() { return leaf(); }"#,
    )
    .unwrap();
    let helper = compile_linked(
        build,
        "rs_parent",
        &source,
        &[],
        &["-L.", "-l:rs_nested.so", "-Wl,--disable-new-dtags,-rpath,$ORIGIN/../lib"],
    );
    fs::copy(helper, root.join("current/rs_parent.so")).unwrap();

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
    let args = ["-L.", "-l:rs_parent.so", "-Wl,--disable-new-dtags,-rpath,$ORIGIN/current"];
    let sample = compile_linked(build, "sample", &fixture, &["PROBE_LOCAL_DEPENDENCY"], &args);
    fs::copy(sample, root.join("sample.so")).unwrap();
    manager.command("load", "sample").unwrap();
    assert_eq!(manager.plugins[0].info.version, "one");

    // The dependency must remain usable without the installed link or its target.
    fs::remove_file(root.join("current")).unwrap();
    fs::remove_file(installed).unwrap();
    let error = manager.command("reload", "sample").unwrap_err();
    assert!(error.contains("restored previous version (one)"), "{error}");
    manager.unload();
}

#[cfg(windows)]
#[test]
fn hot_reload_picks_up_a_locked_dll_after_release() {
    use std::os::windows::fs::OpenOptionsExt;

    let directory = tempfile::tempdir().unwrap();
    let (mut manager, path) = watched_plugin(directory.path());
    let original = manager.plugins[0].id;

    touch_library(&path);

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
fn hot_reload_ignores_a_non_plugin_until_the_file_changes() {
    let directory = tempfile::tempdir().unwrap();
    let builds = tempfile::tempdir().unwrap();
    let (mut manager, path) = watched_plugin(directory.path());
    let original = manager.plugins[0].id;
    let good = std::fs::read(&path).unwrap();
    let helper = build_dependency(builds.path(), "other", "helper", "one");

    std::fs::copy(helper, &path).unwrap();
    let copies = shadow::FILE_COPIES.get();
    poll_changes(&mut manager, 2);
    assert_eq!(manager.plugins[0].id, original);
    assert!(manager.plugins[0].watch.current == FileStamp::for_file(&path).unwrap());

    // A rescan would discover the other file even without a list or load command.
    let other = path.with_file_name(format!("new.{}", std::env::consts::DLL_EXTENSION));
    std::fs::write(other, &good).unwrap();
    poll_changes(&mut manager, 10);
    assert_eq!(manager.slots.len(), 1);
    assert!(manager.command("reload", "Fixture").unwrap_err().contains("rs_plugin_entry"));
    assert_eq!(shadow::FILE_COPIES.get(), copies);
    assert!(manager.list().unwrap().contains("Fixture"));

    std::fs::write(&path, good).unwrap();
    touch_library(&path);
    poll_changes(&mut manager, 2);
    assert_eq!(manager.plugins[0].id, original + 1);
    manager.unload();
}

#[cfg(unix)]
#[test]
fn reload_rejects_a_replaced_parent_directory_link() {
    let directory = tempfile::tempdir().unwrap();
    let nested = directory.path().join("nested");
    let moved = directory.path().join("moved");
    std::fs::create_dir(&nested).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
    let path = crate::test_library::compile(&nested, "sample", &source, &[]);
    let mut manager = empty_manager(directory.path());
    let original = manager.plugins[0].id;

    std::fs::rename(&nested, &moved).unwrap();
    std::os::unix::fs::symlink(&moved, &nested).unwrap();
    touch_library(&path);
    poll_changes(&mut manager, 2);
    assert!(manager.command("reload", "Fixture").unwrap_err().contains("is a link"));
    assert_eq!(manager.plugins[0].id, original);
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

    let error = manager.execute(1, Action::Reload(Some(expected))).unwrap_err();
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
    touch_library(&installed);
    let error = manager.command("reload", "#1").unwrap_err();
    assert!(error.contains("restored previous version (good)"), "{error}");
    assert_eq!(manager.plugins.len(), 1);

    let restored_owner = manager.plugins[0].id;
    assert_ne!(restored_owner, initial_owner);
    assert!(manager.list().unwrap().contains("good"));
    assert!(manager.slots[0].stamp != Some(manager.plugins[0].watch.current));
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
