use std::cell::{Cell, RefCell};
use std::path::Path;

use source2rust_abi::S2RHostApi;

mod dependencies;
mod discovery;
mod manager;

thread_local! {
    static MANAGER: RefCell<Option<manager::PluginManager>> = const { RefCell::new(None) };
    static ACTIVE_PLUGIN: Cell<usize> = const { Cell::new(0) };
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

pub(crate) fn load(host: &S2RHostApi, base_dir: &Path) -> std::io::Result<()> {
    if MANAGER.with(|state| state.borrow().is_some()) {
        return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "plugins are already loaded"));
    }

    let directory = base_dir.join("addons/source2rust/plugins");
    let manager = manager::PluginManager::load(host, &directory)?;
    MANAGER.with(|state| *state.borrow_mut() = Some(manager));
    Ok(())
}

pub(crate) fn unload() {
    if let Some(mut manager) = MANAGER.with(|state| state.take()) {
        manager.unload();
    }
}
