use core::marker::PhantomData;

use source2rust_host::schema::{CollectionAction, SchemaObject};

use super::{SchemaRead, SchemaWrite};
use crate::ApiError;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaArray<T> {
    object: SchemaObject,
    marker: PhantomData<fn() -> T>,
}

impl<T> SchemaArray<T> {
    pub(crate) fn new(object: SchemaObject) -> Self {
        Self {
            object,
            marker: PhantomData,
        }
    }

    pub fn len(&self) -> Result<usize, ApiError> {
        self.object.collection_count()
    }

    pub fn is_empty(&self) -> Result<bool, ApiError> {
        Ok(self.len()? == 0)
    }

    pub fn state_changed(&self) -> Result<(), ApiError> {
        self.object.state_changed()
    }
}

impl<T: SchemaRead> SchemaArray<T> {
    pub fn get(&self, index: usize) -> Result<T, ApiError> {
        T::read_schema(self.object.element(index)?)
    }

    pub fn iter(&self) -> Result<impl Iterator<Item = Result<T, ApiError>> + '_, ApiError> {
        Ok((0..self.len()?).map(|index| self.get(index)))
    }
}

impl<T: SchemaWrite> SchemaArray<T> {
    pub fn set(&self, index: usize, value: T) -> Result<(), ApiError> {
        self.set_with_state(index, value, true)
    }

    pub fn set_with_state(&self, index: usize, value: T, change_state: bool) -> Result<(), ApiError> {
        value.write_schema_with_state(&self.object.element(index)?, change_state)
    }
}

impl<T> SchemaRead for SchemaArray<T> {
    fn read_schema(object: SchemaObject) -> Result<Self, ApiError> {
        object.collection_count()?;
        Ok(Self::new(object))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaVector<T>(SchemaArray<T>);

impl<T> SchemaVector<T> {
    pub(crate) fn new(object: SchemaObject) -> Self {
        Self(SchemaArray::new(object))
    }

    pub fn resize(&self, length: usize) -> Result<(), ApiError> {
        self.0.object.edit_collection(CollectionAction::Resize, length, 0)
    }

    pub fn clear(&self) -> Result<(), ApiError> {
        self.resize(0)
    }

    pub fn insert_default(&self, index: usize, count: usize) -> Result<(), ApiError> {
        self.0.object.edit_collection(CollectionAction::Insert, index, count)
    }

    pub fn remove(&self, index: usize, count: usize) -> Result<(), ApiError> {
        self.0.object.edit_collection(CollectionAction::Remove, index, count)
    }

    pub fn swap(&self, first: usize, second: usize) -> Result<(), ApiError> {
        self.0.object.edit_collection(CollectionAction::Swap, first, second)
    }
}

impl<T> core::ops::Deref for SchemaVector<T> {
    type Target = SchemaArray<T>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> SchemaRead for SchemaVector<T> {
    fn read_schema(object: SchemaObject) -> Result<Self, ApiError> {
        object.collection_count()?;
        Ok(Self::new(object))
    }
}
