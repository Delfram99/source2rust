use std::cell::RefCell;
use std::ffi::{c_char, c_void};
use std::marker::PhantomData;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use source2rust_abi::LOG_ERROR;

use crate::host::{convar_api, string_from_c_ptr, with_c_str};
use crate::{ApiError, expect_api};

fn success(value: bool) -> Result<(), ApiError> {
    value.then_some(()).ok_or(ApiError::ConVarOperationFailed)
}

fn created(handle: u64) -> Result<u64, ApiError> {
    (handle != 0).then_some(handle).ok_or(ApiError::ConVarOperationFailed)
}

pub fn create_bool(name: &str, description: &str, value: bool, flags: u64) -> Result<u64, ApiError> {
    let function = convar_api()?.create_convar_bool.ok_or(ApiError::FunctionNotAvailable)?;

    with_c_str(name, |name| {
        with_c_str(description, |description| {
            created(unsafe { function(name.as_ptr(), description.as_ptr(), value, flags) })
        })
    })
}

macro_rules! create_number {
    ($name:ident, $field:ident, $type:ty) => {
        pub fn $name(
            name: &str,
            description: &str,
            value: $type,
            flags: u64,
            min: Option<$type>,
            max: Option<$type>,
        ) -> Result<u64, ApiError> {
            let function = convar_api()?.$field.ok_or(ApiError::FunctionNotAvailable)?;

            with_c_str(name, |name| {
                with_c_str(description, |description| {
                    created(unsafe {
                        function(
                            name.as_ptr(),
                            description.as_ptr(),
                            value,
                            flags,
                            min.as_ref().map_or(std::ptr::null(), |value| value),
                            max.as_ref().map_or(std::ptr::null(), |value| value),
                        )
                    })
                })
            })
        }
    };
}

create_number!(create_i32, create_convar_i32, i32);
create_number!(create_f32, create_convar_f32, f32);

pub fn create_string(name: &str, description: &str, value: &str, flags: u64) -> Result<u64, ApiError> {
    let function = convar_api()?.create_convar_string.ok_or(ApiError::FunctionNotAvailable)?;

    with_c_str(name, |name| {
        with_c_str(description, |description| {
            with_c_str(value, |value| {
                created(unsafe { function(name.as_ptr(), description.as_ptr(), value.as_ptr(), flags) })
            })
        })
    })
}

pub fn find(name: &str) -> Result<Option<u64>, ApiError> {
    let function = convar_api()?.find_convar.ok_or(ApiError::FunctionNotAvailable)?;

    with_c_str(name, |name| {
        let handle = unsafe { function(name.as_ptr()) };
        Ok((handle != 0).then_some(handle))
    })
}

pub fn get_name(handle: u64) -> Result<String, ApiError> {
    let function = convar_api()?.get_convar_name.ok_or(ApiError::FunctionNotAvailable)?;
    let pointer = unsafe { function(handle) };

    if pointer.is_null() {
        return Err(ApiError::ConVarOperationFailed);
    }

    Ok(unsafe { string_from_c_ptr(pointer) }.into_owned())
}

pub fn get_type(handle: u64) -> Result<i32, ApiError> {
    let function = convar_api()?.get_convar_type.ok_or(ApiError::FunctionNotAvailable)?;
    let mut value = -1;
    success(unsafe { function(handle, &mut value) })?;
    Ok(value)
}

pub fn create_vector(name: &str, description: &str, value: [f32; 3], flags: u64) -> Result<u64, ApiError> {
    let function = convar_api()?.create_convar_vector.ok_or(ApiError::FunctionNotAvailable)?;

    with_c_str(name, |name| {
        with_c_str(description, |description| {
            created(unsafe { function(name.as_ptr(), description.as_ptr(), value.as_ptr(), flags) })
        })
    })
}

pub fn get_vector(handle: u64) -> Result<[f32; 3], ApiError> {
    let function = convar_api()?.get_convar_vector.ok_or(ApiError::FunctionNotAvailable)?;
    let mut value = [0.0; 3];
    success(unsafe { function(handle, value.as_mut_ptr()) })?;
    Ok(value)
}

