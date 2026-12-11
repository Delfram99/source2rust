use super::change_level_addon;

#[test]
fn changelevel_keeps_one_item_and_preserves_native_addon_names() {
    assert_eq!(change_level_addon(""), None);
    assert_eq!(change_level_addon("42"), Some(("42", false)));
    assert_eq!(change_level_addon("42,7"), Some(("42", true)));
    assert_eq!(change_level_addon(", official, 42"), Some(("official", true)));
}
