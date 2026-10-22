use source2rust_sdk::prelude::*;
use std::collections::BTreeMap;

#[plugin_config("test")]
#[derive(Debug, PartialEq)]
struct NestedSettings {
    #[config(default = true)]
    enabled: bool,
    #[config(default = 64)]
    limit: u32,
}

#[plugin_config("test", "settings.kv")]
#[derive(Debug, PartialEq)]
struct Settings {
    #[config(default = true)]
    enabled: bool,
    #[config(default = "Default message")]
    #[serde(rename = "Message")]
    message: String,
    #[config(default = 2.5)]
    #[cfg_attr(all(), serde(rename = "Delay"))]
    delay: f32,
    #[config(default = vec!["de_dust2".to_owned()])]
    maps: Vec<String>,
    limits: BTreeMap<String, i32>,
    nested: NestedSettings,
    #[cfg(any())]
    unused: TypeThatDoesNotExist,
    #[cfg_attr(all(), cfg(any()))]
    conditional: TypeThatDoesNotExist,
}

#[test]
fn config_defaults_and_partial_files_work_in_both_formats() {
    // The plugin only imports the SDK; Serde derives resolve through its re-export.
    let _load: fn() -> Config<Settings> = Settings::load;
    let _load_nested: fn() -> Config<NestedSettings> = NestedSettings::load;
    let defaults = Settings::default();
    assert!(defaults.enabled);
    assert_eq!(defaults.message, "Default message");
    assert_eq!(defaults.delay, 2.5);
    assert_eq!(defaults.maps, ["de_dust2"]);
    assert!(defaults.limits.is_empty());

    let json: Settings = serde_json::from_str(r#"{"enabled": false, "limits": {"max": 32}, "nested": {"limit": 16}}"#).unwrap();
    let kv: Settings =
        keyvalues_serde::from_str(r#""Settings" { "enabled" "0" "limits" { "max" "32" } "nested" { "limit" "16" } }"#).unwrap();
    assert_eq!(json, kv);
    assert!(!json.enabled);
    assert_eq!(json.message, defaults.message);
    assert_eq!(json.delay, defaults.delay);
    assert_eq!(json.maps, defaults.maps);
    assert_eq!(json.limits["max"], 32);
    assert!(json.nested.enabled);
    assert_eq!(json.nested.limit, 16);

    let json_text = serde_json::to_string(&json).unwrap();
    let kv_text = keyvalues_serde::to_string_with_key(&kv, "Settings").unwrap();
    assert_eq!(serde_json::from_str::<Settings>(&json_text).unwrap(), json);
    assert_eq!(keyvalues_serde::from_str::<Settings>(&kv_text).unwrap(), kv);
    assert!(json_text.contains("\"Message\""));
    assert!(serde_json::from_str::<Settings>(r#"{"enabled":"invalid"}"#).is_err());
    assert!(keyvalues_serde::from_str::<Settings>(r#""Settings" { "Delay" "invalid" }"#).is_err());
}
