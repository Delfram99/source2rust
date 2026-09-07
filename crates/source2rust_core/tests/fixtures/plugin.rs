#![deny(unsafe_code)]

use source2rust_sdk::prelude::*;
use std::cell::Cell;

const NAME: &str = env!("S2R_TEST_NAME");
const KIND: &str = env!("S2R_TEST_KIND");

thread_local! {
    static ADDED: Cell<bool> = const { Cell::new(false) };
    static CREATED: Cell<Option<source2rust_sdk::listeners::ListenerHandle>> = const { Cell::new(None) };
    static PLAYER: Cell<Option<CCSPlayerController>> = const { Cell::new(None) };
}

plugin! {
    name: env!("S2R_TEST_NAME"),
    version: "1.0.0",
    author: "tests",
    description: "Plugin loader integration fixture",

    fn on_load() -> bool {
        match load() {
            Ok(()) => true,
            Err(error) => {
                error!("{error}");
                false
            }
        }
    }

    fn on_unload() {
        unload();
    }

    fn on_map_start(map_name: &str) {
        info!("{NAME}:startup:{map_name}");
    }

    fn on_tick() {
        info!("{NAME}:tick");
    }
}

fn load() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    register_listener!(OnGameFrame, frame, 10)?;
    register_listener!(OnClientConnected, connected)?;
    CREATED.set(Some(register_listener!(OnEntityCreated, created)?));

    info!("{NAME}:load");

    match KIND {
        "fail" => Err("expected load failure".into()),
        "panic" => panic!("expected load panic"),
        _ => Ok(()),
    }
}

fn unload() {
    info!("{NAME}:unload");
    if KIND == "unload_panic" || KIND == "panic" {
        panic!("expected unload panic");
    }
}

fn frame(simulating: bool, first: bool, last: bool) {
    assert!(!first && last);
    if !simulating {
        return;
    }
    if !ADDED.replace(true) {
        register_listener!(OnGameFrame, extra_frame, -10).unwrap();
    }
    info!("{NAME}:frame");
}

fn extra_frame(simulating: bool, _: bool, _: bool) {
    if !simulating {
        return;
    }
    info!("{NAME}:extra_frame");
    if KIND == "good" {
        panic!("expected listener panic");
    }
}

fn connected(player: Option<CCSPlayerController>) {
    let Some(player) = player else {
        if let Some(previous) = PLAYER.get() {
            assert!(!previous.is_valid());
        }
        info!("{NAME}:connected:none");
        return;
    };
    assert_eq!(player.slot(), 3);
    assert!(player.is_valid());
    if let Some(previous) = PLAYER.get() {
        assert!(!previous.is_valid());
        assert_ne!(previous, player);
        assert_ne!(previous.handle(), player.handle());
        info!("{NAME}:connected:replacement");
        return;
    }
    assert_eq!(player.handle(), i32::MIN + 4);
    assert!(CCSPlayerController::from_slot(-1).is_none());
    assert!(CCSPlayerController::from_slot(i32::MAX).is_none());
    PLAYER.set(Some(player));
    info!("{NAME}:connected");
}

#[listener(OnClientPutInServer)]
fn put_in_server(player: Option<CCSPlayerController>) {
    if let Some(player) = player {
        assert_eq!(player.slot(), 3);
        info!("{NAME}:put_in_server");
    } else {
        info!("{NAME}:put_in_server:none");
    }
}

#[listener(OnClientDisconnect)]
fn disconnect(player: Option<CCSPlayerController>, reason: i32) {
    assert_eq!(reason, 7);
    if let Some(player) = player {
        assert_eq!(player.slot(), 3);
        info!("{NAME}:disconnect");
    } else {
        info!("{NAME}:disconnect:none");
    }
}

fn created(handle: i32, class: &str) {
    assert_eq!((handle, class), (-42, "class"));
    if KIND == "good" {
        assert!(CREATED.take().unwrap().unregister().unwrap());
    }
    info!("{NAME}:created");
}
