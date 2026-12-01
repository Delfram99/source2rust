use std::{ffi::c_void, marker::PhantomData, rc::Rc};

use source2rust_abi::RSEntityKeyValueType as ValueType;

use crate::{ApiError, host};

/// Owns one reference to the engine's spawn parameters.
pub struct EntityKeyValues {
    handle: u64,
    release: unsafe extern "C" fn(u64),
    _local: PhantomData<Rc<()>>,
}

macro_rules! value_methods {
    ($get:ident, $set:ident, $ty:ty, $kind:ident) => {
        pub fn $get(&self, key: &str, default: $ty) -> Result<$ty, ApiError> {
            self.read(key, ValueType::$kind, default)
        }

        pub fn $set(&mut self, key: &str, value: $ty) -> Result<(), ApiError> {
            self.write(key, ValueType::$kind, value)
        }
    };
}

impl EntityKeyValues {
    pub fn new() -> Result<Self, ApiError> {
        let api = host::keyvalues_api()?;
        let create = api.entity_kv_create.ok_or(ApiError::FunctionNotAvailable)?;
        let release = api.entity_kv_release.ok_or(ApiError::FunctionNotAvailable)?;
        let handle = unsafe { create() };

        if handle == 0 {
            return Err(ApiError::KeyValuesOperationFailed);
        }

        Ok(Self {
            handle,
            release,
            _local: PhantomData,
        })
    }

    pub(crate) fn handle(&self) -> u64 {
        self.handle
    }

    pub fn has_value(&self, key: &str) -> Result<bool, ApiError> {
        let function = host::keyvalues_api()?.entity_kv_has_value.ok_or(ApiError::FunctionNotAvailable)?;
        host::with_c_str(key, |key| Ok(unsafe { function(self.handle, key.as_ptr()) }))
    }

    fn read<T: Copy>(&self, key: &str, kind: ValueType, mut value: T) -> Result<T, ApiError> {
        let function = host::keyvalues_api()?.entity_kv_get_value.ok_or(ApiError::FunctionNotAvailable)?;

        host::with_c_str(key, |key| {
            let success = unsafe { function(self.handle, key.as_ptr(), kind, std::ptr::from_mut(&mut value).cast()) };
            if success {
                Ok(value)
            } else {
                Err(ApiError::KeyValuesOperationFailed)
            }
        })
    }

    fn write<T: Copy>(&mut self, key: &str, kind: ValueType, value: T) -> Result<(), ApiError> {
        let function = host::keyvalues_api()?.entity_kv_set_value.ok_or(ApiError::FunctionNotAvailable)?;

        host::with_c_str(key, |key| {
            let success = unsafe { function(self.handle, key.as_ptr(), kind, std::ptr::from_ref(&value).cast()) };
            if success { Ok(()) } else { Err(ApiError::KeyValuesOperationFailed) }
        })
    }

    pub fn get_string(&self, key: &str, default: &str) -> Result<String, ApiError> {
        let function = host::keyvalues_api()?.entity_kv_get_string.ok_or(ApiError::FunctionNotAvailable)?;

        host::with_c_str(key, |key| {
            host::with_c_str(default, |default| {
                let value = unsafe { function(self.handle, key.as_ptr(), default.as_ptr()) };
                Ok(unsafe { host::string_from_c_ptr(value) }.into_owned())
            })
        })
    }

    pub fn set_string(&mut self, key: &str, value: &str) -> Result<(), ApiError> {
        let function = host::keyvalues_api()?.entity_kv_set_string.ok_or(ApiError::FunctionNotAvailable)?;

        host::with_c_str(key, |key| {
            host::with_c_str(value, |value| {
                unsafe { function(self.handle, key.as_ptr(), value.as_ptr()) };
                Ok(())
            })
        })
    }

    pub fn get_bool(&self, key: &str, default: bool) -> Result<bool, ApiError> {
        self.read(key, ValueType::Bool, u8::from(default)).map(|value| value != 0)
    }

    pub fn set_bool(&mut self, key: &str, value: bool) -> Result<(), ApiError> {
        self.write(key, ValueType::Bool, u8::from(value))
    }

    value_methods!(get_int, set_int, i32, Int32);
    value_methods!(get_uint, set_uint, u32, UInt32);
    value_methods!(get_int64, set_int64, i64, Int64);
    value_methods!(get_uint64, set_uint64, u64, UInt64);
    value_methods!(get_float, set_float, f32, Float32);
    value_methods!(get_double, set_double, f64, Float64);
    value_methods!(get_ptr, set_ptr, *mut c_void, Pointer);
    value_methods!(get_string_token, set_string_token, u32, StringToken);
    value_methods!(get_entity_handle, set_entity_handle, i32, EntityHandle);
    value_methods!(get_color, set_color, [u8; 4], Color);
    value_methods!(get_vector, set_vector, [f32; 3], Vector);
    value_methods!(get_vector2d, set_vector2d, [f32; 2], Vector2D);
    value_methods!(get_vector4d, set_vector4d, [f32; 4], Vector4D);
    value_methods!(get_quaternion, set_quaternion, [f32; 4], Quaternion);
    value_methods!(get_angle, set_angle, [f32; 3], QAngle);
    value_methods!(get_matrix3x4, set_matrix3x4, [[f32; 4]; 3], Matrix3x4);
}

impl Drop for EntityKeyValues {
    fn drop(&mut self) {
        unsafe { (self.release)(self.handle) };
    }
}
