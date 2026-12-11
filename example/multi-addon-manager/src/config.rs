use crate::server_addons;
use source2rust_cs2::prelude::*;
use std::cell::{Cell, OnceCell, RefCell};
use std::num::NonZeroU64;
use std::thread::LocalKey;

#[plugin_config("multiaddonmanager")]
#[serde(deny_unknown_fields)]
struct PluginConfig {
    extra_addons: Vec<NonZeroU64>,
    client_extra_addons: Vec<NonZeroU64>,
    addon_mount_download: bool,
    #[config(default = 10.0)]
    extra_addons_timeout: f32,
    #[config(default = 30.0)]
    addon_connection_timeout: f32,
    cache_clients_with_addons: bool,
    cache_clients_duration: f32,
    block_disconnect_messages: bool,
    addon_debug: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct ConVars {
    pub server: AddonList,
    pub client: AddonList,
    pub force_download: ConVar,
    pub reconnect_timeout: ConVar,
    pub connection_timeout: ConVar,
    pub cache_clients: ConVar,
    pub cache_duration: ConVar,
    pub block_disconnect: ConVar,
    pub debug: ConVar,
}

thread_local! {
    static CONVARS: OnceCell<ConVars> = const { OnceCell::new() };
    static SERVER_IDS: RefCell<Vec<NonZeroU64>> = const { RefCell::new(Vec::new()) };
    static CLIENT_IDS: RefCell<Vec<NonZeroU64>> = const { RefCell::new(Vec::new()) };
    static COMMAND_EDIT: Cell<bool> = const { Cell::new(false) };
}

#[derive(Clone, Copy)]
pub(crate) struct AddonList {
    var: ConVar,
    items: &'static LocalKey<RefCell<Vec<NonZeroU64>>>,
}

impl AddonList {
    pub(crate) fn ids(self) -> Vec<NonZeroU64> {
        self.items.with_borrow(Clone::clone)
    }

    fn watch(self) {
        self.items
            .replace(ids(&self.var.get_string()).expect("numeric Workshop IDs from config"));
        self.var.on_change(move |var, _, new| match ids(new) {
            Ok(items) => {
                self.items.replace(items);
                if var == get().server.var && !COMMAND_EDIT.get() {
                    server_addons::refresh();
                }
            }
            Err(error) => {
                warn!("Ignoring {}: {error}", var.name());

                source2rust_cs2::engine::next_world_update(move || {
                    if ids(&var.get_string()).is_err() {
                        self.set_ids(&self.ids());
                    }
                });
            }
        });
    }

    pub(super) fn set_ids(self, ids: &[NonZeroU64]) -> String {
        let value = format_ids(ids);
        let previous = COMMAND_EDIT.replace(true);
        self.var.set_string(&value);
        COMMAND_EDIT.set(previous);
        value
    }
}

pub(crate) fn get() -> ConVars {
    CONVARS.with(|vars| *vars.get().expect("plugin ConVars registered"))
}

pub(crate) fn register() {
    let config = PluginConfig::load();
    let flags = ConVarFlags::empty();
    let list = |name, ids: &[NonZeroU64], help, items| {
        let value = format_ids(ids);
        let convar = ConVar::create_string(name, &value, help, flags);
        convar.set_string(&value);
        AddonList { var: convar, items }
    };
    let toggle = |name, value, help| {
        let convar = ConVar::create_bool(name, value, help, flags);
        convar.set_bool(value);
        convar
    };
    let defaults = PluginConfig::default();
    let seconds = |name, value: f32, default: f32, help| {
        let value = timeout_seconds(name, value, default);
        let convar = ConVar::create_f32(name, value, help, flags, Some(0.0), None);
        convar.set_f32(value);
        convar
    };

    let vars = ConVars {
        server: list(
            "rs_extra_addons",
            &config.extra_addons,
            "Ordered Workshop IDs to mount on the server and offer to players",
            &SERVER_IDS,
        ),
        client: list(
            "rs_client_extra_addons",
            &config.client_extra_addons,
            "Additional Workshop IDs offered only to players",
            &CLIENT_IDS,
        ),
        force_download: toggle(
            "rs_addon_mount_download",
            config.addon_mount_download,
            "Check Steam for updates each time configured addons are mounted",
        ),
        reconnect_timeout: seconds(
            "rs_extra_addons_timeout",
            config.extra_addons_timeout,
            defaults.extra_addons_timeout,
            "Maximum interval between addon reconnects",
        ),
        connection_timeout: seconds(
            "rs_addon_connection_timeout",
            config.addon_connection_timeout,
            defaults.addon_connection_timeout,
            "Time to accept the first required addon (0 disables)",
        ),
        cache_clients: toggle(
            "rs_cache_clients_with_addons",
            config.cache_clients_with_addons,
            "Remember completed addon reconnects by Steam ID",
        ),
        cache_duration: seconds(
            "rs_cache_clients_duration",
            config.cache_clients_duration,
            defaults.cache_clients_duration,
            "Seconds to retain a disconnected player's addon cache (0 keeps it indefinitely)",
        ),
        block_disconnect: toggle(
            "rs_block_disconnect_messages",
            config.block_disconnect_messages,
            "Suppress loop shutdown disconnect broadcasts",
        ),
        debug: toggle("rs_addon_debug", config.addon_debug, "Log individual client Workshop offers"),
    };

    CONVARS.with(|cell| {
        let _ = cell.set(vars);
    });

    vars.client.watch();
    vars.server.watch();

    for setting in [
        vars.connection_timeout,
        vars.reconnect_timeout,
        vars.cache_clients,
        vars.cache_duration,
    ] {
        setting.on_change(|_, _, _| crate::clients::schedule_deadline());
    }
}

fn timeout_seconds(name: &str, value: f32, default: f32) -> f32 {
    if std::time::Duration::try_from_secs_f32(value).is_ok() {
        return value;
    }
    warn!("Invalid duration for {name}: {value}. Using {default} seconds.");
    default
}

fn ids(value: &str) -> Result<Vec<NonZeroU64>, String> {
    let mut ids = Vec::new();

    for field in value.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let id = field.parse().map_err(|_| format!("Invalid Workshop ID '{field}'"))?;

        if !ids.contains(&id) {
            ids.push(id);
        }
    }

    Ok(ids)
}

fn format_ids(ids: &[NonZeroU64]) -> String {
    ids.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")
}

#[cfg(test)]
#[path = "../tests/unit/config.rs"]
mod tests;
