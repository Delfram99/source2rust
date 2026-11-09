//! Schema access through re-resolvable paths rooted at entity handles.

use std::{
    ffi::{CStr, c_char},
    fmt,
    hash::{Hash, Hasher},
};

use crate::{ApiError, host};
use smallvec::SmallVec;
use source2rust_abi::{INVALID_ENTITY_HANDLE, S2RSchemaField, S2RSchemaObject, SCHEMA_PATH_SKELETON_INSTANCE, SCHEMA_PATH_VDATA};
pub use source2rust_abi::{S2RSchemaCollectionAction as CollectionAction, S2RSchemaValueType as ValueType};

const INLINE_PATH_CAPACITY: usize = 4;

/// ABI-ready storage. Non-null names always come from immutable static C strings.
#[repr(transparent)]
#[derive(Clone, Copy)]
struct PathStep(S2RSchemaField);

impl PathStep {
    fn field(class: &'static CStr, field: &'static CStr) -> Self {
        Self(S2RSchemaField {
            class_name: class.as_ptr(),
            field_name: field.as_ptr(),
            index: -1,
        })
    }

    fn index(index: i32) -> Self {
        Self(S2RSchemaField {
            class_name: std::ptr::null(),
            field_name: std::ptr::null(),
            index,
        })
    }

    fn names(&self) -> Option<(&'static CStr, &'static CStr)> {
        if self.0.index != -1 {
            return None;
        }
        // Field steps can only be constructed from &'static CStr; index steps
        // never use -1. The stored pointers therefore remain valid for this view.
        Some(unsafe { (CStr::from_ptr(self.0.class_name), CStr::from_ptr(self.0.field_name)) })
    }
}

// SAFETY: These pointers refer only to immutable static names, never to engine objects.
// Engine access still goes through the host's game-thread and validity checks.
unsafe impl Send for PathStep {}
// SAFETY: Sharing the static names cannot mutate them or access engine memory.
unsafe impl Sync for PathStep {}

impl PartialEq for PathStep {
    fn eq(&self, other: &Self) -> bool {
        self.0.index == other.0.index && self.names() == other.names()
    }
}

impl Eq for PathStep {}
impl Hash for PathStep {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.index.hash(state);
        self.names().hash(state);
    }
}

impl fmt::Debug for PathStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.names() {
            Some((class, field)) => f.debug_tuple("Field").field(&class).field(&field).finish(),
            None if self.0.index == SCHEMA_PATH_SKELETON_INSTANCE => f.write_str("SkeletonInstance"),
            None if self.0.index == SCHEMA_PATH_VDATA => f.write_str("VData"),
            None => f.debug_tuple("Index").field(&self.0.index).finish(),
        }
    }
}

/// A checked path rooted at a full entity handle, resolved on each engine access.
///
/// Cloning preserves the path, not the target lifetime. Short paths fit inline;
/// longer paths may allocate. Prefer game SDK wrappers for ordinary plugin code.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaObject {
    entity_handle: i32,
    path: SmallVec<[PathStep; INLINE_PATH_CAPACITY]>,
    error: Option<ApiError>,
}

impl SchemaObject {
    /// Builds a root path from a full handle without eagerly validating the entity.
    pub const fn from_entity(entity_handle: i32) -> Self {
        Self {
            entity_handle,
            path: SmallVec::new_const(),
            error: None,
        }
    }

    /// Appends a field step without reading the target yet.
    pub fn follow(&self, class: &'static CStr, field: &'static CStr) -> Self {
        let mut result = self.clone();
        result.path.push(PathStep::field(class, field));
        result
    }

    /// Appends an engine skeleton-instance step to this path.
    pub fn skeleton_instance(&self) -> Self {
        let mut result = self.clone();
        result.path.push(PathStep::index(SCHEMA_PATH_SKELETON_INSTANCE));
        result
    }

    /// Appends a static VData step to this path.
    pub fn v_data(&self) -> Self {
        let mut result = self.clone();
        result.path.push(PathStep::index(SCHEMA_PATH_VDATA));
        result
    }

