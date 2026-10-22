//! Engine listeners registered with `#[listener(...)]` or `register_listener!`.
//!
//! `OnMapStart` runs after server startup; `OnMapEnd` runs once when the map ends.
//! `OnAllPluginsLoaded` runs from Metamod's `AllPluginsLoaded` callback.
//! Rust plugins have already loaded by then.
//! `OnClientConnect` can reject a connection by returning `false`. Its slot is
//! available before a controller exists; `OnClientConnectPost` also reports acceptance.
//! `OnClientDisconnectPost` receives the slot after the engine removes the client.
//!
//! Damage pre handlers receive mutable data and return `Action`. `Handled` blocks
//! damage; `Stop` also stops the remaining pre handlers. Post data is read-only.
//! `OnCanAcquire` runs after the engine check. Change its result and return `Changed`
//! to override it. Entity output pre handlers can block the output with `Handled`.
//!
//! `OnEntityStartTouch` and `OnEntityEndTouch` run before entity touch processing.
//! `OnPostThink` observes player pawn thinking. `OnProcessUsercmds` runs once per
//! command before processing and writes edited base input fields back to the engine.
//! It does not serialize or copy the command's subtick and input-history protobufs.
//!
//! `TransmitInfo` and `ResourceManifest` are borrowed for the callback. Transmit
//! operations take full entity handles. Each operation edits only its named set.
//! Missing sets (including HLTV on ordinary clients) return false or ignore writes.
//! Transmit edits apply to this update only. Resource paths are added immediately.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnBuildGameSessionManifest)]
//! fn precache(manifest: listeners::ResourceManifest<'_>) {
//!     manifest.add_resource("agents/models/ctm_sas/ctm_sas.vmdl");
//! }
//!
//! #[listener(OnPlayerTakeDamagePre)]
//! fn on_damage(_pawn: Option<wrappers::CCSPlayerPawn>, info: &mut listeners::DamageInfo) -> Action {
//!     info.damage *= 0.5;
//!     Action::Changed
//! }
//!
//! ```

pub use source2rust_abi::{S2RDamageInfo as DamageInfo, S2RDamageResult as DamageResult, S2RUserCmd as UserCmd};
pub use source2rust_host::events::listeners::{ListenerHandle, ResourceManifest};
pub use source2rust_host::transmit::TransmitInfo;

#[doc(hidden)]
pub type Player = crate::CCSPlayerController;
#[doc(hidden)]
pub use crate::schema::wrappers::{
    CBaseEntity as Entity, CBasePlayerWeapon as Weapon, CCSCustomHudLayout as CustomHudLayout, CCSPlayerPawn as Pawn,
    CEntityInstance as EntityInstance,
};
