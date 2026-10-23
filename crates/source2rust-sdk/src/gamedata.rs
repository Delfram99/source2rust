//! Plugin gamedata in `source2rust/gamedata/`.
//!
//! # Supported files and sections
//!
//! Load a `.gamedata.jsonc` or `.gamedata.kv` file once during `on_load`.
//! `Offsets`, `Signatures` and `Keys` are supported. Platform keys are `windows`
//! and `linux`; `windows64`/`linux64` take precedence when present. KV files have
//! one named root. Both formats also accept SourceMod's `Games` wrapper with
//! `*`, `#default` and the current game's directory sections, applied in file order.
//! Put defaults first.
//! `Keys` may contain strings or platform-specific strings. Offsets are signed
//! 32-bit integers; KV also accepts hexadecimal notation. Signatures default to
//! the `server` library when `library` is omitted.
//! Names and strings exposed through the C-string ABI cannot contain NUL bytes.
//! This is not a complete SourceMod gameconfig parser: `Addresses`, custom
//! sections, engine selectors and file includes are not supported.
//!
//! # Signature lookup and cost
//!
//! Signatures accept space-separated hex bytes with `?`/`??` wildcards,
//! SourceMod-style `\xHH` patterns (`\x2A` is a wildcard), or `@exported_symbol`.
//! A successful resolution is cached for this loaded file; no module scan is
//! repeated. Load and resolve on the game thread, outside per-frame callbacks.
//! Missing metadata returns `None`; file and resolution errors include diagnostics.
//!
//! # Example
//!
//! ```no_run
//! use source2rust_sdk::gamedata::GameData;
//! let data = GameData::load("my_plugin.gamedata.jsonc");
//! let offset = data.offset("MyMethod").expect("missing MyMethod offset");
//! let address = data.resolve_signature("MyFunction");
//! // Calling a raw address requires the correct engine ABI and unsafe plugin code.
//! ```

use std::ffi::c_void;

use source2rust_host::expect_api;

/// An owned, game-thread-only gamedata file. Dropping it releases parsed data.
/// Files retained by a plugin are also released automatically on plugin unload.
pub struct GameData(source2rust_host::gamedata::GameData);

impl GameData {
    /// Loads a plugin gamedata file from the framework gamedata directory.
    ///
    /// Panics on invalid paths, unsupported formats or load errors.
    #[track_caller]
    pub fn load(file: &str) -> Self {
        crate::paths::relative(file);
        Self(source2rust_host::gamedata::GameData::load(file).unwrap_or_else(|error| panic!("GameData::load: {error}")))
    }

    /// Returns a named platform-selected offset, or `None` when absent.
    #[track_caller]
    pub fn offset(&self, name: &str) -> Option<i32> {
        expect_api(self.0.offset(name), "gamedata.offset")
    }

    /// The normalized pattern for the current platform, without resolving it.
    #[track_caller]
    pub fn signature(&self, name: &str) -> Option<String> {
        expect_api(self.0.signature(name), "gamedata.signature")
    }

    /// Copies a named platform-selected library value, or returns `None`.
    #[track_caller]
    pub fn library(&self, name: &str) -> Option<String> {
        expect_api(self.0.library(name), "gamedata.library")
    }

    /// Copies a named platform-selected custom value, or returns `None`.
    #[track_caller]
    pub fn key_value(&self, name: &str) -> Option<String> {
        expect_api(self.0.key_value(name), "gamedata.key_value")
    }

    /// Resolves a signature in an already loaded engine module. The returned
    /// address remains valid while that module is loaded, independently of this file.
    #[track_caller]
    pub fn resolve_signature(&self, name: &str) -> *mut c_void {
        self.0
            .resolve_signature(name)
            .unwrap_or_else(|error| panic!("GameData::resolve_signature: {error}"))
    }
}