    /// Reads an entity-handle field and creates a new root path. Read errors are retained for later access.
    pub fn entity(&self, class: &CStr, field: &CStr) -> Self {
        match self.get_handle(class, field) {
            Ok(handle) => Self::from_entity(handle),
            Err(error) => Self {
                error: Some(error),
                ..Self::from_entity(INVALID_ENTITY_HANDLE)
            },
        }
    }

    /// Validates this path against an expected class; host failures return false.
    pub fn is_valid(&self, class: &CStr) -> bool {
        self.with_object(|object| {
            let function = host::schema_api()?.schema_is_valid.ok_or(ApiError::FunctionNotAvailable)?;
            Ok(unsafe { function(object, class.as_ptr()) })
        })
        .unwrap_or(false)
    }

    /// Appends a collection index step; bounds are checked when the path is accessed.
    pub fn element(&self, index: usize) -> Result<Self, ApiError> {
        let index = i32::try_from(index).map_err(|_| ApiError::SchemaAccessFailed)?;
        let mut value = self.clone();
        value.path.push(PathStep::index(index));
        Ok(value)
    }

    /// Reads an engine-validated value of the given type and byte width.
    pub fn read_value<const N: usize>(&self, kind: ValueType) -> Result<[u8; N], ApiError> {
        self.with_object(|object| {
            let function = host::schema_api()?.schema_read.ok_or(ApiError::FunctionNotAvailable)?;
            let size = u32::try_from(N).map_err(|_| ApiError::SchemaAccessFailed)?;
            let mut output = [0; N];
            if !unsafe { function(object, kind, output.as_mut_ptr(), size) } {
                return Err(ApiError::SchemaAccessFailed);
            }
            Ok(output)
        })
    }

    /// Writes a type-checked value, optionally notifying networking.
    pub fn write_value(&self, kind: ValueType, input: &[u8], change_state: bool) -> Result<(), ApiError> {
        self.with_object(|object| {
            let function = host::schema_api()?.schema_write.ok_or(ApiError::FunctionNotAvailable)?;
            let size = u32::try_from(input.len()).map_err(|_| ApiError::SchemaAccessFailed)?;
            if !unsafe { function(object, kind, input.as_ptr(), size, change_state) } {
                return Err(ApiError::SchemaAccessFailed);
            }
            Ok(())
        })
    }

    /// Copies engine text into UTF-8, replacing invalid UTF-8 sequences.
    pub fn read_string(&self) -> Result<String, ApiError> {
        self.with_object(|object| {
            let function = host::schema_api()?.schema_read_string.ok_or(ApiError::FunctionNotAvailable)?;
            let mut buffer = [0; 512];
            let mut length = 0;
            if unsafe { function(object, buffer.as_mut_ptr(), buffer.len() as u32, &mut length) } {
                let bytes = buffer.get(..length as usize).ok_or(ApiError::SchemaAccessFailed)?;
                return Ok(String::from_utf8_lossy(bytes).into_owned());
            }
            if length as usize <= buffer.len() {
                return Err(ApiError::SchemaAccessFailed);
            }

            let mut bytes = vec![0; length as usize];
            if !unsafe { function(object, bytes.as_mut_ptr(), length, &mut length) } || length as usize > bytes.len() {
                return Err(ApiError::SchemaAccessFailed);
            }
            bytes.truncate(length as usize);
            Ok(String::from_utf8(bytes).unwrap_or_else(std::string::FromUtf8Error::into_utf8_lossy))
        })
    }

    /// Copies text into the engine field, optionally notifying networking.
    pub fn write_string(&self, input: &str, change_state: bool) -> Result<(), ApiError> {
        host::with_c_str(input, |input| {
            self.with_object(|object| {
                let function = host::schema_api()?.schema_write_string.ok_or(ApiError::FunctionNotAvailable)?;
                if !unsafe { function(object, input.as_ptr(), change_state) } {
                    return Err(ApiError::SchemaAccessFailed);
                }
                Ok(())
            })
        })
    }

