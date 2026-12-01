use std::ffi::CStr;
use std::fmt;
use std::hash::{Hash, Hasher};

use source2rust_abi::{RSSchemaField, SCHEMA_PATH_SKELETON_INSTANCE, SCHEMA_PATH_VDATA};

/// ABI-ready storage. Non-null names always come from immutable static C strings.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub(super) struct PathStep(RSSchemaField);

impl PathStep {
    pub(super) fn field(class: &'static CStr, field: &'static CStr) -> Self {
        Self(RSSchemaField {
            class_name: class.as_ptr(),
            field_name: field.as_ptr(),
            index: -1,
        })
    }

    pub(super) fn index(index: i32) -> Self {
        Self(RSSchemaField {
            class_name: std::ptr::null(),
            field_name: std::ptr::null(),
            index,
        })
    }

    fn names(&self) -> Option<(&'static CStr, &'static CStr)> {
        if self.0.index != -1 {
            return None;
        }

        // SAFETY: Field steps can only be constructed from &'static CStr; index steps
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
