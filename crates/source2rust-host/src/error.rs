use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApiError {
    NotInitialized,
    AdminOperationFailed,
    FunctionNotAvailable,
    InvalidString,
    InvalidPlayer,
    SchemaAccessFailed,
    ListenerRegistrationFailed,
    EventOperationFailed,
    CommandOperationFailed,
    TimerOperationFailed,
    ConVarOperationFailed,
    EntityOperationFailed,
    UserMessageOperationFailed,
    EngineOperationFailed,
    KeyValuesOperationFailed,
    CustomHudOperationFailed,
    TraceFailed,
    NavAreaUnavailable,
    InterfaceRegistrationFailed,
    InterfaceCallFailed,
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::AdminOperationFailed => "admin operation failed (invalid cache record, player, flags or override type)",
            Self::NotInitialized => "host API is not initialized on this thread",
            Self::FunctionNotAvailable => "host function is not available",
            Self::InvalidString => "invalid string argument",
            Self::InvalidPlayer => "player controller is no longer valid",
            Self::SchemaAccessFailed => "native schema access failed",
            Self::EventOperationFailed => "event operation failed",
            Self::CommandOperationFailed => "command operation failed",
            Self::TimerOperationFailed => "timer operation failed",
            Self::ConVarOperationFailed => "convar operation failed",
            Self::EngineOperationFailed => "engine operation failed",
            Self::KeyValuesOperationFailed => "KeyValues operation failed",
            Self::NavAreaUnavailable => "nav area is unavailable or belongs to a previous map",
            Self::TraceFailed => "trace failed (no active map, invalid entity or geometry)",
            Self::CustomHudOperationFailed => "custom HUD operation failed",
            Self::EntityOperationFailed => "entity operation failed",
            Self::UserMessageOperationFailed => "user message operation failed (message, field, type, index or hook mode)",
            Self::ListenerRegistrationFailed => "listener registration failed",
            Self::InterfaceRegistrationFailed => "plugin interface registration failed",
            Self::InterfaceCallFailed => "plugin interface is unavailable or its callback failed",
        })
    }
}

impl std::error::Error for ApiError {}

#[track_caller]
pub fn expect_api<T>(result: Result<T, ApiError>, context: &str) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{context}: {error}"),
    }
}

pub fn panic_message(payload: &(dyn std::any::Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("unknown panic")
}
