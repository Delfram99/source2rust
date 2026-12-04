//! Search paths tell the engine where to find assets in a group such as `GAME` or `MOD`.
//! Use [`Sdk::search_paths`] on the game thread. The engine shares each group's paths
//! across plugins. Keep track of paths your plugin adds and remove them on unload.
//!
//! ```no_run
//! use source2rust_sys::{NativeAccessError, Sdk};
//! use std::path::Path;
//!
//! fn mounted(sdk: &Sdk, archive: &Path) -> Result<bool, NativeAccessError> {
//!     sdk.search_paths(c"GAME").contains(archive)
//! }
//! ```

use crate::{CallError, NativeAccessError, Sdk, api};
use source2rust_host::ApiError;
use std::ffi::{CStr, CString};
use std::path::Path;

/// Where to insert a path among entries of the same priority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Position {
    Head,
    Tail,
}

/// The engine's search priority for the new entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Priority {
    Default,
    LooseFiles,
    Vpk,
}

/// A view of one search path group in the current engine filesystem.
pub struct SearchPaths<'a> {
    sdk: &'a Sdk,
    group: &'a CStr,
}

impl Sdk {
    /// Selects a search path group, for example `sdk.search_paths(c"GAME")`.
    pub fn search_paths<'a>(&'a self, group: &'a CStr) -> SearchPaths<'a> {
        SearchPaths { sdk: self, group }
    }
}

impl SearchPaths<'_> {
    fn filesystem(&self) -> Result<api::FileSystem<'_>, NativeAccessError> {
        self.sdk.check_session()?;

        // SAFETY: the SDK belongs to the current game thread and host session.
        Ok(unsafe { api::FileSystem::get(self.sdk)? })
    }

    /// Checks the engine's semicolon-separated list, including packed content.
    /// Use the full path the engine reports. A split VPK's base and index names match.
    pub fn contains(&self, path: &Path) -> Result<bool, NativeAccessError> {
        let bytes = path_bytes(path)?;
        if bytes.contains(&0) {
            return Err(ApiError::InvalidString.into());
        }
        let expected = path_key(bytes);

        let filesystem = self.filesystem()?;
        // SAFETY: the growable buffer and group string live through the synchronous query.
        let mut buffer = unsafe { api::BufferString::new_with_bool(self.sdk, true)? };

        // SAFETY: the engine writes only into this live buffer and borrows the group name.
        let found = unsafe {
            filesystem.search_path(
                self.group.as_ptr(),
                api::get_search_path_types::GET_SEARCH_PATH_ALL,
                &mut buffer,
                i32::MAX,
            )?
        };
        if !found {
            return Ok(false);
        }

        // SAFETY: Get returns a NUL-terminated string owned by the live, unmodified buffer.
        let text = unsafe { buffer.get()? };
        if text.is_null() {
            return Err(CallError::NullPointer {
                operation: "buffer_string::get",
            }
            .into());
        }

        // SAFETY: the non-null string remains valid until this buffer is modified or dropped.
        let paths = unsafe { CStr::from_ptr(text) }.to_bytes();
        Ok(paths
            .split(|&byte| byte == b';')
            .any(|entry| !entry.is_empty() && path_key(entry).eq(expected.clone())))
    }

    /// Requests insertion using the engine's merge token for this path and group.
    /// The native call returns no status. Use [`Self::contains`] to confirm insertion.
    pub fn add(&self, path: &Path, position: Position, priority: Priority) -> Result<(), NativeAccessError> {
        let path = native_path(path)?;
        let filesystem = self.filesystem()?;

        let position = match position {
            Position::Head => api::search_path_add::PATH_ADD_TO_HEAD,
            Position::Tail => api::search_path_add::PATH_ADD_TO_TAIL,
        };
        let priority = match priority {
            Priority::Default => api::search_path_priority::DEFAULT,
            Priority::LooseFiles => api::search_path_priority::LOOSE_FILES,
            Priority::Vpk => api::search_path_priority::VPK,
        };

        // SAFETY: the engine copies the path. Both strings and the merge token live through the call.
        unsafe {
            let token = filesystem.merge_token_for_path(path.as_ptr(), self.group.as_ptr())?;
            filesystem.add_search_path(path.as_ptr(), self.group.as_ptr(), position, priority, &token)?;
        }
        Ok(())
    }

    /// Removes this path from the selected group and returns the engine's result.
    pub fn remove(&self, path: &Path) -> Result<bool, NativeAccessError> {
        let path = native_path(path)?;
        let filesystem = self.filesystem()?;

        // SAFETY: both C strings stay alive for this synchronous game-thread call.
        Ok(unsafe { filesystem.remove_search_path(path.as_ptr(), self.group.as_ptr())? })
    }
}

fn native_path(path: &Path) -> Result<CString, ApiError> {
    CString::new(path_bytes(path)?).map_err(|_| ApiError::InvalidString)
}

fn path_bytes(path: &Path) -> Result<&[u8], ApiError> {
    #[cfg(windows)]
    let bytes = path.to_str().ok_or(ApiError::InvalidString)?.as_bytes();
    #[cfg(unix)]
    let bytes = path.as_os_str().as_encoded_bytes();

    if bytes.is_empty() {
        return Err(ApiError::InvalidString);
    }
    Ok(bytes)
}

fn path_key(path: &[u8]) -> impl Iterator<Item = u8> + Clone + '_ {
    // The engine also reports VPK roots as "vpk:/path/to/base.vpk:.\\".
    let mut path = path.strip_prefix(b"vpk:").map_or(path, |vpk| {
        vpk.strip_suffix(b":.\\").or_else(|| vpk.strip_suffix(b":./")).unwrap_or(vpk)
    });

    // On Windows, C: is drive-relative while C:\ is the root of that drive.
    let root_len = if cfg!(windows) && path.get(1) == Some(&b':') && path[0].is_ascii_alphabetic() {
        3
    } else {
        1
    };
    while path.len() > root_len && matches!(path.last(), Some(b'/' | b'\\')) {
        path = &path[..path.len() - 1];
    }

    let index = b"_dir.vpk";
    let (base, suffix) = path.split_at(path.len().saturating_sub(index.len()));
    let is_index = if cfg!(windows) {
        suffix.eq_ignore_ascii_case(index)
    } else {
        suffix == index
    };
    let (stem, extension) = if is_index { (base, &b".vpk"[..]) } else { (path, &[][..]) };

    stem.iter().chain(extension).map(|&byte| match byte {
        b'\\' => b'/',
        _ if cfg!(windows) => byte.to_ascii_lowercase(),
        _ => byte,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vpk_roots_and_split_indices_match_without_conflating_directories() {
        let archive = b"workshop/42/42.vpk";
        assert!(path_key(br"workshop\42\42_dir.vpk").eq(path_key(archive)));
        assert!(path_key(br"vpk:workshop/42/42.vpk:.\").eq(path_key(archive)));
        assert!(!path_key(b"other/42/42.vpk").eq(path_key(archive)));
        assert!(path_key(b"content/").eq(path_key(b"content")));
        assert!(!path_key(b"/").eq(path_key(b"")));
        #[cfg(windows)]
        {
            assert!(path_key(br"C:\").eq(path_key(b"c:/")));
            assert!(!path_key(br"C:\").eq(path_key(b"C:")));
        }
        assert_eq!(path_key(b"CONTENT/42_DIR.VPK").eq(path_key(b"content/42.vpk")), cfg!(windows));
        assert!(!path_key(b"a\xff.vpk").eq(path_key(b"a\xfe.vpk")));
    }
}
