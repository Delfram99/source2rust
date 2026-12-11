use super::*;

#[test]
fn invalid_timeouts_use_the_setting_default_and_zero_still_disables_the_timeout() {
    for (value, expected) in [(-1.0, 30.0), (f32::MAX, 30.0), (0.0, 0.0), (1.5, 1.5)] {
        assert_eq!(timeout_seconds("test", value, 30.0), expected);
    }
}

#[test]
fn shipped_jsonc_matches_sdk_defaults() {
    let example = include_str!("../../configs/multiaddonmanager/config.jsonc.example");
    let shipped: serde_json::Value = jsonc_parser::parse_to_serde_value(example, &Default::default()).unwrap();
    assert_eq!(shipped, serde_json::to_value(PluginConfig::default()).unwrap());
}

#[test]
fn partial_config_applies_overrides_and_rejects_unknown_keys() {
    let config: PluginConfig =
        serde_json::from_str(r#"{"extra_addons":[42,1],"addon_connection_timeout":7,"cache_clients_with_addons":true}"#).unwrap();
    assert_eq!(format_ids(&config.extra_addons), "42,1");
    assert_eq!(config.addon_connection_timeout, 7.0);
    assert!(config.cache_clients_with_addons);
    assert_eq!(config.extra_addons_timeout, 10.0);
    assert!(serde_json::from_str::<PluginConfig>(r#"{"addon_connection_timout":7}"#).is_err());
    assert!(serde_json::from_str::<PluginConfig>(r#"{"extra_addons":[0]}"#).is_err());
}

#[test]
fn list_preserves_order_and_rejects_invalid_edits_as_a_whole() {
    assert_eq!(ids("42, 1,,42").unwrap(), [42, 1].map(|n| NonZeroU64::new(n).unwrap()));
    assert!(ids("42,typo").is_err());
    assert!(ids("0").is_err());
    assert!(ids("").unwrap().is_empty());
}
