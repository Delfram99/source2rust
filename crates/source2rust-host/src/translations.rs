use crate::{ApiError, host};

pub fn with_translation<T>(catalog: &str, language: &str, key: &str, read: impl FnOnce(Option<&str>) -> T) -> Result<T, ApiError> {
    let function = host::translation_api()?.find.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(catalog, |catalog| {
        host::with_c_str(language, |language| {
            host::with_c_str(key, |key| {
                let text = unsafe { function(catalog.as_ptr(), language.as_ptr(), key.as_ptr()) };
                Ok(if text.is_null() {
                    read(None)
                } else {
                    read(Some(&unsafe { host::string_from_c_ptr(text) }))
                })
            })
        })
    })
}

pub fn with_player_translation<T>(catalog: &str, slot: i32, key: &str, read: impl FnOnce(Option<&str>) -> T) -> Result<T, ApiError> {
    let function = host::translation_api()?.find_for_player.ok_or(ApiError::FunctionNotAvailable)?;

    host::with_c_str(catalog, |catalog| {
        host::with_c_str(key, |key| {
            let text = unsafe { function(catalog.as_ptr(), slot, key.as_ptr()) };
            Ok(if text.is_null() {
                read(None)
            } else {
                read(Some(&unsafe { host::string_from_c_ptr(text) }))
            })
        })
    })
}
