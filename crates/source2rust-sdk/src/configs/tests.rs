use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{Config, Format};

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
            std::panic::catch_unwind(|| Format::Json.parse::<Settings>(text, path)).is_err(),
            "{text}"
        );
    }
}

#[test]
fn keyvalues_does_not_silently_ignore_inheritance() {
    let text = "#base \"defaults.kv\"\n\"Plugin\" { \"enabled\" \"1\" }";
    assert!(std::panic::catch_unwind(|| Format::KeyValues.parse::<Settings>(text, Path::new("settings.kv"))).is_err());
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
