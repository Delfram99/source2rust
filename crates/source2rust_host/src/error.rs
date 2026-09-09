use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApiError {
    NotInitialized,
    FunctionNotAvailable,
    InvalidString,
    InvalidPlayer,
    SchemaAccessFailed,
    ListenerRegistrationFailed,
    EventOperationFailed,
    CommandOperationFailed,
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotInitialized => "host API is not initialized on this thread",
            Self::FunctionNotAvailable => "host function is not available",
            Self::InvalidString => "invalid string argument",
            Self::InvalidPlayer => "player controller is no longer valid",
            Self::SchemaAccessFailed => "native schema access failed",
            Self::EventOperationFailed => "event operation failed",
            Self::CommandOperationFailed => "command operation failed",
            Self::ListenerRegistrationFailed => "listener registration failed",
        })
    }
}

impl std::error::Error for ApiError {}
