use std::ffi::{CStr, c_char, c_void};
use std::marker::PhantomData;
use std::rc::Rc;

use crate::{ApiError, host, with_c_str};

pub struct GameData {
    handle: u64,
    close: unsafe extern "C" fn(u64),
    _local: PhantomData<Rc<()>>,
}

impl GameData {
    pub fn load(file: &str) -> Result<Self, String> {
        let api = host::gamedata_api().map_err(|error| error.to_string())?;
        let close = api.close.ok_or(ApiError::FunctionNotAvailable).map_err(|error| error.to_string())?;
        let load = api.load.ok_or(ApiError::FunctionNotAvailable).map_err(|error| error.to_string())?;

        let mut error = [0; 1024];
        let handle = with_c_str(file, |file| Ok(unsafe { load(file.as_ptr(), error.as_mut_ptr(), error.len()) }))
            .map_err(|error| error.to_string())?;

        if handle == 0 {
            return Err(error_text(&error));
        }

        Ok(Self {
            handle,
            close,
            _local: PhantomData,
        })
    }

    pub fn offset(&self, name: &str) -> Result<Option<i32>, ApiError> {
        let get = host::gamedata_api()?.get_offset.ok_or(ApiError::FunctionNotAvailable)?;

        with_c_str(name, |name| {
            let mut value = 0;
            Ok(unsafe { get(self.handle, name.as_ptr(), &mut value) }.then_some(value))
        })
    }

    pub fn signature(&self, name: &str) -> Result<Option<String>, ApiError> {
        self.text(name, host::gamedata_api()?.get_signature)
    }

    pub fn library(&self, name: &str) -> Result<Option<String>, ApiError> {
        self.text(name, host::gamedata_api()?.get_library)
    }

    pub fn key_value(&self, name: &str) -> Result<Option<String>, ApiError> {
        self.text(name, host::gamedata_api()?.get_key_value)
    }

    fn text(&self, name: &str, get: Option<unsafe extern "C" fn(u64, *const c_char) -> *const c_char>) -> Result<Option<String>, ApiError> {
        let get = get.ok_or(ApiError::FunctionNotAvailable)?;

        with_c_str(name, |name| {
            let pointer = unsafe { get(self.handle, name.as_ptr()) };
            Ok((!pointer.is_null()).then(|| unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned()))
        })
    }

    pub fn resolve_signature(&self, name: &str) -> Result<*mut c_void, String> {
        let api = host::gamedata_api().map_err(|error| error.to_string())?;
        let resolve = api
            .resolve_signature
            .ok_or(ApiError::FunctionNotAvailable)
            .map_err(|error| error.to_string())?;

        let mut error = [0; 1024];
        let address = with_c_str(name, |name| {
            Ok(unsafe { resolve(self.handle, name.as_ptr(), error.as_mut_ptr(), error.len()) })
        })
        .map_err(|error| error.to_string())?;

        if address.is_null() { Err(error_text(&error)) } else { Ok(address) }
    }
}

impl Drop for GameData {
    fn drop(&mut self) {
        unsafe { (self.close)(self.handle) };
    }
}

fn error_text(buffer: &[c_char]) -> String {
    // Native errors are written into a zero-initialized, NUL-terminated buffer.
    unsafe { CStr::from_ptr(buffer.as_ptr()) }.to_string_lossy().into_owned()
}

/// Releases remaining files before the owning plugin library is unloaded.
pub fn clear_plugin(plugin_id: usize) {
    if let Ok(api) = host::gamedata_api()
        && let Some(clear) = api.clear_plugin
    {
        unsafe { clear(plugin_id) };
    }
}
