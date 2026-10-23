use core::marker::PhantomData;

use source2rust_host::schema::{CollectionAction, SchemaObject};

use super::{SchemaRead, SchemaWrite};
use crate::ApiError;

/// Checked view of a fixed-size engine collection. It does not own its elements.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaArray<T> {
    object: SchemaObject,
    marker: PhantomData<fn() -> T>,
}

impl<T> SchemaArray<T> {
    /// Wraps a schema collection path without eagerly reading its elements.
    pub fn new(object: SchemaObject) -> Self {
        Self {
            object,
            marker: PhantomData,
        }
    }

    /// Reads the current collection length; panics on access failure.
    #[track_caller]
    pub fn len(&self) -> usize {
        super::expect_access(self.try_len(), "SchemaArray::len")
    }

    /// Reads the current length, returning access errors.
    pub fn try_len(&self) -> Result<usize, ApiError> {
        self.object.collection_count()
    }

    /// Whether the current collection length is zero; panics on access failure.
    #[track_caller]
    pub fn is_empty(&self) -> bool {
        super::expect_access(self.try_is_empty(), "SchemaArray::is_empty")
    }

    /// Tests for an empty collection, returning access errors.
    pub fn try_is_empty(&self) -> Result<bool, ApiError> {
        Ok(self.try_len()? == 0)
    }

    /// Marks the collection changed for networking; panics on access failure.
    #[track_caller]
    pub fn state_changed(&self) {
        super::expect_access(self.try_state_changed(), "SchemaArray::state_changed");
    }

    /// Marks the collection changed for networking, returning access errors.
    pub fn try_state_changed(&self) -> Result<(), ApiError> {
        self.object.state_changed()
    }
}

impl<T: SchemaRead> SchemaArray<T> {
    /// Reads one element by zero-based index; panics on invalid access or bounds.
    #[track_caller]
    pub fn get(&self, index: usize) -> T {
        super::expect_access(self.try_get(index), "SchemaArray::get")
    }

    /// Reads one element with bounds and schema validation.
    pub fn try_get(&self, index: usize) -> Result<T, ApiError> {
        T::read_schema(self.object.element(index)?)
    }

    /// Iterates using the initial length, reading elements lazily. Do not resize during iteration.
    #[track_caller]
    pub fn iter(&self) -> impl Iterator<Item = T> + '_ {
        (0..self.len()).map(|index| self.get(index))
    }

    /// Reads the initial length and returns an iterator whose element reads can each fail.
    pub fn try_iter(&self) -> Result<impl Iterator<Item = Result<T, ApiError>> + '_, ApiError> {
        Ok((0..self.try_len()?).map(|index| self.try_get(index)))
    }
}

impl<T: SchemaWrite> SchemaArray<T> {
    /// Writes an element and notifies networking; panics on invalid access or bounds.
    #[track_caller]
    pub fn set(&self, index: usize, value: T) {
        super::expect_access(self.try_set(index, value), "SchemaArray::set");
    }

    /// Writes an element with network notification, returning errors.
    pub fn try_set(&self, index: usize, value: T) -> Result<(), ApiError> {
        self.try_set_with_state(index, value, true)
    }

    /// Writes an element with explicit control over network notification; panics on failure.
    #[track_caller]
    pub fn set_with_state(&self, index: usize, value: T, change_state: bool) {
        super::expect_access(self.try_set_with_state(index, value, change_state), "SchemaArray::set_with_state");
    }

    /// Writes an element with explicit network notification policy, returning errors.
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

/// Checked resizable engine collection; element access is inherited from `SchemaArray`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaVector<T>(SchemaArray<T>);

impl<T> SchemaVector<T> {
    /// Wraps a schema collection path without eagerly reading its elements.
    pub fn new(object: SchemaObject) -> Self {
        Self(SchemaArray::new(object))
    }

    /// Changes the engine vector length; panics if unsupported or invalid.
    #[track_caller]
    pub fn resize(&self, length: usize) {
        super::expect_access(self.try_resize(length), "SchemaVector::resize");
    }

    /// Changes the engine vector length, returning errors for unsupported or invalid operations.
    pub fn try_resize(&self, length: usize) -> Result<(), ApiError> {
        self.0.object.edit_collection(CollectionAction::Resize, length, 0)
    }

    /// Removes every element from the engine vector; panics on failure.
    #[track_caller]
    pub fn clear(&self) {
        super::expect_access(self.try_clear(), "SchemaVector::clear");
    }

    /// Removes every element, returning engine access errors.
    pub fn try_clear(&self) -> Result<(), ApiError> {
        self.try_resize(0)
    }

    /// Inserts `count` default-initialized elements at a zero-based index; panics on failure.
    #[track_caller]
    pub fn insert_default(&self, index: usize, count: usize) {
        super::expect_access(self.try_insert_default(index, count), "SchemaVector::insert_default");
    }

    /// Inserts default-initialized elements, returning bounds or engine errors.
    pub fn try_insert_default(&self, index: usize, count: usize) -> Result<(), ApiError> {
        self.0.object.edit_collection(CollectionAction::Insert, index, count)
    }

    /// Removes `count` elements starting at a zero-based index; panics on failure.
    #[track_caller]
    pub fn remove(&self, index: usize, count: usize) {
        super::expect_access(self.try_remove(index, count), "SchemaVector::remove");
    }

    /// Removes a range of elements, returning bounds or engine errors.
    pub fn try_remove(&self, index: usize, count: usize) -> Result<(), ApiError> {
        self.0.object.edit_collection(CollectionAction::Remove, index, count)
    }

    /// Swaps two indexed elements; panics on invalid access or bounds.
    #[track_caller]
    pub fn swap(&self, first: usize, second: usize) {
        super::expect_access(self.try_swap(first, second), "SchemaVector::swap");
    }

    /// Swaps two indexed elements, returning bounds or engine errors.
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
