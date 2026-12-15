use std::cell::{Cell, RefCell};
use std::path::Path;

use source2rust_abi::RSHostApi;

use crate::console::reply;

mod dependencies;
mod discovery;
mod manager;

pub(crate) use manager::shadow::{ShadowLibrary, copy_library};

pub(crate) const BINDINGS_DIRECTORY: &str = "_bindings";
const PLUGIN_ENTRY: &std::ffi::CStr = c"rs_plugin_entry";

#[derive(Default)]
enum State {
    #[default]
    Stopped,
    Pending(manager::Startup),
    Running(manager::PluginManager),
}

thread_local! {
    // Keep the exclusive borrow across plugin callbacks. Nested management requests
    // must fail or wait for the next update, including while loading and unloading.
    static MANAGER: RefCell<State> = const { RefCell::new(State::Stopped) };
    static ACTIVE_PLUGIN: Cell<usize> = const { Cell::new(0) };
    static COMMANDS: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn can_register(owner: usize) -> bool {
    owner != 0 && !crate::interfaces::is_unloading(owner)
}

pub(crate) fn command(action: &str, selector: &str, native_idle: bool) {
    let result = MANAGER.with(|state| {
        if !matches!(action, "list" | "load" | "unload" | "reload") || ((action == "list") != selector.is_empty()) {
            return Err("Usage: rs plugins list | load/unload/reload <ID|name|file>".into());
        }

        let mut state = state.try_borrow_mut().map_err(|_| "Plugin management is already in progress")?;
        let State::Running(manager) = &mut *state else {
            return Err("Plugin manager is not running".into());
        };

        // Never unload code on the call stack or overtake an earlier deferred command.
        if action == "list" || (native_idle && active_plugin() == 0 && COMMANDS.with_borrow(Vec::is_empty)) {
            return manager.command(action, selector);
        }

        COMMANDS.with_borrow_mut(|queue| {
            if queue.len() >= 64 {
                return Err("Plugin command queue is full. Retry after the next update.".into());
            }

            queue.push((action.to_owned(), selector.to_owned()));
            Ok(format!("Queued {action} '{selector}'; result follows in the server console"))
        })
    });

    reply(result);
}

pub(crate) fn process_commands(safe: bool, hot_reload: bool) {
    if active_plugin() != 0 || (!hot_reload && COMMANDS.with_borrow(Vec::is_empty)) {
        return;
    }

    MANAGER.with(|state| {
        let Ok(mut state) = state.try_borrow_mut() else { return };
        let commands = COMMANDS.take();

        if !safe {
            for (action, selector) in commands {
                reply(Err(format!("Cannot {action} '{selector}' during a hook or extension call")));
            }

            return;
        }

        let State::Running(manager) = &mut *state else { return };

        for (action, selector) in commands {
            reply(manager.command(&action, &selector));
        }

        if hot_reload {
            manager.poll_changes();
        }
    });
}

pub(crate) fn active_plugin() -> usize {
    ACTIVE_PLUGIN.get()
}

pub(crate) fn set_active(plugin_id: usize) -> usize {
    ACTIVE_PLUGIN.replace(plugin_id)
}

pub(crate) struct ActivePlugin(usize);

impl ActivePlugin {
    pub(crate) fn enter(plugin_id: usize) -> Self {
        Self(set_active(plugin_id))
    }
}

impl Drop for ActivePlugin {
    fn drop(&mut self) {
        set_active(self.0);
    }
}

pub(crate) fn prepare(host: &RSHostApi, base_dir: &Path, late: bool) -> std::io::Result<()> {
    MANAGER.with(|state| {
        let mut state = state.try_borrow_mut().map_err(std::io::Error::other)?;
        if !matches!(*state, State::Stopped) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "plugin manager already initialized",
            ));
        }

        let directory = base_dir.join("addons/source2rust/plugins");
        *state = State::Pending(manager::Startup::discover(host, &directory, base_dir, late)?);

        Ok(())
    })
}

pub(crate) fn activate() -> bool {
    MANAGER.with(|state| {
        let Ok(mut state) = state.try_borrow_mut() else { return false };

        let current = std::mem::take(&mut *state);
        let State::Pending(startup) = current else {
            *state = current;
            return false;
        };

        *state = State::Running(startup.load());
        true
    })
}

