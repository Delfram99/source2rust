use core::ffi::CStr;
use core::marker::PhantomData;

use super::{SchemaObject, SchemaRead, SchemaWrite};
use crate::ApiError;

/// Reusable typed field descriptor. Construction stores names without accessing the engine.
pub struct SchemaField<T> {
    /// Engine class declaring the field.
    pub class: &'static CStr,
    /// Exact engine field name.
    pub field: &'static CStr,
    marker: PhantomData<fn() -> T>,
}

impl<T> SchemaField<T> {
    /// Builds a descriptor from static NUL-terminated class and field names.
    pub const fn new(class: &'static CStr, field: &'static CStr) -> Self {
        Self {
            class,
            field,
            marker: PhantomData,
        }
    }

    /// Notifies networking of this field's change; panics if the path is invalid.
    #[track_caller]
    pub fn state_changed(&self, object: &SchemaObject) {
        super::expect_access(self.try_state_changed(object), "SchemaField::state_changed");
    }

    /// Notifies networking of this field's change, returning access errors.
    pub fn try_state_changed(&self, object: &SchemaObject) -> Result<(), ApiError> {
        object.follow(self.class, self.field).state_changed()
    }
}

impl<T: SchemaRead> SchemaField<T> {
    /// Reads a typed value through the object path; panics on failure.
    #[track_caller]
    pub fn get(&self, object: &SchemaObject) -> T {
        super::expect_access(self.try_get(object), "SchemaField::get")
    }

    /// Reads a typed value, returning errors for invalid paths or incompatible types.
    pub fn try_get(&self, object: &SchemaObject) -> Result<T, ApiError> {
        T::read_schema(object.follow(self.class, self.field))
    }
}

impl<T: SchemaWrite> SchemaField<T> {
    /// Writes a typed value with optional network notification; panics on failure.
    #[track_caller]
    pub fn set(&self, object: &SchemaObject, value: &T, change_state: bool) {
        super::expect_access(self.try_set(object, value, change_state), "SchemaField::set");
    }

    /// Writes a typed value with optional network notification, returning access errors.
    pub fn try_set(&self, object: &SchemaObject, value: &T, change_state: bool) -> Result<(), ApiError> {
        value.write_schema_with_state(&object.follow(self.class, self.field), change_state)
    }
}

/// Typed full entity handle containing index and serial bits. It does not own the entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityHandle<T> {
    value: i32,
    marker: PhantomData<fn() -> T>,
}

impl<T> EntityHandle<T> {
    /// Wraps raw handle bits without resolving or validating the entity.
    pub const fn new(value: i32) -> Self {
        Self {
            value,
            marker: PhantomData,
        }
    }

    /// Returns raw full-handle bits; these are not an entity index.
    pub const fn value(&self) -> i32 {
        self.value
    }
}

impl<T: super::SchemaRead> EntityHandle<T> {
    /// Resolves this handle as `T`, or returns `None` if resolution or type validation fails.
    pub fn get(&self) -> Option<T> {
        T::read_schema(source2rust_host::schema::SchemaObject::from_entity(self.value)).ok()
    }
}

impl<T> super::SchemaRead for EntityHandle<T> {
    fn read_schema(object: source2rust_host::schema::SchemaObject) -> Result<Self, crate::ApiError> {
        use source2rust_host::schema::ValueType;
        Ok(Self::new(i32::from_ne_bytes(object.read_value::<4>(ValueType::EntityHandle)?)))
    }
}

impl<T> super::SchemaWrite for EntityHandle<T> {
    fn write_schema_with_state(&self, object: &SchemaObject, change_state: bool) -> Result<(), crate::ApiError> {
        use source2rust_host::schema::ValueType;
        object.write_value(ValueType::EntityHandle, &self.value.to_ne_bytes(), change_state)
    }
}
