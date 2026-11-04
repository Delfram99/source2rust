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

use std::io::{self, Write};
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};

use serde::{Serialize, de::DeserializeOwned};

#[derive(Clone, Copy)]
enum Format {
    Json,
    KeyValues,
}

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
        let format = format(&path);
        let text = file_result(std::fs::read_to_string(&path), &path);
        let (value, root) = parse(&text, format, &path);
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
        let (text, _) = prepare(&self.value, self.format, &self.root, &self.path);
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
        let format = format(&path);
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let (value, root) = parse(&text, format, &path);
                return Self { path, format, root, value };
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => fail(&path, error),
        }
        let example = path.with_file_name(format!("{}.example", path.file_name().expect("config filename").to_string_lossy()));
        let (text, value, root) = match std::fs::read_to_string(&example) {
            Ok(text) => {
                let (value, root) = parse(&text, format, &example);
                (text, value, root)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let (text, value) = prepare(&T::default(), format, root, &path);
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

fn format(path: &Path) -> Format {
    match path.extension().and_then(|value| value.to_str()) {
        Some("jsonc" | "json") => Format::Json,
        Some("kv") => Format::KeyValues,
        _ => fail(path, "supported config extensions are .jsonc, .json and .kv"),
    }
}

fn parse<T: DeserializeOwned>(text: &str, format: Format, path: &Path) -> (T, String) {
    let text = text.trim_start_matches('\u{feff}');
    match format {
        Format::Json => {
            let options = jsonc_parser::ParseOptions {
                allow_comments: true,
                allow_trailing_commas: true,
                allow_loose_object_property_names: false,
                allow_missing_commas: false,
                allow_single_quoted_strings: false,
                allow_hexadecimal_numbers: false,
                allow_unary_plus_numbers: false,
                allow_bare_decimal_point_numbers: false,
                allow_non_finite_numbers: false,
                allow_extended_string_escapes: false,
            };
            (
                jsonc_parser::parse_to_serde_value(text, &options).unwrap_or_else(|error| fail(path, error)),
                String::new(),
            )
        }
        Format::KeyValues => {
            let document = keyvalues_serde::parser::parse(text).unwrap_or_else(|error| fail(path, error));
            if !document.bases.is_empty() {
                fail(path, "KeyValues #base directives are not supported");
            }
            let (value, root) = keyvalues_serde::from_vdf_with_key(document.into_vdf()).unwrap_or_else(|error| fail(path, error));
            (value, root.into_owned())
        }
    }
}

fn serialize<T: Serialize>(value: &T, format: Format, root: &str, path: &Path) -> String {
    match format {
        Format::Json => format!(
            "{}\n",
            serde_json::to_string_pretty(value).unwrap_or_else(|error| fail(path, error))
        ),
        Format::KeyValues => keyvalues_serde::to_string_with_key(value, root).unwrap_or_else(|error| fail(path, error)),
    }
}

fn prepare<T: Serialize + DeserializeOwned>(value: &T, format: Format, root: &str, path: &Path) -> (String, T) {
    let text = serialize(value, format, root, path);
    let (loaded, _) = parse::<T>(&text, format, path);
    let expected = serde_json::to_value(value).unwrap_or_else(|error| fail(path, error));
    let actual = serde_json::to_value(&loaded).unwrap_or_else(|error| fail(path, error));
    if expected != actual {
        let reason = match format {
            Format::Json => "values change when reloaded; check Serde defaults and serialization attributes",
            Format::KeyValues => "KV cannot preserve these values; check Serde attributes or use JSONC for empty/optional values",
        };
        fail(path, reason);
    }
    (text, loaded)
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
    #[serde(default)]
    struct Settings {
        enabled: bool,
        delay: f32,
        message: String,
        maps: Vec<String>,
    }

    #[test]
    fn formats_round_trip_and_invalid_reload_preserves_value() {
        let directory = tempfile::tempdir().unwrap();
        for extension in ["jsonc", "kv"] {
            let path = directory.path().join(format!("settings.{extension}"));
            let mut config = Config::<Settings>::read_or_create(path.clone(), "TestPlugin");
            *config = Settings {
                enabled: true,
                delay: 1.25,
                message: "Quoted \"text\"\nNext line".into(),
                maps: vec!["de_dust2".into(), "de_nuke".into()],
            };
            config.save();
            let loaded = Config::<Settings>::read(path.clone());
            assert_eq!(*config, *loaded);
            if extension == "kv" {
                assert_eq!(loaded.root, "TestPlugin");
            }
            std::fs::write(&path, "{").unwrap();
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| config.reload())).is_err());
            assert_eq!(*config, *loaded);
            assert!(std::panic::catch_unwind(|| Config::<Settings>::read_or_create(path.clone(), "TestPlugin")).is_err());
            assert_eq!(std::fs::read_to_string(path).unwrap(), "{");
        }
    }

    #[test]
    fn example_is_validated_and_only_used_for_missing_files() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.jsonc");
        let example = directory.path().join("settings.jsonc.example");
        std::fs::write(&example, "{ // comment\n\"enabled\": true, }").unwrap();
        let config = Config::<Settings>::read_or_create(path.clone(), "TestPlugin");
        assert!(config.enabled);
        std::fs::write(&example, "invalid").unwrap();
        assert!(Config::<Settings>::read_or_create(path.clone(), "TestPlugin").enabled);
        std::fs::remove_file(&path).unwrap();
        assert!(std::panic::catch_unwind(|| Config::<Settings>::read_or_create(path.clone(), "TestPlugin")).is_err());
        assert!(!path.exists());
    }

    #[test]
    fn jsonc_does_not_accept_json5_extensions() {
        let path = Path::new("settings.jsonc");
        for text in [
            r#"{"delay": .5}"#,
            r#"{"delay": 5.}"#,
            r#"{"delay": Infinity}"#,
            r#"{"delay": -Infinity}"#,
            r#"{"delay": NaN}"#,
            r#"{"message": "\x41"}"#,
            r#"{"message": "\v"}"#,
            "{\"message\": \"line\\\ncontinuation\"}",
        ] {
            assert!(
                std::panic::catch_unwind(|| parse::<Settings>(text, Format::Json, path)).is_err(),
                "{text}"
            );
        }
    }

    #[test]
    fn keyvalues_does_not_silently_ignore_inheritance() {
        let text = "#base \"defaults.kv\"\n\"Plugin\" { \"enabled\" \"1\" }";
        assert!(std::panic::catch_unwind(|| parse::<Settings>(text, Format::KeyValues, Path::new("settings.kv"))).is_err());
    }

    #[test]
    fn invalid_serialized_defaults_do_not_create_a_file() {
        #[derive(Serialize, Deserialize)]
        struct Settings {
            value: f32,
        }
        impl Default for Settings {
            fn default() -> Self {
                Self { value: f32::NAN }
            }
        }
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.jsonc");
        assert!(std::panic::catch_unwind(|| Config::<Settings>::read_or_create(path.clone(), "TestPlugin")).is_err());
        assert!(!path.exists());
    }

    #[test]
    fn saves_preserve_precision_and_reject_lossy_values() {
        #[derive(Serialize, Deserialize)]
        #[serde(default)]
        struct Settings {
            amount: f64,
            maps: Vec<String>,
        }
        impl Default for Settings {
            fn default() -> Self {
                Self {
                    amount: 1.2345678901234567,
                    maps: vec!["de_dust2".into()],
                }
            }
        }
        let directory = tempfile::tempdir().unwrap();
        for extension in ["jsonc", "kv"] {
            let path = directory.path().join(format!("settings.{extension}"));
            let mut config = Config::<Settings>::read_or_create(path.clone(), "Settings");
            assert_eq!(config.amount, Settings::default().amount);
            config.amount = 1.2345678901234567e100;
            config.save();
            config.reload();
            assert_eq!(config.amount, 1.2345678901234567e100);
            let previous = std::fs::read_to_string(&path).unwrap();
            config.amount = f64::NAN;
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| config.save())).is_err());
            assert_eq!(std::fs::read_to_string(&path).unwrap(), previous);
            config.reload();
            config.maps.clear();
            if extension == "kv" {
                assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| config.save())).is_err());
                assert_eq!(std::fs::read_to_string(&path).unwrap(), previous);
            } else {
                config.save();
                config.reload();
                assert!(config.maps.is_empty());
            }
        }
    }
}