pub(crate) fn try_unload() -> bool {
    MANAGER.with(|state| {
        let Ok(mut state) = state.try_borrow_mut() else { return false };

        COMMANDS.with_borrow_mut(Vec::clear);

        if let State::Running(mut manager) = std::mem::take(&mut *state) {
            manager.unload();
        }

        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{CStr, c_char, c_void};

    thread_local! {
        static EVENTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn plugin_fixture() -> (tempfile::TempDir, RSHostApi) {
        unsafe extern "C" fn interface(_: *const c_char, _: i32) -> *const c_void {
            std::ptr::null()
        }

        unsafe extern "C" fn log(_: u32, message: *const c_char) {
            // SAFETY: The fixture passes static NUL-terminated event names.
            let message = unsafe { CStr::from_ptr(message) };
            EVENTS.with_borrow_mut(|events| events.push(message.to_string_lossy().into_owned()));
        }

        let host = RSHostApi {
            version: source2rust_abi::API_VERSION as i32,
            get_interface: interface,
            log,
        };

        let directory = tempfile::tempdir().unwrap();
        let plugins = directory.path().join("addons/source2rust/plugins");
        std::fs::create_dir_all(&plugins).unwrap();

        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reload.cpp");
        crate::test_library::compile(&plugins, "fixture", &source, &[]);
        (directory, host)
    }

    #[test]
    fn startup_can_be_cancelled_and_passes_the_load_mode_exactly_once() {
        let (directory, host) = plugin_fixture();
        assert!(!activate());

        prepare(&host, directory.path(), false).unwrap();
        assert!(try_unload());
        assert!(!activate());
        assert!(EVENTS.with_borrow(Vec::is_empty));

        for (late, expected) in [(false, "cold load"), (true, "hot load")] {
            prepare(&host, directory.path(), late).unwrap();
            assert!(EVENTS.with_borrow(Vec::is_empty));

            assert!(activate());
            assert!(!activate());
            assert_eq!(EVENTS.take(), [expected]);

            assert!(try_unload());
            assert_eq!(EVENTS.take(), ["shutdown", "finalize"]);
        }
    }

    #[test]
    fn console_commands_run_immediately_unless_busy_or_queued() {
        let (directory, host) = plugin_fixture();
        prepare(&host, directory.path(), false).unwrap();
        assert!(activate());
        assert_eq!(EVENTS.take(), ["cold load"]);

        command("unload", "1", true);
        assert_eq!(EVENTS.take(), ["hot unload", "finalize"]);
        command("load", "1", true);
        assert_eq!(EVENTS.take(), ["hot load"]);
        command("reload", "1", true);
        assert_eq!(EVENTS.take(), ["hot unload", "finalize", "hot load"]);

        {
            let _active = ActivePlugin::enter(999);
            command("unload", "1", true);
        }
        command("load", "1", true);
        assert!(EVENTS.with_borrow(Vec::is_empty));
        process_commands(true, false);
        assert_eq!(EVENTS.take(), ["hot unload", "finalize", "hot load"]);

        command("unload", "1", false);
        assert!(EVENTS.with_borrow(Vec::is_empty));
        process_commands(true, false);
        assert_eq!(EVENTS.take(), ["hot unload", "finalize"]);
        assert!(try_unload());
    }

    #[test]
    fn reentrant_shutdown_and_frames_leave_pending_commands_intact() {
        COMMANDS.with_borrow_mut(|queue| queue.push(("reload".into(), "1".into())));

        MANAGER.with_borrow_mut(|_| {
            assert!(!crate::stop());
            assert!(!activate());
            process_commands(true, false);
        });

        assert_eq!(COMMANDS.with_borrow(Vec::len), 1);

        assert!(try_unload());
        assert!(COMMANDS.with_borrow(Vec::is_empty));
    }

    unsafe extern "C" fn callback(_: *mut c_void) {}

    unsafe extern "C" fn timer(_: usize, _: *mut c_void) -> bool {
        false
    }

    unsafe extern "C" fn menu(_: i32, _: i32) {}

    #[test]
    fn unloading_blocks_new_registrations_across_subsystems() {
        let _active = ActivePlugin::enter(999);
        crate::interfaces::begin_unload(999);

        assert!(!can_register(999));
        assert!(!crate::tasks::add(false, callback, std::ptr::null_mut(), callback));
        assert!(!crate::tasks::add_on_tick(10, callback, std::ptr::null_mut(), callback));
        assert_eq!(crate::timers::create(1.0, timer, std::ptr::null_mut(), 0, callback), 0);
        assert!(!crate::menus::acquire(0, 1, menu));
        assert!(!crate::exports::listeners::rs_listener_register_with_priority(
            0,
            callback as *const c_void,
            0
        ));

        crate::interfaces::finish_unload(999);
        assert!(can_register(999));
    }

    #[test]
    fn enclosing_hooks_reject_requests_without_changing_plugins() {
        COMMANDS.with_borrow_mut(|queue| queue.push(("unload".into(), "1".into())));
        process_commands(false, true);
        assert!(COMMANDS.with_borrow(Vec::is_empty));
    }

    #[test]
    fn reentrant_frame_keeps_requests_until_callback_returns() {
        COMMANDS.with_borrow_mut(|queue| queue.push(("reload".into(), "1".into())));

        {
            let _active = ActivePlugin::enter(999);
            process_commands(false, true);
            assert_eq!(COMMANDS.with_borrow(Vec::len), 1);
        }

        process_commands(true, false);
        assert!(COMMANDS.with_borrow(Vec::is_empty));
    }
}
