//! Typed plugin configuration in `source2rust/configs/<plugin>/`.
//!
//! # Define and load a config
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[plugin_config("my_plugin", "settings.jsonc")]
//! struct Settings {
//!     #[config(default = true)]
//!     enabled: bool,
//!     #[config(default = "Plugin configuration loaded")]
//!     message: String,
//!     #[config(default = 2.5)]
//!     delay: f32,
//! }
//!
//! let mut config = Settings::load();
//! config.enabled = false;
//! config.save();
//! config.reload();
//! ```
//!
//! Load during `on_load`, then read ordinary Rust fields without I/O or ABI calls.
//! The macro generates Serde implementations, `Default` and `Settings::load()`.
//! String-literal defaults convert into the field type; other defaults are Rust
//! expressions. Unannotated fields use their type's `Default`. Serde attributes
//! such as `#[serde(rename = "Enabled")]` remain available.
//!
//! # File formats
//!
//! The extension chooses the format; the default filename is `config.jsonc`.
//!
//! | Extension | Format | Notes |
//! | --- | --- | --- |
//! | `.jsonc`, `.json` | JSON with comments | Suitable for explicit empty lists and null values |
//! | `.kv` | KeyValues 1 | One named root; booleans are `"1"`/`"0"`; repeated keys represent sequences |
//!
//! KV files are data files. Engine `#include`, `#base` and conditionals are not
//! supported. This file parser is separate from native [`crate::keyvalues`] trees
//! and KV3-backed [`crate::entity_keyvalues`] spawn parameters.
//!
//! ```no_run
//! # use source2rust_sdk::prelude::*;
//! # #[plugin_config("my_plugin")]
//! # struct Settings { enabled: bool }
//! // The same type can be stored in a different supported format.
//! let config = Config::<Settings>::load_or_create("my_plugin", "settings.kv");
//! ```
//!
//! # Creation, reload and save
//!
//! | Operation | Behavior |
//! | --- | --- |
//! | [`Config::load`] | Read an existing file; absence is an error |
//! | [`Config::load_or_create`] | If missing, use a neighboring `.example` file, otherwise `Default` |
//! | [`Config::reload`] | Replace in-memory values only after successful parsing |
//! | [`Config::save`] | Serialize and atomically replace the file; comments/formatting are regenerated |
//!
//! Invalid existing files are never silently replaced with defaults. SDK methods
//! panic with file diagnostics on failure; callback boundaries catch those panics.
//! Use normal relative plugin/file names, without escaping the configured directory.
//!
//! # KeyValues round-trip limits
//!
//! Before saving, serialized data must survive a typed round trip unchanged.
//! KV omits empty sequences and `None`. If a declared default would restore a
//! different value, saving fails without replacing the file. Use JSONC when explicit
//! empty lists or nulls must override non-empty defaults.

mod format;
#[cfg(test)]
mod tests;

use std::io::{self, Write};
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};

use serde::{Serialize, de::DeserializeOwned};

use format::Format;

/// An owned deserialized configuration plus its resolved file path.
///
/// Mutating values in memory does not write the file; call `save` explicitly.
pub struct Config<T> {
    path: PathBuf,
    format: Format,
    root: String,
    value: T,
}

impl<T> Config<T> {
    /// Returns the resolved configuration path used by load, reload and save.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl<T: DeserializeOwned> Config<T> {
    /// Loads an existing plugin config. Panics on path, I/O or deserialization errors.
    #[track_caller]
    pub fn load(plugin: &str, file: &str) -> Self {
        Self::read(config_path(plugin, file))
    }

    fn read(path: PathBuf) -> Self {
        let format = Format::from_path(&path);
        let text = file_result(std::fs::read_to_string(&path), &path);
        let (value, root) = format.parse(&text, &path);

        Self { path, format, root, value }
    }

    /// Replaces in-memory values with the file contents after a successful read and parse.
    #[track_caller]
    pub fn reload(&mut self) {
        let loaded = Self::read(self.path.clone());
        *self = loaded;
    }
}

impl<T: Serialize + DeserializeOwned> Config<T> {
    /// Serializes current values to this config's file; see module docs for format preservation limits.
    #[track_caller]
    pub fn save(&self) {
        let (text, _) = self.format.prepare(&self.value, &self.root, &self.path);
        file_result(write_file(&self.path, &text, false), &self.path);
    }
}

impl<T: DeserializeOwned + Serialize + Default> Config<T> {
    /// Loads an existing config or creates it from a neighboring `.example` file, then `T::default()`.
    ///
    /// An invalid existing file is an error; it is not replaced with defaults.
    #[track_caller]
    pub fn load_or_create(plugin: &str, file: &str) -> Self {
        Self::read_or_create(config_path(plugin, file), plugin)
    }

    fn read_or_create(path: PathBuf, root: &str) -> Self {
        let format = Format::from_path(&path);

        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let (value, root) = format.parse(&text, &path);
                return Self { path, format, root, value };
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => fail(&path, error),
        }

        let filename = path.file_name().expect("config filename").to_string_lossy();
        let example = path.with_file_name(format!("{filename}.example"));
        let (text, value, root) = match std::fs::read_to_string(&example) {
            Ok(text) => {
                let (value, root) = format.parse(&text, &example);
                (text, value, root)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let (text, value) = format.prepare(&T::default(), root, &path);
                (text, value, root.to_owned())
            }
            Err(error) => fail(&example, error),
        };

        // Another process may have created the configuration in the meantime.
        match write_file(&path, &text, true) {
            Ok(()) => Self { path, format, root, value },
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Self::read(path),
            Err(error) => fail(&path, error),
        }
    }
}

impl<T> Deref for Config<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for Config<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

fn config_path(plugin: &str, file: &str) -> PathBuf {
    let folder = crate::paths::relative(plugin);
    assert_eq!(folder.components().count(), 1, "plugin config folder must be a single name");
    crate::paths::directory("configs").join(folder).join(crate::paths::relative(file))
}

fn write_file(path: &Path, text: &str, create: bool) -> io::Result<()> {
    let parent = path.parent().expect("config directory");
    std::fs::create_dir_all(parent)?;

    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(text.as_bytes())?;
    temporary.as_file().sync_all()?;

    if create {
        temporary.persist_noclobber(path)
    } else {
        temporary.persist(path)
    }
    .map_err(|error| error.error)?;

    Ok(())
}

fn file_result<T>(result: io::Result<T>, path: &Path) -> T {
    result.unwrap_or_else(|error| fail(path, error))
}

#[track_caller]
fn fail(path: &Path, error: impl std::fmt::Display) -> ! {
    panic!("Config '{}': {error}", path.display())
}
