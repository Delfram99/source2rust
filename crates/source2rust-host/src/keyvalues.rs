use std::ffi::{CStr, c_void};
use std::marker::PhantomData;
use std::rc::Rc;

use source2rust_abi::RSColor;

use crate::ApiError;
use crate::host::{keyvalues_api, with_c_str};

pub struct KeyValues {
    handle: u64,
    destroy: unsafe extern "C" fn(u64),
    _local: PhantomData<Rc<()>>,
}

pub struct KeyValuesRef<'a> {
    handle: u64,
    _borrow: PhantomData<&'a mut KeyValues>,
    _local: PhantomData<Rc<()>>,
}

impl KeyValues {
    pub fn new(name: &str) -> Result<Self, ApiError> {
        let api = keyvalues_api()?;
        let destroy = api.kv_destroy.ok_or(ApiError::FunctionNotAvailable)?;
        let create = api.kv_create.ok_or(ApiError::FunctionNotAvailable)?;
        let handle = with_c_str(name, |name| Ok(unsafe { create(name.as_ptr()) }))?;
        Self::from_owned(handle, destroy)
    }

    fn from_owned(handle: u64, destroy: unsafe extern "C" fn(u64)) -> Result<Self, ApiError> {
        if handle == 0 {
            return Err(ApiError::KeyValuesOperationFailed);
        }

        Ok(Self {
            handle,
            destroy,
            _local: PhantomData,
        })
    }
}

impl Drop for KeyValues {
    fn drop(&mut self) {
        unsafe { (self.destroy)(self.handle) };
    }
}

impl<'a> KeyValuesRef<'a> {
    fn from_borrowed(handle: u64) -> Option<Self> {
        (handle != 0).then_some(Self {
            handle,
            _borrow: PhantomData,
            _local: PhantomData,
        })
    }

    pub fn next_key(self) -> Result<Option<Self>, ApiError> {
        let function = keyvalues_api()?.kv_get_next_key.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(Self::from_borrowed(unsafe { function(self.handle) }))
    }
}