pub fn set_vector(handle: u64, value: [f32; 3]) -> Result<(), ApiError> {
    let function = convar_api()?.set_convar_vector.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(handle, value.as_ptr()) })
}

macro_rules! accessors {
    ($get:ident, $get_field:ident, $set:ident, $set_field:ident, $type:ty) => {
        pub fn $get(handle: u64) -> Result<$type, ApiError> {
            let function = convar_api()?.$get_field.ok_or(ApiError::FunctionNotAvailable)?;
            let mut value = <$type>::default();
            success(unsafe { function(handle, &mut value) })?;
            Ok(value)
        }

        pub fn $set(handle: u64, value: $type) -> Result<(), ApiError> {
            let function = convar_api()?.$set_field.ok_or(ApiError::FunctionNotAvailable)?;
            success(unsafe { function(handle, value) })
        }
    };
}

accessors!(get_bool, get_convar_bool, set_bool, set_convar_bool, bool);
accessors!(get_i32, get_convar_i32, set_i32, set_convar_i32, i32);
accessors!(get_f32, get_convar_f32, set_f32, set_convar_f32, f32);
accessors!(get_flags, get_convar_flags, set_flags, set_convar_flags, u64);

pub fn get_string(handle: u64) -> Result<String, ApiError> {
    let function = convar_api()?.get_convar_string.ok_or(ApiError::FunctionNotAvailable)?;
    let pointer = unsafe { function(handle) };

    if pointer.is_null() {
        return Err(ApiError::ConVarOperationFailed);
    }

    Ok(unsafe { string_from_c_ptr(pointer) }.into_owned())
}

pub fn set_string(handle: u64, value: &str) -> Result<(), ApiError> {
    let function = convar_api()?.set_convar_string.ok_or(ApiError::FunctionNotAvailable)?;
    with_c_str(value, |value| success(unsafe { function(handle, value.as_ptr()) }))
}

pub fn value_ptr(handle: u64) -> Result<*mut c_void, ApiError> {
    let function = convar_api()?.convar_get_value_ptr.ok_or(ApiError::FunctionNotAvailable)?;
    let pointer = unsafe { function(handle) };
    (!pointer.is_null()).then_some(pointer).ok_or(ApiError::ConVarOperationFailed)
}

pub fn get_client_value(slot: i32, name: &str) -> Result<Option<String>, ApiError> {
    let function = convar_api()?.get_client_convar_value.ok_or(ApiError::FunctionNotAvailable)?;

    with_c_str(name, |name| {
        let pointer = unsafe { function(slot, name.as_ptr()) };
        Ok((!pointer.is_null()).then(|| unsafe { string_from_c_ptr(pointer) }.into_owned()))
    })
}

pub fn replicate_to_client(slot: i32, name: &str, value: &str) -> Result<(), ApiError> {
    let function = convar_api()?.replicate_convar_to_client.ok_or(ApiError::FunctionNotAvailable)?;

    with_c_str(name, |name| {
        with_c_str(value, |value| success(unsafe { function(slot, name.as_ptr(), value.as_ptr()) }))
    })
}

pub fn send_multiple_values(slot: i32, values: &[(&str, &str)]) -> Result<(), ApiError> {
    if values.is_empty() {
        return Ok(());
    }

    let function = convar_api()?.send_multiple_convar_values.ok_or(ApiError::FunctionNotAvailable)?;
    let count = u32::try_from(values.len()).map_err(|_| ApiError::ConVarOperationFailed)?;
    let size = values.iter().try_fold(0usize, |size, (name, value)| {
        if name.as_bytes().contains(&0) || value.as_bytes().contains(&0) {
            return Err(ApiError::InvalidString);
        }

        size.checked_add(name.len())
            .and_then(|size| size.checked_add(value.len()))
            .and_then(|size| size.checked_add(2))
            .ok_or(ApiError::ConVarOperationFailed)
    })?;

    let mut strings = Vec::with_capacity(size);
    for (name, value) in values {
        strings.extend_from_slice(name.as_bytes());
        strings.push(0);
        strings.extend_from_slice(value.as_bytes());
        strings.push(0);
    }

    let mut names = Vec::with_capacity(values.len());
    let mut pointers = Vec::with_capacity(values.len());
    let mut offset = 0;
    for (name, value) in values {
        names.push(strings.as_ptr().wrapping_add(offset).cast());
        offset += name.len() + 1;
        pointers.push(strings.as_ptr().wrapping_add(offset).cast());
        offset += value.len() + 1;
    }

    success(unsafe { function(slot, names.as_ptr(), pointers.as_ptr(), count) })
}

