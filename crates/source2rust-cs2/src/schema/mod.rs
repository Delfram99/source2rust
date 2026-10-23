//! Generated fields and typed object access.
//!
//! Getters return values and setters notify the game for networked fields.
//! On failure they panic; plugin callbacks catch and log the panic, ending that callback.
//! Earlier writes are not rolled back. Use `try_*` methods to handle errors yourself.
//! Object paths resolve from the entity handle on each access; navigation remains lazy.
//!
//! # Browse classes, fields and enums
//!
//! | Reference | What you will find |
//! | --- | --- |
//! | [All schema classes](wrappers) | Alphabetical class list; each page maps engine fields to typed getters, setters and navigation methods |
//! | [All schema enums](enums) | Alphabetical type list; each page lists named constants and exact values |
//! | [Class metadata](generated::classes) | Declared fields and typed `SchemaField<T>` descriptors for manual access |
//! | [Enum metadata](generated::enums) | Names, storage widths and values for introspection |
//!
//! Start with [`wrappers::CBaseEntity`], [`wrappers::CCSPlayerPawn`] or
//! [`wrappers::CCSPlayerController`]. On each class page, follow its base-class
//! link for inherited fields; rustdoc also lists inherited methods under **Methods from Deref**.
//! The player-facing [`crate::CCSPlayerController`] additionally provides convenient
//! player operations; it is distinct from the generated schema wrapper.
//!
//! These catalogs cover the generated SDK snapshot. Unsupported and intentionally
//! excluded engine fields are not automatically writable through the SDK.
//!
//! # Typed access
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
//! # Enum values
//!
//! Generated enums are open newtypes with named constants, so unknown engine
//! values can be preserved. Their rustdoc pages therefore appear under **Structs**.
//! Always handle values outside the known constants:
//!
//! ```
//! use source2rust_cs2::schema::enums::MoveType_t;
//!
//! fn movement_name(value: MoveType_t) -> &'static str {
//!     match value {
//!         MoveType_t::MOVETYPE_WALK => "walking",
//!         MoveType_t::MOVETYPE_NOCLIP => "noclip",
//!         _ => "other or unknown",
//!     }
//! }
//!
//! let movement = MoveType_t::MOVETYPE_WALK;
//! assert_eq!(movement_name(movement), "walking");
//! let raw: u8 = movement.0;
//! assert_eq!(MoveType_t(raw), movement);
//! ```
//!
//! Bitwise operators are available, but only combine constants for engine types
//! documented as bit masks. A movement type, for example, is a single choice.
//!
//! # Handle access errors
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

//! # Runtime metadata
//!
//! These queries do not require an entity:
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
//! # Batched writes and network notification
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
/// Generated class metadata, enum values and typed checked wrappers. Regenerate through the schema tool.
pub mod generated;
pub use generated::{enum_types as enums, wrappers};
