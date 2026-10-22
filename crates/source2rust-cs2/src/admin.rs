//! Shared admin cache and checks specialized for CS2 controllers.
use crate::CCSPlayerController;
pub use source2rust_sdk::admin::*;
#[track_caller]
pub fn check_access(player: Option<&CCSPlayerController>, command: &str, flags: AdminFlags) -> bool {
    source2rust_sdk::admin::check_access_for(player, command, flags)
}
#[track_caller]
pub fn check_override(player: Option<&CCSPlayerController>, name: &str, flags: AdminFlags) -> bool {
    source2rust_sdk::admin::check_override_for(player, name, flags)
}
#[track_caller]
pub fn can_target(source: Option<&CCSPlayerController>, target: &CCSPlayerController) -> bool {
    source2rust_sdk::admin::can_target(source, target)
}
