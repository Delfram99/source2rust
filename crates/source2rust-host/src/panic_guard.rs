//! Contain unwinding Rust panics at plugin callback boundaries.

use std::panic::{AssertUnwindSafe, catch_unwind};

/// Logs an unwinding panic at a plugin boundary and returns the default value.
pub fn catch_or_default<T: Default>(context: &str, operation: impl FnOnce() -> T) -> T {
    match catch_unwind(AssertUnwindSafe(operation)) {
        Ok(value) => value,
        Err(payload) => {
            let message = crate::panic_message(payload.as_ref());
            let _ = crate::log(
                source2rust_abi::LOG_ERROR,
                &format!("panic caught at the Rust FFI boundary: {context}: {message}"),
            );

            T::default()
        }
    }
}

/// Runs a callback and logs any unwinding panic at the plugin boundary.
pub fn catch_or_ignore(context: &str, operation: impl FnOnce()) {
    catch_or_default(context, operation);
}
