use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApiError {
    NotInitialized,
    FunctionNotAvailable,
    InvalidString,
    SchemaAccessFailed,
    ListenerRegistrationFailed,
    EventOperationFailed,
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotInitialized => "host API is not initialized on this thread",
            Self::FunctionNotAvailable => "host function is not available",
            Self::InvalidString => "invalid string argument",
            Self::SchemaAccessFailed => "native schema access failed",
            Self::EventOperationFailed => "event operation failed",
            Self::ListenerRegistrationFailed => "listener registration failed",
        })
    }
}

impl std::error::Error for ApiError {}
