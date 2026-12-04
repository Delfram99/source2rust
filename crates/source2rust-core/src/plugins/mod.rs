use std::cell::{Cell, RefCell};
use std::path::Path;

use source2rust_abi::RSHostApi;

mod dependencies;
mod discovery;
mod manager;

pub(crate) use manager::shadow::{ShadowLibrary, copy_library};

pub(crate) const BINDINGS_DIRECTORY: &str = "_bindings";

thread_local! {
    static MANAGER: RefCell<Option<manager::PluginManager>> = const { RefCell::new(None) };
    static ACTIVE_PLUGIN: Cell<usize> = const { Cell::new(0) };
    static COMMANDS: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    static MANAGING: Cell<bool> = const { Cell::new(false) };
}

struct Managing;

impl Drop for Managing {
    fn drop(&mut self) {
        MANAGING.set(false);
    }
}

pub(crate) fn can_register(owner: usize) -> bool {
    owner != 0 && !crate::interfaces::is_unloading(owner)
}

pub(crate) fn command(action: &str, selector: &str) {
    let error = if !matches!(action, "list" | "load" | "unload" | "reload") || ((action == "list") != selector.is_empty()) {
        Some("Usage: rs plugins list | load/unload/reload <ID|name|file>")
    } else if MANAGING.get() {
        Some("Plugin management is already in progress")
    } else if !MANAGER.with_borrow(|manager| manager.is_some()) {
        Some("Plugin manager is not running")
    } else if action != "list" && COMMANDS.with_borrow(|queue| queue.len() >= 64) {
        Some("Plugin command queue is full; retry after the next frame")
    } else {
        None
    };

    if let Some(error) = error {
        reply(Err(error.into()));
    } else if action == "list" {
        MANAGING.set(true);
        let _managing = Managing;
        let result = MANAGER.with_borrow_mut(|manager| manager.as_mut().unwrap().command(action, selector));
        reply(result);
    } else {
        COMMANDS.with_borrow_mut(|queue| queue.push((action.to_owned(), selector.to_owned())));
        reply(Ok(format!("Queued {action} '{selector}'; result follows in the server console")));
    }
}

fn reply(result: Result<String, String>) {
    let (level, message) = match result {
        Ok(message) => ("INFO", message),
        Err(message) => ("ERROR", message),
    };
    let _ = source2rust_host::console::print_to_server(&format!("[Source2Rust][{level}] {}\n", message.trim_matches('\n')));
}

pub(crate) fn process_commands(safe: bool, hot_reload: bool) {
    if active_plugin() != 0 || MANAGING.get() || (!hot_reload && COMMANDS.with_borrow(Vec::is_empty)) {
        return;
    }

    MANAGING.set(true);
    let _managing = Managing;
    let commands = COMMANDS.take();

    if !safe {
        for (action, selector) in commands {
            reply(Err(format!(
                "Cannot {action} '{selector}' while a native hook encloses GameFrame; remove that hook and retry"
            )));
        }
        return;
    }

    MANAGER.with_borrow_mut(|manager| {
        let Some(manager) = manager else { return };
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

pub(crate) fn load(host: &RSHostApi, base_dir: &Path, late: bool) -> std::io::Result<()> {
    if MANAGER.with(|state| state.borrow().is_some()) {
        return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "plugins are already loaded"));
    }

    MANAGING.set(true);
    let _managing = Managing;

    let directory = base_dir.join("addons/source2rust/plugins");
    let manager = manager::PluginManager::load(host, &directory, base_dir, late)?;
    MANAGER.with(|state| *state.borrow_mut() = Some(manager));
    Ok(())
}

pub(crate) fn unload() {
    MANAGING.set(true);
    let _managing = Managing;
    COMMANDS.with_borrow_mut(Vec::clear);
    if let Some(mut manager) = MANAGER.with(|state| state.take()) {
        manager.unload();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::c_void;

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
        assert!(!MANAGING.get());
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
        assert!(!MANAGING.get());
    }
}