/// Dropping this handle keeps the subscription active until plugin unload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConVarHook {
    id: usize,
    _local: PhantomData<Rc<()>>,
}

impl ConVarHook {
    #[track_caller]
    pub fn unhook(self) -> bool {
        let api = expect_api(convar_api(), "convar.unhook");
        let function = expect_api(api.unhook_convar_change.ok_or(ApiError::FunctionNotAvailable), "convar.unhook");
        unsafe { function(self.id) }
    }
}

pub fn hook_change<F>(handle: u64, callback: F) -> Result<ConVarHook, ApiError>
where
    F: FnMut(u64, &str, &str) + 'static,
{
    let function = convar_api()?.hook_convar_change.ok_or(ApiError::FunctionNotAvailable)?;
    let data = Box::into_raw(Box::new(RefCell::new(callback))).cast();
    let id = unsafe { function(handle, on_change::<F>, data, release::<RefCell<F>>) };

    if id == 0 {
        unsafe { release::<RefCell<F>>(data) };
        return Err(ApiError::ConVarOperationFailed);
    }

    Ok(ConVarHook { id, _local: PhantomData })
}

pub fn query_client_value<F>(slot: i32, name: &str, callback: F) -> Result<(), ApiError>
where
    F: FnOnce(i32, i32, &str, &str) + 'static,
{
    let function = convar_api()?.query_client_convar_value.ok_or(ApiError::FunctionNotAvailable)?;

    with_c_str(name, |name| {
        let data = Box::into_raw(Box::new(Some(callback))).cast();
        if !unsafe { function(slot, name.as_ptr(), on_query::<F>, data, release::<Option<F>>) } {
            unsafe { release::<Option<F>>(data) };
            return Err(ApiError::ConVarOperationFailed);
        }

        Ok(())
    })
}

fn catch_callback(call: impl FnOnce()) {
    if let Err(payload) = catch_unwind(AssertUnwindSafe(call)) {
        let message = crate::panic_message(payload.as_ref());
        let _ = crate::log(LOG_ERROR, &format!("ConVar callback panicked: {message}"));
    }
}

unsafe extern "C" fn on_change<F: FnMut(u64, &str, &str)>(handle: u64, old: *const c_char, new: *const c_char, data: *mut c_void) {
    catch_callback(|| {
        let callback = unsafe { &*data.cast::<RefCell<F>>() };
        let old = unsafe { string_from_c_ptr(old) };
        let new = unsafe { string_from_c_ptr(new) };
        (callback.borrow_mut())(handle, &old, &new);
    });
}

unsafe extern "C" fn on_query<F: FnOnce(i32, i32, &str, &str)>(
    slot: i32,
    status: i32,
    name: *const c_char,
    value: *const c_char,
    data: *mut c_void,
) {
    catch_callback(|| {
        let callback = unsafe { &mut *data.cast::<Option<F>>() }.take();
        if let Some(callback) = callback {
            let name = unsafe { string_from_c_ptr(name) };
            let value = unsafe { string_from_c_ptr(value) };
            callback(slot, status, &name, &value);
        }
    });
}

unsafe extern "C" fn release<F>(data: *mut c_void) {
    catch_callback(|| unsafe { drop(Box::from_raw(data.cast::<F>())) });
}

/// # Safety
/// The plugin's callbacks must not be executing and its library must still be loaded.
pub unsafe fn clear_plugin(owner: usize) {
    if let Ok(api) = convar_api()
        && let Some(function) = api.clear_plugin
    {
        unsafe { function(owner) };
    }
}
