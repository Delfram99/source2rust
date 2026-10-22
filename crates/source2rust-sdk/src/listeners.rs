//! Game-independent lifecycle, client, resource and transmission listeners.
pub use source2rust_host::events::listeners::{ListenerHandle, ResourceManifest};
pub use source2rust_host::transmit::TransmitInfo;
#[doc(hidden)]
pub type Player = crate::players::Client;
