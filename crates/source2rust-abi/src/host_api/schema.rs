use core::ffi::c_char;

pub const IFACE_SCHEMA: &[u8] = b"RSSchemaApi\0";

/// Value layouts accepted by schema field accessors.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RSSchemaValueType {
    Int8,
    UInt8,
    Int16,
    UInt16,
    Int32,
    UInt32,
    Int64,
    UInt64,
    Float32,
    Float64,
    Bool,
    Char,
    Enum8,
    Enum16,
    Enum32,
    Enum64,
    Vector2D,
    Vector,
    Vector4D,
    QAngle,
    Quaternion,
    Color,
    Transform,
    Matrix3x4,
    StringToken,
    EntityIndex,
    WorldGroupId,
    EntityHandle,
    ResourceHandle,
}

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RSSchemaCollectionAction {
    Resize,
    Insert,
    Remove,
    Swap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSSchemaField {
    pub class_name: *const c_char,
    pub field_name: *const c_char,
    pub index: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSSchemaObject {
    pub entity_handle: i32,
    pub path: *const RSSchemaField,
    pub path_length: u32,
}

/// Callbacks return true on success. Failed getters leave the output unchanged, except as documented below.
/// Boolean field values use bytes: getters write 0/1, setters treat nonzero as true.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSSchemaApi {
    pub schema_get_int: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            out_value: *mut i32,
        ) -> bool,
    >,
    pub schema_get_float: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            out_value: *mut f32,
        ) -> bool,
    >,
    pub schema_get_bool: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            out_value: *mut u8,
        ) -> bool,
    >,
    pub schema_set_int: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            value: i32,
            change_state: bool,
        ) -> bool,
    >,
    pub schema_set_float: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            value: f32,
            change_state: bool,
        ) -> bool,
    >,
    pub schema_set_bool: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            value: u8,
            change_state: bool,
        ) -> bool,
    >,
    pub schema_get_handle: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            out_value: *mut i32,
        ) -> bool,
    >,
    pub schema_set_handle: Option<
        unsafe extern "C" fn(
            object: *const RSSchemaObject,
            class_name: *const c_char,
            field_name: *const c_char,
            value: i32,
            change_state: bool,
        ) -> bool,
    >,
    pub schema_is_valid: Option<unsafe extern "C" fn(object: *const RSSchemaObject, class_name: *const c_char) -> bool>,

    pub schema_read:
        Option<unsafe extern "C" fn(value: *const RSSchemaObject, kind: RSSchemaValueType, output: *mut u8, size: u32) -> bool>,
    pub schema_write: Option<
        unsafe extern "C" fn(
            value: *const RSSchemaObject,
            kind: RSSchemaValueType,
            input: *const u8,
            size: u32,
            change_state: bool,
        ) -> bool,
    >,
    /// Copies bytes without a terminator; null output queries the length.
    /// A short buffer returns false and sets the required length without writing bytes.
    /// Other failures leave both outputs unchanged.
    pub schema_read_string:
        Option<unsafe extern "C" fn(value: *const RSSchemaObject, output: *mut u8, capacity: u32, length: *mut u32) -> bool>,
    pub schema_write_string: Option<unsafe extern "C" fn(value: *const RSSchemaObject, input: *const c_char, change_state: bool) -> bool>,

    pub schema_collection_count: Option<unsafe extern "C" fn(value: *const RSSchemaObject, count: *mut u32) -> bool>,
    pub schema_collection_edit: Option<
        unsafe extern "C" fn(
            value: *const RSSchemaObject,
            action: RSSchemaCollectionAction,
            index: u32,
            count: u32,
            change_state: bool,
        ) -> bool,
    >,

    pub schema_state_changed: Option<unsafe extern "C" fn(value: *const RSSchemaObject) -> bool>,

    /// The following five layout queries read an immutable snapshot and may run on any thread.
    pub schema_get_offset: Option<unsafe extern "C" fn(class_name: *const c_char, field_name: *const c_char, output: *mut i32) -> bool>,
    pub schema_get_class_size: Option<unsafe extern "C" fn(class_name: *const c_char, output: *mut i32) -> bool>,
    pub schema_get_field_size: Option<unsafe extern "C" fn(class_name: *const c_char, field_name: *const c_char, output: *mut i32) -> bool>,
    pub schema_class_exists: Option<unsafe extern "C" fn(class_name: *const c_char, output: *mut u8) -> bool>,
    pub schema_has_field: Option<unsafe extern "C" fn(class_name: *const c_char, field_name: *const c_char, output: *mut u8) -> bool>,
    /// Uses the live network serializer database; game thread only.
    pub schema_is_networked: Option<unsafe extern "C" fn(class_name: *const c_char, field_name: *const c_char, output: *mut u8) -> bool>,
}
