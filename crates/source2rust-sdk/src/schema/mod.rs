//! Game-independent schema paths, typed fields, collections and value types.
//! Generated classes and enums are provided by each game SDK.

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

#[track_caller]
pub fn schema_get_offset(class_name: &str, field_name: &str) -> i32 {
    expect_api(host::schema_get_offset(class_name, field_name), "schema_get_offset")
}

#[track_caller]
pub fn schema_get_class_size(class_name: &str) -> i32 {
    expect_api(host::schema_get_class_size(class_name), "schema_get_class_size")
}

#[track_caller]
pub fn schema_get_field_size(class_name: &str, field_name: &str) -> i32 {
    expect_api(host::schema_get_field_size(class_name, field_name), "schema_get_field_size")
}

#[track_caller]
pub fn schema_class_exists(class_name: &str) -> bool {
    expect_api(host::schema_class_exists(class_name), "schema_class_exists")
}

#[track_caller]
pub fn schema_has_field(class_name: &str, field_name: &str) -> bool {
    expect_api(host::schema_has_field(class_name, field_name), "schema_has_field")
}

#[track_caller]
pub fn schema_is_networked(class_name: &str, field_name: &str) -> bool {
    expect_api(host::schema_is_networked(class_name, field_name), "schema_is_networked")
}

#[track_caller]
pub fn schema_get_int(entity_handle: i32, class_name: &str, field_name: &str) -> i32 {
    expect_api(host::schema_get_int(entity_handle, class_name, field_name), "schema_get_int")
}

#[track_caller]
pub fn schema_set_int(entity_handle: i32, class_name: &str, field_name: &str, value: i32, change_state: bool) {
    expect_api(
        host::schema_set_int(entity_handle, class_name, field_name, value, change_state),
        "schema_set_int",
    )
}

#[track_caller]
pub fn schema_get_float(entity_handle: i32, class_name: &str, field_name: &str) -> f32 {
    expect_api(host::schema_get_float(entity_handle, class_name, field_name), "schema_get_float")
}

#[track_caller]
pub fn schema_set_float(entity_handle: i32, class_name: &str, field_name: &str, value: f32, change_state: bool) {
    expect_api(
        host::schema_set_float(entity_handle, class_name, field_name, value, change_state),
        "schema_set_float",
    )
}

#[track_caller]
pub fn schema_get_bool(entity_handle: i32, class_name: &str, field_name: &str) -> bool {
    expect_api(host::schema_get_bool(entity_handle, class_name, field_name), "schema_get_bool")
}

#[track_caller]
pub fn schema_set_bool(entity_handle: i32, class_name: &str, field_name: &str, value: bool, change_state: bool) {
    expect_api(
        host::schema_set_bool(entity_handle, class_name, field_name, value, change_state),
        "schema_set_bool",
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeCategory {
    Builtin,
    Pointer,
    Bitfield,
    FixedArray,
    Atomic,
    DeclaredClass,
    DeclaredEnum,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtomicCategory {
    Basic,
    Template,
    Collection,
}

#[derive(Debug)]
pub struct SchemaType {
    pub name: &'static str,
    pub category: TypeCategory,
    pub atomic: Option<AtomicCategory>,
    pub inner: Option<&'static SchemaType>,
    pub array_size: Option<usize>,
}

#[derive(Debug)]
pub struct SchemaFieldInfo {
    pub name: &'static str,
    pub ty: SchemaType,
}

#[derive(Debug)]
pub struct SchemaClass {
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub fields: &'static [SchemaFieldInfo],
}

#[derive(Debug)]
pub struct SchemaEnum {
    pub name: &'static str,
    pub size: u8,
    pub items: &'static [SchemaEnumItem],
}

#[derive(Debug)]
pub struct SchemaEnumItem {
    pub name: &'static str,
    pub value: u64,
}
