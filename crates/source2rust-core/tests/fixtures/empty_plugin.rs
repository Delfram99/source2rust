#![deny(unsafe_code)]

use source2rust_sdk::prelude::*;

plugin! {
    name: "empty",
    version: "1.0.0",
    author: "tests",
    description: "No lifecycle functions",
}

#[listener(OnServerStartup)]
fn startup(map_name: &str) {
    assert_eq!(map_name, "de_dust2");
    info!("empty:startup");
}
