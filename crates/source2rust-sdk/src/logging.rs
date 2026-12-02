//! Persistent server and plugin logs. Use [`crate::info!`], [`crate::warn!`] and
//! [`crate::error!`] for the configured server journals. Use a named log for
//! plugin-specific records that operators need to read separately.

use crate::ApiError;

/// Logs an action after giving `OnLogAction` listeners a chance to handle it.
///
/// Client and target use SourceMod's one-based client indices (CS2 slot + 1).
/// Use client `0` for the server and `-1` for a client or target that does not apply.
/// `Ok(())` means that the action was dispatched. A listener can suppress the
/// write, and listeners still receive actions when journal writes are disabled.
///
/// # Errors
///
/// Returns an error if the game-thread host API is unavailable or the message contains a NUL byte.
pub use source2rust_host::log_action;

/// Appends a timestamped message on the game thread, tagged with the plugin's path relative to `plugins/`.
///
/// Paths use forward slashes and are relative to this plugin's log directory.
/// For example, `plugins/shop.so` writes under `addons/source2rust/logs/shop/`.
/// The directory mirrors the installed library path with its final extension removed.
/// Missing directories are created on demand. With logging disabled, a valid call returns
/// `Ok(())` without creating or changing a file.
///
/// # Errors
///
/// Returns an error if the game-thread host API is unavailable, either string contains
/// a NUL byte, or the host rejects the path or cannot write the file.
///
/// ```no_run
/// use source2rust_sdk::logging;
///
/// logging::log_to_file("purchases.log", "Sold one item")?;
/// # Ok::<(), source2rust_sdk::ApiError>(())
/// ```
pub fn log_to_file(path: &str, message: &str) -> Result<(), ApiError> {
    source2rust_host::write_log_file(path, message, true)
}

/// Appends a timestamped message without the plugin tag.
/// Uses the same path rules and returns the same errors as [`log_to_file`].
pub fn log_to_file_ex(path: &str, message: &str) -> Result<(), ApiError> {
    source2rust_host::write_log_file(path, message, false)
}
