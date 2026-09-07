use std::panic::{AssertUnwindSafe, catch_unwind};

pub fn catch_or_default<T: Default>(context: &str, operation: impl FnOnce() -> T) -> T {
    match catch_unwind(AssertUnwindSafe(operation)) {
        Ok(value) => value,
        Err(payload) => {
            let message = payload
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
                .unwrap_or("unknown panic");
            let _ = source2rust_host::log(
                source2rust_abi::LOG_ERROR,
                &format!("panic caught at the Rust FFI boundary: {context}: {message}"),
            );
            T::default()
        }
    }
}

pub fn catch_or_ignore(context: &str, operation: impl FnOnce()) {
    catch_or_default(context, operation);
}
