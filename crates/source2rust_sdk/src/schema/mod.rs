#[rustfmt::skip]
pub mod generated;

pub use source2rust_host::schema::{schema_get_bool, schema_get_float, schema_get_int, schema_set_bool, schema_set_float, schema_set_int};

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
pub struct SchemaField {
    pub name: &'static str,
    pub ty: SchemaType,
}

#[derive(Debug)]
pub struct SchemaClass {
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub fields: &'static [SchemaField],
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
