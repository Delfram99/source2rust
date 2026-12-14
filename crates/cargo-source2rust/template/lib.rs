use source2rust_cs2::prelude::*;

plugin! {
    name: env!("CARGO_PKG_NAME"),
    version: env!("CARGO_PKG_VERSION"),
    author: env!("CARGO_PKG_AUTHORS"),
    description: env!("CARGO_PKG_DESCRIPTION"),

    fn on_load(hot_reload: bool) -> bool {
        info!("Plugin loaded (hot_reload={hot_reload})");
        true
    }

    fn on_unload(hot_reload: bool) {
        info!("Plugin unloaded (hot_reload={hot_reload})");
    }
}
