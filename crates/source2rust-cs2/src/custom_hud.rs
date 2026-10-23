//! Custom Panorama layouts backed by `custom_hud_layout` entities.
//! The compiled layout and its assets must exist on clients: in a mounted map/addon,
//! or as local Panorama files while testing. The API does not send layout files.
//!
//! # Example
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! let hud = custom_hud::create("my_hud", Some("example_hud")).expect("custom HUD");
//! hud.set_has_class("Root", "visible", true);
//! hud.set_dialog_variable_string("Root", "title", "Welcome");
//! for player in players::iter() {
//!     hud.set_dialog_variable_string_for_player(&player, "Root", "name", &player.player_name());
//!     hud.set_input_capture_enabled_for_player(&player, true);
//! }
//!
//! #[listener(OnCustomHudClicked)]
//! fn clicked(player: Option<CCSPlayerController>, hud: Option<CCSCustomHudLayout>, button_id: &str) {
//!     if let (Some(player), Some(hud)) = (player, hud) {
//!         if button_id == "Close" {
//!             hud.set_input_capture_enabled_for_player(&player, false);
//!             hud.set_has_class_for_player(&player, "Root", "visible", false);
//!         }
//!     }
//! }
//! ```

use crate::{CCSPlayerController, expect_api, schema::SchemaObject};
use source2rust_host::custom_hud as host;

pub use crate::schema::wrappers::CCSCustomHudLayout;

/// Creates and spawns `panorama/layout/custom_game/{layout}.vxml_c`.
/// The entity belongs to the map; remove it with `hud.remove()` when no longer needed.
#[track_caller]
pub fn create(layout: &str, target_name: Option<&str>) -> Option<CCSCustomHudLayout> {
    expect_api(host::create(layout, target_name), "custom_hud::create")
        .map(|handle| CCSCustomHudLayout::new(SchemaObject::from_entity(handle)))
}

impl CCSCustomHudLayout {
    /// Toggles a CSS class on the named panel for the layout's recipients.
    #[track_caller]
    pub fn set_has_class(&self, panel: &str, class: &str, enabled: bool) {
        expect_api(
            host::set_has_class(self.schema(), None, panel, class, enabled),
            "custom_hud::set_has_class",
        );
    }

    /// Toggles a panel CSS class only for the selected player.
    #[track_caller]
    pub fn set_has_class_for_player(&self, player: &CCSPlayerController, panel: &str, class: &str, enabled: bool) {
        expect_api(
            host::set_has_class(self.schema(), Some(player.schema()), panel, class, enabled),
            "custom_hud::set_has_class_for_player",
        );
    }

    /// Sets a Panorama dialog variable for the layout's recipients.
    #[track_caller]
    pub fn set_dialog_variable_string(&self, panel: &str, variable: &str, value: &str) {
        expect_api(
            host::set_dialog_variable_string(self.schema(), None, panel, variable, value),
            "custom_hud::set_dialog_variable_string",
        );
    }

    /// Sets a Panorama dialog variable only for the selected player.
    #[track_caller]
    pub fn set_dialog_variable_string_for_player(&self, player: &CCSPlayerController, panel: &str, variable: &str, value: &str) {
        expect_api(
            host::set_dialog_variable_string(self.schema(), Some(player.schema()), panel, variable, value),
            "custom_hud::set_dialog_variable_string_for_player",
        );
    }

    /// Enables or releases input capture for the layout's recipients. Release it when hiding the UI.
    #[track_caller]
    pub fn set_input_capture_enabled(&self, enabled: bool) {
        expect_api(
            host::set_input_capture_enabled(self.schema(), None, enabled),
            "custom_hud::set_input_capture_enabled",
        );
    }

    /// Enables or releases this layout's input capture for one player.
    #[track_caller]
    pub fn set_input_capture_enabled_for_player(&self, player: &CCSPlayerController, enabled: bool) {
        expect_api(
            host::set_input_capture_enabled(self.schema(), Some(player.schema()), enabled),
            "custom_hud::set_input_capture_enabled_for_player",
        );
    }

    /// Reads the layout's shared input-capture state.
    #[track_caller]
    pub fn is_input_capture_enabled(&self) -> bool {
        expect_api(
            host::is_input_capture_enabled(self.schema(), None),
            "custom_hud::is_input_capture_enabled",
        )
    }

    /// Reads the layout's input-capture state for one player.
    #[track_caller]
    pub fn is_input_capture_enabled_for_player(&self, player: &CCSPlayerController) -> bool {
        expect_api(
            host::is_input_capture_enabled(self.schema(), Some(player.schema())),
            "custom_hud::is_input_capture_enabled_for_player",
        )
    }
}
