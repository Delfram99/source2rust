#![deny(unsafe_code)]
#![doc = include_str!("../README.md")]

mod error;
#[allow(unsafe_code)]
mod host;

#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[doc(hidden)]
#[allow(unsafe_code)]
pub mod plugin_tls;

#[allow(unsafe_code)]
pub mod admin;

#[allow(unsafe_code)]
pub mod console;

#[allow(unsafe_code)]
pub mod convars;

#[allow(unsafe_code)]
pub mod custom_hud;

#[allow(unsafe_code)]
pub mod engine;

#[allow(unsafe_code)]
pub mod entities;

#[allow(unsafe_code)]
pub mod entity_keyvalues;

pub mod events;

#[allow(unsafe_code)]
pub mod gamedata;

#[allow(unsafe_code)]
pub mod interfaces;

#[allow(unsafe_code)]
pub mod keyvalues;

#[allow(unsafe_code)]
pub mod menus;

#[allow(unsafe_code)]
pub mod native_functions;

#[allow(unsafe_code)]
pub mod nav_mesh;

pub mod panic_guard;

#[allow(unsafe_code)]
pub mod players;

#[allow(unsafe_code)]
pub mod schema;

#[allow(unsafe_code)]
pub mod timers;

#[allow(unsafe_code)]
pub mod trace;

#[allow(unsafe_code)]
pub mod translations;

#[allow(unsafe_code)]
pub mod transmit;

#[allow(unsafe_code)]
pub mod typed_hooks;

#[allow(unsafe_code)]
pub mod user_messages;

pub use error::ApiError;
#[doc(hidden)]
pub use error::{expect_api, panic_message};
pub use host::{
    clear_host, host_epoch, init_host, is_initialized, log, log_action, query_host_interface, string_from_c_ptr, with_c_str, write_log_file,
};

#[doc(hidden)]
pub use inventory as __inventory;
