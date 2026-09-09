use core::ffi::CStr;
use core::marker::PhantomData;

use super::{SchemaObject, SchemaRead, SchemaWrite};
use crate::ApiError;

pub struct SchemaField<T> {
    pub class: &'static CStr,
    pub field: &'static CStr,
    marker: PhantomData<fn() -> T>,
}

impl<T> SchemaField<T> {
    pub const fn new(class: &'static CStr, field: &'static CStr) -> Self {
        Self {
            class,
            field,
            marker: PhantomData,
        }
    }

    #[track_caller]
    pub fn state_changed(&self, object: &SchemaObject) {
        super::expect_access(self.try_state_changed(object), "SchemaField::state_changed");
    }

    pub fn try_state_changed(&self, object: &SchemaObject) -> Result<(), ApiError> {
        object.follow(self.class, self.field).state_changed()
    }
}

impl<T: SchemaRead> SchemaField<T> {
    #[track_caller]
    pub fn get(&self, object: &SchemaObject) -> T {
        super::expect_access(self.try_get(object), "SchemaField::get")
    }

    pub fn try_get(&self, object: &SchemaObject) -> Result<T, ApiError> {
        T::read_schema(object.follow(self.class, self.field))
    }
}

impl<T: SchemaWrite> SchemaField<T> {
    #[track_caller]
    pub fn set(&self, object: &SchemaObject, value: &T, change_state: bool) {
        super::expect_access(self.try_set(object, value, change_state), "SchemaField::set");
    }

    pub fn try_set(&self, object: &SchemaObject, value: &T, change_state: bool) -> Result<(), ApiError> {
        value.write_schema_with_state(&object.follow(self.class, self.field), change_state)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityHandle<T> {
    value: i32,
    marker: PhantomData<fn() -> T>,
}

impl<T> EntityHandle<T> {
    pub const fn new(value: i32) -> Self {
        Self {
            value,
            marker: PhantomData,
        }
    }

    pub const fn value(&self) -> i32 {
        self.value
    }
}

impl<T: super::SchemaRead> EntityHandle<T> {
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
