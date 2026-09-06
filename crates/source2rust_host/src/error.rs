use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiError {
    NotInitialized,
    FunctionNotAvailable,
    InvalidString,
    SchemaAccessFailed,
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotInitialized => "host API is not initialized on this thread",
            Self::FunctionNotAvailable => "host function is not available",
            Self::InvalidString => "class or field name is empty or contains a null byte",
            Self::SchemaAccessFailed => "native schema access failed",
        })
    }
}

impl std::error::Error for ApiError {}
