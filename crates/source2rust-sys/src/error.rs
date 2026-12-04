use core::fmt;

use source2rust_host::ApiError;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectError {
    HostUnavailable,
    ExtensionUnavailable,
    IncompatibleBindings,
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::HostUnavailable => "Source2Rust is not initialized on this thread",
            Self::ExtensionUnavailable => "the SDK extension could not load; check its installation and the server log",
            Self::IncompatibleBindings => "the SDK extension does not provide the required resolver interfaces",
        })
    }
}

impl std::error::Error for ConnectError {}

/// Failure to resolve a compatible operation, or an exception in its native implementation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CallError {
    Unavailable {
        operation: &'static str,
        reason: UnavailableReason,
    },
    NativeException,
    NullPointer {
        operation: &'static str,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnavailableReason {
    MissingOperation,
    IncompatibleAbi,
    MissingService,
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable { operation, reason } => {
                let message = match reason {
                    UnavailableReason::MissingOperation => "not provided by the installed extension",
                    UnavailableReason::IncompatibleAbi => "incompatible native contract; rebuild against the installed SDK",
                    UnavailableReason::MissingService => "required native service is unavailable; check the server log",
                };

                write!(f, "SDK operation {operation}: {message}")
            }
            Self::NativeException => f.write_str("s2sdk call raised a C++ exception"),
            Self::NullPointer { operation } => write!(f, "SDK operation {operation} returned a null pointer"),
        }
    }
}

impl std::error::Error for CallError {}

/// A native SDK operation or its host interface was unavailable or rejected the call.
#[derive(Debug)]
pub enum NativeAccessError {
    Sdk(CallError),
    Host(ApiError),
}

impl From<CallError> for NativeAccessError {
    fn from(error: CallError) -> Self {
        Self::Sdk(error)
    }
}

impl From<ApiError> for NativeAccessError {
    fn from(error: ApiError) -> Self {
        Self::Host(error)
    }
}

impl fmt::Display for NativeAccessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sdk(e) => e.fmt(f),
            Self::Host(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for NativeAccessError {}
