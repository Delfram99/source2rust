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

    #[track_caller]
    pub fn len(&self) -> usize {
        super::expect_access(self.try_len(), "SchemaArray::len")
    }

    pub fn try_len(&self) -> Result<usize, ApiError> {
        self.object.collection_count()
    }

    #[track_caller]
    pub fn is_empty(&self) -> bool {
        super::expect_access(self.try_is_empty(), "SchemaArray::is_empty")
    }

    pub fn try_is_empty(&self) -> Result<bool, ApiError> {
        Ok(self.try_len()? == 0)
    }

    #[track_caller]
    pub fn state_changed(&self) {
        super::expect_access(self.try_state_changed(), "SchemaArray::state_changed");
    }

    pub fn try_state_changed(&self) -> Result<(), ApiError> {
        self.object.state_changed()
    }
}

impl<T: SchemaRead> SchemaArray<T> {
    #[track_caller]
    pub fn get(&self, index: usize) -> T {
        super::expect_access(self.try_get(index), "SchemaArray::get")
    }

    pub fn try_get(&self, index: usize) -> Result<T, ApiError> {
        T::read_schema(self.object.element(index)?)
    }

    #[track_caller]
    pub fn iter(&self) -> impl Iterator<Item = T> + '_ {
        (0..self.len()).map(|index| self.get(index))
    }

    pub fn try_iter(&self) -> Result<impl Iterator<Item = Result<T, ApiError>> + '_, ApiError> {
        Ok((0..self.try_len()?).map(|index| self.try_get(index)))
    }
}

impl<T: SchemaWrite> SchemaArray<T> {
    #[track_caller]
    pub fn set(&self, index: usize, value: T) {
        super::expect_access(self.try_set(index, value), "SchemaArray::set");
    }

    pub fn try_set(&self, index: usize, value: T) -> Result<(), ApiError> {
        self.try_set_with_state(index, value, true)
    }

    #[track_caller]
    pub fn set_with_state(&self, index: usize, value: T, change_state: bool) {
        super::expect_access(self.try_set_with_state(index, value, change_state), "SchemaArray::set_with_state");
    }

    pub fn try_set_with_state(&self, index: usize, value: T, change_state: bool) -> Result<(), ApiError> {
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

    #[track_caller]
    pub fn resize(&self, length: usize) {
        super::expect_access(self.try_resize(length), "SchemaVector::resize");
    }

    pub fn try_resize(&self, length: usize) -> Result<(), ApiError> {
        self.0.object.edit_collection(CollectionAction::Resize, length, 0)
    }

    #[track_caller]
    pub fn clear(&self) {
        super::expect_access(self.try_clear(), "SchemaVector::clear");
    }

    pub fn try_clear(&self) -> Result<(), ApiError> {
        self.try_resize(0)
    }

    #[track_caller]
    pub fn insert_default(&self, index: usize, count: usize) {
        super::expect_access(self.try_insert_default(index, count), "SchemaVector::insert_default");
    }

    pub fn try_insert_default(&self, index: usize, count: usize) -> Result<(), ApiError> {
        self.0.object.edit_collection(CollectionAction::Insert, index, count)
    }

    #[track_caller]
    pub fn remove(&self, index: usize, count: usize) {
        super::expect_access(self.try_remove(index, count), "SchemaVector::remove");
    }

    pub fn try_remove(&self, index: usize, count: usize) -> Result<(), ApiError> {
        self.0.object.edit_collection(CollectionAction::Remove, index, count)
    }

    #[track_caller]
    pub fn swap(&self, first: usize, second: usize) {
        super::expect_access(self.try_swap(first, second), "SchemaVector::swap");
    }

    pub fn try_swap(&self, first: usize, second: usize) -> Result<(), ApiError> {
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
