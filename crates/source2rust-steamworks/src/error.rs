use source2rust_sys::CallError;
use std::fmt;

/// A Steamworks operation could not be completed.
#[derive(Debug)]
pub enum Error {
    Native(CallError),
    ServiceUnavailable,
    RegistrationRejected,
    InvalidInstallPath,
}

impl From<CallError> for Error {
    fn from(error: CallError) -> Self {
        Self::Native(error)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Native(error) => error.fmt(out),
            Self::ServiceUnavailable => out.write_str("Steam game-server interface unavailable"),
            Self::RegistrationRejected => out.write_str("Steam callback registration rejected"),
            Self::InvalidInstallPath => out.write_str("Steam returned an invalid installation directory"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Native(error) => Some(error),
            _ => None,
        }
    }
}
