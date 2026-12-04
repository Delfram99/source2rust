#![doc = include_str!("../README.md")]

#[cfg(not(feature = "cs2"))]
compile_error!("select exactly one game feature; currently supported: cs2");

#[cfg(feature = "cs2")]
include!("client.rs");

#[cfg(feature = "cs2")]
pub mod filesystem;
#[cfg(feature = "cs2")]
pub mod steamworks;

#[cfg(feature = "cs2")]
impl Sdk {
    fn check_session(&self) -> Result<(), source2rust_host::ApiError> {
        if self.epoch == source2rust_host::host_epoch() {
            Ok(())
        } else {
            Err(source2rust_host::ApiError::NotInitialized)
        }
    }
}

#[cfg(all(test, feature = "cs2"))]
mod tests;