macro_rules! value_methods {
    ($(#[$attr:meta])* $get:ident, $set:ident, $get_slot:ident, $set_slot:ident, $ty:ty) => {
        $(#[$attr])*
        pub fn $get(&self, key: &str, default: $ty) -> Result<$ty, ApiError> {
            let function = keyvalues_api()?.$get_slot.ok_or(ApiError::FunctionNotAvailable)?;
            with_c_str(key, |key| Ok(unsafe { function(self.handle, key.as_ptr(), default) }))
        }

        $(#[$attr])*
        pub fn $set(&mut self, key: &str, value: $ty) -> Result<(), ApiError> {
            let function = keyvalues_api()?.$set_slot.ok_or(ApiError::FunctionNotAvailable)?;

            with_c_str(key, |key| {
                unsafe { function(self.handle, key.as_ptr(), value) };
                Ok(())
            })
        }
    };
}

macro_rules! node_methods {
    () => {
        pub fn make_copy(&self) -> Result<KeyValues, ApiError> {
            let api = keyvalues_api()?;
            let destroy = api.kv_destroy.ok_or(ApiError::FunctionNotAvailable)?;
            let function = api.kv_make_copy.ok_or(ApiError::FunctionNotAvailable)?;
            KeyValues::from_owned(unsafe { function(self.handle) }, destroy)
        }

        pub fn clear(&mut self) -> Result<(), ApiError> {
            let function = keyvalues_api()?.kv_clear.ok_or(ApiError::FunctionNotAvailable)?;
            unsafe { function(self.handle) };
            Ok(())
        }

        pub fn name(&self) -> Result<String, ApiError> {
            let function = keyvalues_api()?.kv_get_name.ok_or(ApiError::FunctionNotAvailable)?;
            let pointer = unsafe { function(self.handle) };

            if pointer.is_null() {
                return Err(ApiError::KeyValuesOperationFailed);
            }

            Ok(unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned())
        }

        pub fn set_name(&mut self, name: &str) -> Result<(), ApiError> {
            let function = keyvalues_api()?.kv_set_name.ok_or(ApiError::FunctionNotAvailable)?;

            with_c_str(name, |name| {
                unsafe { function(self.handle, name.as_ptr()) };
                Ok(())
            })
        }

        pub fn find_key(&mut self, name: &str) -> Result<Option<KeyValuesRef<'_>>, ApiError> {
            let function = keyvalues_api()?.kv_find_key.ok_or(ApiError::FunctionNotAvailable)?;
            let handle = with_c_str(name, |name| Ok(unsafe { function(self.handle, name.as_ptr()) }))?;
            Ok(KeyValuesRef::from_borrowed(handle))
        }

        pub fn find_or_create_key(&mut self, name: &str) -> Result<KeyValuesRef<'_>, ApiError> {
            let function = keyvalues_api()?.kv_find_or_create_key.ok_or(ApiError::FunctionNotAvailable)?;
            let handle = with_c_str(name, |name| Ok(unsafe { function(self.handle, name.as_ptr()) }))?;
            KeyValuesRef::from_borrowed(handle).ok_or(ApiError::KeyValuesOperationFailed)
        }

        pub fn create_key(&mut self, name: &str) -> Result<KeyValuesRef<'_>, ApiError> {
            let function = keyvalues_api()?.kv_create_key.ok_or(ApiError::FunctionNotAvailable)?;
            let handle = with_c_str(name, |name| Ok(unsafe { function(self.handle, name.as_ptr()) }))?;
            KeyValuesRef::from_borrowed(handle).ok_or(ApiError::KeyValuesOperationFailed)
        }

        pub fn create_new_key(&mut self) -> Result<KeyValuesRef<'_>, ApiError> {
            let function = keyvalues_api()?.kv_create_new_key.ok_or(ApiError::FunctionNotAvailable)?;
            KeyValuesRef::from_borrowed(unsafe { function(self.handle) }).ok_or(ApiError::KeyValuesOperationFailed)
        }

        pub fn add_sub_key(&mut self, key: KeyValues) -> Result<(), ApiError> {
            let function = keyvalues_api()?.kv_add_sub_key.ok_or(ApiError::FunctionNotAvailable)?;
            unsafe { function(self.handle, key.handle) };
            std::mem::forget(key);
            Ok(())
        }

        pub fn first_sub_key(&mut self) -> Result<Option<KeyValuesRef<'_>>, ApiError> {
            let function = keyvalues_api()?.kv_get_first_sub_key.ok_or(ApiError::FunctionNotAvailable)?;
            Ok(KeyValuesRef::from_borrowed(unsafe { function(self.handle) }))
        }

        pub fn is_empty(&self, key: &str) -> Result<bool, ApiError> {
            let function = keyvalues_api()?.kv_is_empty.ok_or(ApiError::FunctionNotAvailable)?;
            with_c_str(key, |key| Ok(unsafe { function(self.handle, key.as_ptr()) }))
        }

        value_methods!(get_int, set_int, kv_get_int, kv_set_int, i32);
        value_methods!(get_float, set_float, kv_get_float, kv_set_float, f32);
        value_methods!(get_bool, set_bool, kv_get_bool, kv_set_bool, bool);
        value_methods!(get_color, set_color, kv_get_color, kv_set_color, RSColor);
        value_methods!(
            #[expect(
                clippy::not_unsafe_ptr_arg_deref,
                reason = "KeyValues stores pointer values without dereferencing them"
            )]
            get_ptr,
            set_ptr,
            kv_get_ptr,
            kv_set_ptr,
            *mut c_void
        );

        pub fn get_string(&self, key: &str, default: &str) -> Result<String, ApiError> {
            let function = keyvalues_api()?.kv_get_string.ok_or(ApiError::FunctionNotAvailable)?;

            with_c_str(key, |key| {
                with_c_str(default, |default| {
                    let pointer = unsafe { function(self.handle, key.as_ptr(), default.as_ptr()) };

                    if pointer.is_null() {
                        return Err(ApiError::KeyValuesOperationFailed);
                    }

                    Ok(unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned())
                })
            })
        }

        pub fn set_string(&mut self, key: &str, value: &str) -> Result<(), ApiError> {
            let function = keyvalues_api()?.kv_set_string.ok_or(ApiError::FunctionNotAvailable)?;

            with_c_str(key, |key| {
                with_c_str(value, |value| {
                    unsafe { function(self.handle, key.as_ptr(), value.as_ptr()) };
                    Ok(())
                })
            })
        }
    };
}

impl KeyValues {
    node_methods!();
}

impl KeyValuesRef<'_> {
    node_methods!();
}
