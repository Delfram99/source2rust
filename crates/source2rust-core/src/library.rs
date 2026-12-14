use std::error::Error;
use std::path::Path;

use libloading::Library;

/// Opens an installed native module using the host's dependency search rules.
///
/// # Safety
/// The caller must trust the library and its dependencies to run their native
/// initializers and destructors in this process.
pub(crate) unsafe fn open(path: &Path) -> Result<Library, String> {
    #[cfg(windows)]
    let result = {
        use libloading::os::windows::{LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, Library};
        // SAFETY: The caller guarantees that running native initializers is valid.
        unsafe { Library::load_with_flags(path, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS) }
    };
    #[cfg(unix)]
    let result = {
        use libloading::os::unix::{Library, RTLD_LOCAL, RTLD_NOW};
        // SAFETY: The caller guarantees that running native initializers is valid.
        unsafe { Library::open(Some(path), RTLD_NOW | RTLD_LOCAL) }
    };

    result.map(Into::into).map_err(describe_error)
}

pub(crate) fn describe_error(error: libloading::Error) -> String {
    match error.source() {
        Some(cause) => format!("{error}: {cause}"),
        None => error.to_string(),
    }
}
