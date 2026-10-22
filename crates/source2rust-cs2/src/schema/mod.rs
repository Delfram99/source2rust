//! Generated fields and typed object access.
//!
//! Getters return values and setters notify the game for networked fields.
//! On failure they panic; plugin callbacks catch and log the panic, ending that callback.
//! Earlier writes are not rolled back. Use `try_*` methods to handle errors yourself.
//! Object paths resolve from the entity handle on each access; navigation remains lazy.
//!
//! ```no_run
//! use source2rust_cs2::CCSPlayerController;
//!
//! fn update_player(player: &CCSPlayerController) {
//!     player.pawn().set_health(10);
//!     player.pawn().c_body_component().scene_node().set_scale(0.1);
//! }
//! ```
//!
//! ```no_run
//! use source2rust_cs2::{ApiError, CCSPlayerController};
//!
//! fn update_player(player: &CCSPlayerController) -> Result<(), ApiError> {
//!     let pawn = player.pawn();
//!     pawn.try_set_health(10)?;
//!     pawn.try_set_gravity_scale(1.0)?;
//!     pawn.try_set_takes_damage(true)?;
//!     pawn.c_body_component().scene_node().try_set_scale(0.1)?;
//!     Ok(())
//! }
//! ```

//! Runtime metadata queries do not require an entity:
//! ```no_run
//! use source2rust_cs2::schema;
//!
//! fn inspect_health() {
//!     if schema::schema_has_field("CCSPlayerPawn", "m_iHealth") {
//!         let offset = schema::schema_get_offset("CCSPlayerPawn", "m_iHealth");
//!         let size = schema::schema_get_field_size("CCSPlayerPawn", "m_iHealth");
//!         let networked = schema::schema_is_networked("CCSPlayerPawn", "m_iHealth");
//!         println!("Health: offset={offset}, size={size}, networked={networked}");
//!     }
//! }
//! ```
//!
//! Manual access with a separate network notification:
//! ```no_run
//! use source2rust_cs2::{ApiError, CCSPlayerController, schema::SchemaField};
//!
//! fn update_health(player: &CCSPlayerController) -> Result<(), ApiError> {
//!     const HEALTH: SchemaField<i32> = SchemaField::new(c"CBaseEntity", c"m_iHealth");
//!     let pawn = player.pawn();
//!     HEALTH.try_set(pawn.schema(), &75, false)?;
//!     HEALTH.try_state_changed(pawn.schema())?;
//!     Ok(())
//! }
//! ```

pub(crate) use source2rust_host::expect_api as expect_access;
pub use source2rust_sdk::schema::*;

#[rustfmt::skip]
pub mod generated;
pub use generated::{enum_types as enums, wrappers};
