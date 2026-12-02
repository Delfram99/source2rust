use core::fmt;

/// Failure at the Rust/native host boundary. SDK convenience methods may turn these into callback panics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApiError {
    /// The host API is not initialized on this thread, commonly from background engine access.
    NotInitialized,
    /// The native admin cache operation failed.
    AdminOperationFailed,
    /// The host does not expose the requested function.
    FunctionNotAvailable,
    /// A string cannot be passed through the C-string API, for example because it contains NUL.
    InvalidString,
    /// The log path is invalid or the file could not be written.
    LogFileFailed,
    /// The stored player identity no longer resolves to the current controller.
    InvalidPlayer,
    /// A schema object, field, type or collection access could not be validated.
    SchemaAccessFailed,
    /// The host rejected listener registration.
    ListenerRegistrationFailed,
    /// The native game event operation failed.
    EventOperationFailed,
    /// The native command operation failed.
    CommandOperationFailed,
    /// The native timer operation failed.
    TimerOperationFailed,
    /// The native ConVar operation failed.
    ConVarOperationFailed,
    /// The native entity operation failed.
    EntityOperationFailed,
    /// The native protobuf user message operation failed.
    UserMessageOperationFailed,
    /// The native engine operation failed.
    EngineOperationFailed,
    /// The native KeyValues operation failed.
    KeyValuesOperationFailed,
    /// The native custom HUD operation failed.
    CustomHudOperationFailed,
    /// Trace execution failed, for example without an active map or valid geometry.
    TraceFailed,
    /// The area is unavailable or belongs to an earlier map.
    NavAreaUnavailable,
    /// The shared-interface contract could not be registered.
    InterfaceRegistrationFailed,
    /// A shared-interface call failed or its provider is unavailable.
    InterfaceCallFailed,
    /// A native signature, call or hook could not be created or resolved.
    NativeFunctionFailed,
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotInitialized => "host API is not initialized on this thread",
            Self::AdminOperationFailed => "admin operation failed (invalid cache record, player, flags or override type)",
            Self::FunctionNotAvailable => "host function is not available",
            Self::InvalidString => "invalid string argument",
            Self::LogFileFailed => "invalid log path or could not append to the log file",
            Self::InvalidPlayer => "player controller is no longer valid",
            Self::SchemaAccessFailed => "native schema access failed",
            Self::ListenerRegistrationFailed => "listener registration failed",
            Self::EventOperationFailed => "event operation failed",
            Self::CommandOperationFailed => "command operation failed",
            Self::TimerOperationFailed => "timer operation failed",
            Self::ConVarOperationFailed => "convar operation failed",
            Self::EntityOperationFailed => "entity operation failed",
            Self::UserMessageOperationFailed => "user message operation failed (message, field, type, index or hook mode)",
            Self::EngineOperationFailed => "engine operation failed",
            Self::KeyValuesOperationFailed => "KeyValues operation failed",
            Self::CustomHudOperationFailed => "custom HUD operation failed",
            Self::TraceFailed => "trace failed (no active map, invalid entity or geometry)",
            Self::NavAreaUnavailable => "nav area is unavailable or belongs to a previous map",
            Self::InterfaceRegistrationFailed => "plugin interface registration failed",
            Self::InterfaceCallFailed => "plugin interface is unavailable or its callback failed",
            Self::NativeFunctionFailed => "native function operation failed (address, signature, handle or hook)",
        })
    }
}

impl std::error::Error for ApiError {}

/// Unwraps a host result, adding operation context to the panic message on failure.
#[track_caller]
pub fn expect_api<T>(result: Result<T, ApiError>, context: &str) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{context}: {error}"),
    }
}

/// Borrows a readable string from a panic payload, with a fallback for non-string payloads.
pub fn panic_message(payload: &(dyn std::any::Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("unknown panic")
}