    /// Reads the current collection length.
    pub fn collection_count(&self) -> Result<usize, ApiError> {
        self.with_object(|object| {
            let function = host::schema_api()?.schema_collection_count.ok_or(ApiError::FunctionNotAvailable)?;
            let mut count = 0;
            if !unsafe { function(object, &mut count) } {
                return Err(ApiError::SchemaAccessFailed);
            }
            Ok(count as usize)
        })
    }

    /// Performs a checked engine collection edit with network notification.
    pub fn edit_collection(&self, action: CollectionAction, index: usize, count: usize) -> Result<(), ApiError> {
        let index = u32::try_from(index).map_err(|_| ApiError::SchemaAccessFailed)?;
        let count = u32::try_from(count).map_err(|_| ApiError::SchemaAccessFailed)?;
        self.with_object(|object| {
            let function = host::schema_api()?.schema_collection_edit.ok_or(ApiError::FunctionNotAvailable)?;
            if !unsafe { function(object, action, index, count, true) } {
                return Err(ApiError::SchemaAccessFailed);
            }
            Ok(())
        })
    }

    /// Marks the resolved field changed for networking.
    pub fn state_changed(&self) -> Result<(), ApiError> {
        self.with_object(|object| {
            let function = host::schema_api()?.schema_state_changed.ok_or(ApiError::FunctionNotAvailable)?;
            if !unsafe { function(object) } {
                return Err(ApiError::SchemaAccessFailed);
            }
            Ok(())
        })
    }

    pub(crate) fn with_object<T>(&self, call: impl FnOnce(&S2RSchemaObject) -> Result<T, ApiError>) -> Result<T, ApiError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        // PathStep is transparent over S2RSchemaField. Borrow its contiguous
        // storage for this synchronous call instead of rebuilding the ABI path.
        call(&S2RSchemaObject {
            entity_handle: self.entity_handle,
            path: self.path.as_ptr().cast(),
            path_length: u32::try_from(self.path.len()).map_err(|_| ApiError::SchemaAccessFailed)?,
        })
    }
}

macro_rules! object_accessors {
    ($get:ident, $set:ident, $api_get:ident, $api_set:ident, $ty:ty, $abi_ty:ty, $from_abi:expr) => {
        impl SchemaObject {
            /// Reads a typed field relative to this checked object path.
            pub fn $get(&self, class: &CStr, field: &CStr) -> Result<$ty, ApiError> {
                self.with_object(|object| {
                    let function = host::schema_api()?.$api_get.ok_or(ApiError::FunctionNotAvailable)?;
                    let mut value: $abi_ty = Default::default();
                    if !unsafe { function(object, class.as_ptr(), field.as_ptr(), &mut value) } {
                        return Err(ApiError::SchemaAccessFailed);
                    }
                    Ok(($from_abi)(value))
                })
            }

            /// Writes a typed field relative to this path, with optional network notification.
            pub fn $set(&self, class: &CStr, field: &CStr, value: $ty, change_state: bool) -> Result<(), ApiError> {
                self.with_object(|object| {
                    let function = host::schema_api()?.$api_set.ok_or(ApiError::FunctionNotAvailable)?;
                    if !unsafe { function(object, class.as_ptr(), field.as_ptr(), value as $abi_ty, change_state) } {
                        return Err(ApiError::SchemaAccessFailed);
                    }
                    Ok(())
                })
            }
        }
    };
}

object_accessors!(get_int, set_int, schema_get_int, schema_set_int, i32, i32, |value| value);
object_accessors!(get_float, set_float, schema_get_float, schema_set_float, f32, f32, |value| value);
object_accessors!(get_bool, set_bool, schema_get_bool, schema_set_bool, bool, u8, |value| value != 0);
object_accessors!(get_handle, set_handle, schema_get_handle, schema_set_handle, i32, i32, |value| {
    value
});

