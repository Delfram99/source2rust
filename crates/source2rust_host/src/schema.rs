//! Scalar access by entity handle, using the class that declares the field.

use std::ffi::CString;

use crate::{ApiError, host};

fn field_names(class_name: &str, field_name: &str) -> Result<(CString, CString), ApiError> {
    if class_name.is_empty() || field_name.is_empty() {
        return Err(ApiError::InvalidString);
    }
    let class = CString::new(class_name).map_err(|_| ApiError::InvalidString)?;
    let field = CString::new(field_name).map_err(|_| ApiError::InvalidString)?;
    Ok((class, field))
}

macro_rules! scalar_accessors {
    ($get:ident, $set:ident, $ty:ty, $abi_ty:ty, $from_abi:expr) => {
        pub fn $get(entity_handle: i32, class_name: &str, field_name: &str) -> Result<$ty, ApiError> {
            let api = host::schema_api()?;
            let function = api.$get.ok_or(ApiError::FunctionNotAvailable)?;
            let (class, field) = field_names(class_name, field_name)?;
            let mut value: $abi_ty = Default::default();

            if !unsafe { function(entity_handle, class.as_ptr(), field.as_ptr(), &mut value) } {
                return Err(ApiError::SchemaAccessFailed);
            }

            Ok(($from_abi)(value))
        }

        pub fn $set(entity_handle: i32, class_name: &str, field_name: &str, value: $ty, change_state: bool) -> Result<(), ApiError> {
            let api = host::schema_api()?;
            let function = api.$set.ok_or(ApiError::FunctionNotAvailable)?;
            let (class, field) = field_names(class_name, field_name)?;

            if !unsafe { function(entity_handle, class.as_ptr(), field.as_ptr(), value as $abi_ty, change_state) } {
                return Err(ApiError::SchemaAccessFailed);
            }

            Ok(())
        }
    };
}

scalar_accessors!(schema_get_int, schema_set_int, i32, i32, |value| value);
scalar_accessors!(schema_get_float, schema_set_float, f32, f32, |value| value);
scalar_accessors!(schema_get_bool, schema_set_bool, bool, u8, |value| value != 0);
