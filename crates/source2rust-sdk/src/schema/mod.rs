//! Checked schema access, engine value types and generated-metadata support.
//!
//! Use a game SDK's generated wrappers for ordinary entity fields. This module
//! provides the shared machinery and dynamic access when a field is not wrapped.
//!
//! # Read a dynamic field
//!
//! ```no_run
//! use source2rust_sdk::{players::Player, schema::{SchemaField, SchemaObject}};
//!
//! fn read_team(player: &impl Player) -> Result<u8, source2rust_sdk::ApiError> {
//!     const TEAM: SchemaField<u8> = SchemaField::new(c"CBaseEntity", c"m_iTeamNum");
//!     player.checked_slot()?;
//!     let object = SchemaObject::from_entity(player.handle());
//!     TEAM.try_get(&object)
//! }
//! ```
//!
//! The class and field names must exist in the running game, and the Rust type must
//! match their schema type. Offsets are resolved at runtime; do not hard-code them
//! from a previous game build.
//!
//! # Objects and handles
//!
//! [`SchemaObject`] is a checked path to engine data, not an owning allocation.
//! [`EntityHandle`] preserves both the entity index and serial number. A non-null
//! path or a cloned wrapper does not keep its target alive. Revalidate before using
//! it in a later callback. Engine access requires the game thread.
//!
//! # Layout metadata from background threads
//!
//! [`schema_get_offset`], [`schema_get_class_size`], [`schema_get_field_size`],
//! [`schema_class_exists`] and [`schema_has_field`] read an immutable snapshot
//! prepared when the native module loads. They can also run on background threads,
//! including the first lookup of a class or field. Names are case-sensitive;
//! inherited fields include the base offset. Unknown names are not added to a cache.
//! [`schema_is_networked`] still requires the game thread because it uses the
//! engine's network serializer database. Entity reads and writes also remain on that thread.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//! tasks::run_blocking(|| {
//!     let offset = schema::schema_get_offset("CBaseEntity", "m_iHealth");
//!     assert!(offset >= 0);
//!     // Knowing an offset does not make live entity memory safe to access here.
//! });
//! ```
//!
//! # Reads, writes and networking
//!
//! [`SchemaRead`] and [`SchemaWrite`] define supported value conversions.
//! [`SchemaField::get`] and `set` panic on access errors; `try_get` and `try_set`
//! return [`ApiError`](crate::ApiError). `change_state = true` requests network notification where
//! the field supports it. When batching writes with notification disabled, mark the
//! field changed explicitly after the batch. Writes do not replace gameplay methods
//! that must also update engine state.
//!
//! [`SchemaArray`] and [`SchemaVector`] access engine collections without copying
//! the entire collection. Their values remain subject to object validity and bounds
//! checks. Iterate only while the underlying collection is stable.
//!
//! # Reference types
//!
//! [`SchemaClass`], [`SchemaType`] and [`SchemaEnum`] describe generated metadata.
//! They do not themselves read live entity data. Vector and angle operations are
//! documented in [`crate::math`].

mod collections;
mod schema_types;
mod values;
pub use collections::{SchemaArray, SchemaVector};
pub use schema_types::{EntityHandle, SchemaField};
pub use values::*;

pub(crate) use source2rust_host::expect_api as expect_access;

use crate::expect_api;
use source2rust_host::schema as host;
pub use source2rust_host::schema::SchemaObject;

/// Returns a field's runtime byte offset, including inherited fields, on any thread.
/// Panics for missing or restricted fields. Does not access live entity memory.
#[track_caller]
pub fn schema_get_offset(class_name: &str, field_name: &str) -> i32 {
    expect_api(host::schema_get_offset(class_name, field_name), "schema_get_offset")
}

/// Returns the runtime size of a declared class in bytes. Available on any thread.
#[track_caller]
pub fn schema_get_class_size(class_name: &str) -> i32 {
    expect_api(host::schema_get_class_size(class_name), "schema_get_class_size")
}

/// Returns the runtime size of a field in bytes. Available on any thread.
#[track_caller]
pub fn schema_get_field_size(class_name: &str, field_name: &str) -> i32 {
    expect_api(host::schema_get_field_size(class_name, field_name), "schema_get_field_size")
}

/// Whether the runtime schema declares this class. Available on any thread.
#[track_caller]
pub fn schema_class_exists(class_name: &str) -> bool {
    expect_api(host::schema_class_exists(class_name), "schema_class_exists")
}

/// Whether the runtime schema exposes this field on the class. Available on any thread.
#[track_caller]
pub fn schema_has_field(class_name: &str, field_name: &str) -> bool {
    expect_api(host::schema_has_field(class_name, field_name), "schema_has_field")
}