fn with_field_names<T>(class_name: &str, field_name: &str, call: impl FnOnce(&CStr, &CStr) -> Result<T, ApiError>) -> Result<T, ApiError> {
    if class_name.is_empty() || field_name.is_empty() {
        return Err(ApiError::InvalidString);
    }
    host::with_c_str(class_name, |class| host::with_c_str(field_name, |field| call(class, field)))
}

macro_rules! scalar_accessors {
    ($get:ident, $set:ident, $method_get:ident, $method_set:ident, $ty:ty) => {
        pub fn $get(entity_handle: i32, class_name: &str, field_name: &str) -> Result<$ty, ApiError> {
            with_field_names(class_name, field_name, |class, field| {
                SchemaObject::from_entity(entity_handle).$method_get(class, field)
            })
        }

        pub fn $set(entity_handle: i32, class_name: &str, field_name: &str, value: $ty, change_state: bool) -> Result<(), ApiError> {
            with_field_names(class_name, field_name, |class, field| {
                SchemaObject::from_entity(entity_handle).$method_set(class, field, value, change_state)
            })
        }
    };
}

scalar_accessors!(schema_get_int, schema_set_int, get_int, set_int, i32);
scalar_accessors!(schema_get_float, schema_set_float, get_float, set_float, f32);
scalar_accessors!(schema_get_bool, schema_set_bool, get_bool, set_bool, bool);

fn query_class<T: Default>(class_name: &str, function: Option<unsafe extern "C" fn(*const c_char, *mut T) -> bool>) -> Result<T, ApiError> {
    if class_name.is_empty() {
        return Err(ApiError::InvalidString);
    }
    let function = function.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(class_name, |class| {
        let mut value = T::default();
        if !unsafe { function(class.as_ptr(), &mut value) } {
            return Err(ApiError::SchemaAccessFailed);
        }
        Ok(value)
    })
}

fn query_field<T: Default>(
    class_name: &str,
    field_name: &str,
    function: Option<unsafe extern "C" fn(*const c_char, *const c_char, *mut T) -> bool>,
) -> Result<T, ApiError> {
    let function = function.ok_or(ApiError::FunctionNotAvailable)?;
    with_field_names(class_name, field_name, |class, field| {
        let mut value = T::default();
        if !unsafe { function(class.as_ptr(), field.as_ptr(), &mut value) } {
            return Err(ApiError::SchemaAccessFailed);
        }
        Ok(value)
    })
}

/// Offset in bytes from the named class, including inherited fields. Available on background threads.
pub fn schema_get_offset(class_name: &str, field_name: &str) -> Result<i32, ApiError> {
    host::with_schema_metadata(|api| query_field(class_name, field_name, api.schema_get_offset))
}

pub fn schema_get_class_size(class_name: &str) -> Result<i32, ApiError> {
    host::with_schema_metadata(|api| query_class(class_name, api.schema_get_class_size))
}

/// Field storage size in bytes; pointer fields report the pointer size.
pub fn schema_get_field_size(class_name: &str, field_name: &str) -> Result<i32, ApiError> {
    host::with_schema_metadata(|api| query_field(class_name, field_name, api.schema_get_field_size))
}

pub fn schema_class_exists(class_name: &str) -> Result<bool, ApiError> {
    host::with_schema_metadata(|api| query_class(class_name, api.schema_class_exists)).map(|value| value != 0)
}

/// Missing classes and fields return `Ok(false)`.
pub fn schema_has_field(class_name: &str, field_name: &str) -> Result<bool, ApiError> {
    host::with_schema_metadata(|api| query_field(class_name, field_name, api.schema_has_field)).map(|value| value != 0)
}

/// Missing fields or unavailable network metadata return an error.
pub fn schema_is_networked(class_name: &str, field_name: &str) -> Result<bool, ApiError> {
    query_field(class_name, field_name, host::schema_api()?.schema_is_networked).map(|value| value != 0)
}
