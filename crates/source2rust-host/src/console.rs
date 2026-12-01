use crate::ApiError;
use crate::host::{console_api, with_c_str};

const MAX_TEXT_BYTES: usize = 255;

/// Borrows a bounded prefix of a prepared TextMsg without splitting a UTF-8 character.
/// Call after formatting and color conversion. Oversized messages emit a warning.
pub fn truncate_text(message: &str) -> &str {
    if message.len() <= MAX_TEXT_BYTES {
        return message;
    }

    let end = message.floor_char_boundary(MAX_TEXT_BYTES);
    let _ = crate::host::log(
        source2rust_abi::LOG_WARN,
        &format!(
            "Console TextMsg truncated from {} to {end} UTF-8 bytes (budget: {MAX_TEXT_BYTES}). Shorten the message or send it in separate messages.",
            message.len(),
        ),
    );
    &message[..end]
}

pub fn print_to_server(message: &str) -> Result<(), ApiError> {
    let function = console_api()?.print_to_server.ok_or(ApiError::FunctionNotAvailable)?;

    with_c_str(message, |message| {
        unsafe { function(message.as_ptr()) };
        Ok(())
    })
}

pub fn print_to_client(slot: i32, destination: i32, message: &str) -> Result<(), ApiError> {
    let function = console_api()?.print_to_client.ok_or(ApiError::FunctionNotAvailable)?;
    let message = truncate_text(message);
    with_c_str(message, |message| {
        unsafe { function(slot, destination, message.as_ptr()) };
        Ok(())
    })
}

pub fn print_to_all_clients(destination: i32, message: &str) -> Result<(), ApiError> {
    let function = console_api()?.print_to_all_clients.ok_or(ApiError::FunctionNotAvailable)?;
    let message = truncate_text(message);
    with_c_str(message, |message| {
        unsafe { function(destination, message.as_ptr()) };
        Ok(())
    })
}

pub fn print_center_html(slot: i32, message: &str, duration: i32) -> Result<(), ApiError> {
    with_c_str(message, |message| print_center_html_cstr(slot, message, duration))
}

/// Sends an already encoded message without allocating or copying its text at the ABI boundary.
pub fn print_center_html_cstr(slot: i32, message: &std::ffi::CStr, duration: i32) -> Result<(), ApiError> {
    let function = console_api()?.print_center_html.ok_or(ApiError::FunctionNotAvailable)?;
    unsafe { function(slot, message.as_ptr(), duration) };
    Ok(())
}

/// Displays HTML to all clients. Duration is in seconds.
pub fn print_center_html_all(message: &str, duration: i32) -> Result<(), ApiError> {
    let function = console_api()?.print_center_html_all.ok_or(ApiError::FunctionNotAvailable)?;

    with_c_str(message, |message| {
        unsafe { function(message.as_ptr(), duration) };
        Ok(())
    })
}

/// Enables the server-wide HTML flicker workaround until framework unload.
/// It modifies the game restart flag outside warmup and completed rounds.
pub fn enable_html_hud_fix() -> Result<(), ApiError> {
    let function = console_api()?.enable_html_hud_fix.ok_or(ApiError::FunctionNotAvailable)?;
    unsafe { function() };
    Ok(())
}