/// Whether this field has schema networking metadata. Requires the game thread.
#[track_caller]
pub fn schema_is_networked(class_name: &str, field_name: &str) -> bool {
    expect_api(host::schema_is_networked(class_name, field_name), "schema_is_networked")
}

/// Reads a 32-bit integer field from a full entity handle; panics on access/type failure.
#[track_caller]
pub fn schema_get_int(entity_handle: i32, class_name: &str, field_name: &str) -> i32 {
    expect_api(host::schema_get_int(entity_handle, class_name, field_name), "schema_get_int")
}

/// Writes a 32-bit integer field, optionally notifying networking; panics on failure.
#[track_caller]
pub fn schema_set_int(entity_handle: i32, class_name: &str, field_name: &str, value: i32, change_state: bool) {
    expect_api(
        host::schema_set_int(entity_handle, class_name, field_name, value, change_state),
        "schema_set_int",
    )
}

/// Reads a 32-bit float field from a full entity handle; panics on access/type failure.
#[track_caller]
pub fn schema_get_float(entity_handle: i32, class_name: &str, field_name: &str) -> f32 {
    expect_api(host::schema_get_float(entity_handle, class_name, field_name), "schema_get_float")
}

/// Writes a 32-bit float field, optionally notifying networking; panics on failure.
#[track_caller]
pub fn schema_set_float(entity_handle: i32, class_name: &str, field_name: &str, value: f32, change_state: bool) {
    expect_api(
        host::schema_set_float(entity_handle, class_name, field_name, value, change_state),
        "schema_set_float",
    )
}

/// Reads a boolean field from a full entity handle; panics on access/type failure.
#[track_caller]
pub fn schema_get_bool(entity_handle: i32, class_name: &str, field_name: &str) -> bool {
    expect_api(host::schema_get_bool(entity_handle, class_name, field_name), "schema_get_bool")
}

/// Writes a boolean field, optionally notifying networking; panics on failure.
#[track_caller]
pub fn schema_set_bool(entity_handle: i32, class_name: &str, field_name: &str, value: bool, change_state: bool) {
    expect_api(
        host::schema_set_bool(entity_handle, class_name, field_name, value, change_state),
        "schema_set_bool",
    )
}

/// The engine schema category of a type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeCategory {
    /// A built-in scalar type.
    Builtin,
    /// A pointer to another schema type.
    Pointer,
    /// An engine bitfield type.
    Bitfield,
    /// A fixed-length array.
    FixedArray,
    /// An engine-defined atomic or templated type.
    Atomic,
    /// A class declared in schema.
    DeclaredClass,
    /// An enum declared in schema.
    DeclaredEnum,
    /// No type category is available.
    None,
}

/// Refines an atomic schema type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtomicCategory {
    /// A non-template atomic type.
    Basic,
    /// A templated atomic type.
    Template,
    /// An engine collection type.
    Collection,
}

/// Generated description of an engine field type.
#[derive(Debug)]
pub struct SchemaType {
    /// Exact engine schema name.
    pub name: &'static str,
    /// Top-level type category.
    pub category: TypeCategory,
    /// Atomic subtype when applicable.
    pub atomic: Option<AtomicCategory>,
    /// Element or pointed-to type when described by the schema.
    pub inner: Option<&'static SchemaType>,
    /// Fixed array length, if this is an array.
    pub array_size: Option<usize>,
}

/// Name and type of a field declared by an engine class.
#[derive(Debug)]
pub struct SchemaFieldInfo {
    /// Exact engine schema name.
    pub name: &'static str,
    /// Generated field type information.
    pub ty: SchemaType,
}

/// Class metadata; use wrappers or field descriptors for live access.
#[derive(Debug)]
pub struct SchemaClass {
    /// Exact engine schema name.
    pub name: &'static str,
    /// Engine name of the base class, if any.
    pub parent: Option<&'static str>,
    /// Fields declared on this class, excluding inherited fields.
    pub fields: &'static [SchemaFieldInfo],
}

/// Engine enum metadata with its storage width.
#[derive(Debug)]
pub struct SchemaEnum {
    /// Exact engine schema name.
    pub name: &'static str,
    /// Enum storage width in bytes.
    pub size: u8,
    /// Named values in the generated schema.
    pub items: &'static [SchemaEnumItem],
}

/// One named enum value represented as raw bits.
#[derive(Debug)]
pub struct SchemaEnumItem {
    /// Exact engine schema name.
    pub name: &'static str,
    /// Raw enum bits, masked to the declared enum width.
    pub value: u64,
}
