//! CS2 protobuf user messages: sending, interception and field reflection.
//!
//! # Choose a message and its fields
//!
//! [`EBaseUserMessages`] lists base message IDs; [`ECstrike15UserMessages`] lists
//! CS2-specific IDs. Open either type to browse its associated constants.
//! These IDs select protobuf messages, not the typed game events in [`crate::events`].
//! Payloads are accessed by field name, with types defined by the game's protobufs.
//! See the [shared field-access reference](source2rust_sdk::user_messages#field-access)
//! for the supported types, nested paths and repeated-field rules.
//!
//! # Send a message
//!
//! New messages are reliable and start with no recipients. Add recipients explicitly.
//! [`OwnedUserMessage::send`] consumes the message; dropping it unsent frees it.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//! let message = OwnedUserMessage::new("TextMsg");
//! message.set_u32("dest", 3);
//! message.add_string("param", "Hello from Source2Rust");
//! message.add_all_recipients();
//! message.send();
//! ```
//!
//! Numeric IDs and generated constants select the same registered message:
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//! let message = OwnedUserMessage::from_id(EBaseUserMessages::UM_TextMsg);
//! assert_eq!(message.type_name(), "CUserMessageTextMsg");
//! message.set_u32("dest", 3);
//! message.add_string("param", "Hello from a numeric message ID");
//! message.add_all_recipients();
//! message.send();
//! ```
//!
//! # Intercept a message
//!
//! Hooks register on plugin load; `Post` is the default. `Pre` hooks may edit or
//! block dispatch. `Handled` blocks sending but continues later Pre handlers;
//! `Stop` also stops those handlers. Setters apply immediately; `Changed` signals
//! an edit. Post hooks observe after dispatch, cannot mutate the message, and
//! cannot confirm that a client received it. Borrowed data is callback-scoped.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[user_message_handler(EBaseUserMessages::UM_TextMsg, pre)]
//! fn on_text(message: UserMessage<'_>) -> Action {
//!     if message.repeated_count("param") > 0 {
//!         message.set_repeated_string("param", 0, "Modified text");
//!         Action::Changed
//!     } else {
//!         Action::Continue
//!     }
//! }
//! ```
//!
//! # Names and manual registration
//!
//! Use `EBaseUserMessages` for base messages or `ECstrike15UserMessages` for CS-specific messages.
//! Both are available in the prelude. Hooks also accept string literals (`"TextMsg"`), integer IDs and constants.
//! String names are resolved once when the hook is registered; no engine lookup is needed.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[user_message_handler("TextMsg")]
//! fn on_text(_message: UserMessage<'_>) {}
//!
//! #[user_message_handler(124, pre)]
//! fn on_text_pre(_message: UserMessage<'_>) {}
//! ```
//!
//! For a conditional hook, use [`crate::register_user_message`] and keep its handle:
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! fn observe(message: UserMessage<'_>) {
//!     info!("Message {}: recipients {:#x}", message.name(), message.recipients());
//! }
//!
//! fn register_temporarily() {
//!     let hook = register_user_message!("TextMsg", post, observe);
//!     // Retain the handle in plugin state if it should remain registered.
//!     hook.unregister();
//! }
//! ```
//!
//! Dropping the handle leaves the hook registered. Plugin unload removes it.
//! Do not also annotate the same handler for automatic registration.

pub use crate::schema::enums::{EBaseUserMessages, ECstrike15UserMessages};
pub use source2rust_sdk::user_messages::*;

impl TryFrom<EBaseUserMessages> for i32 {
    type Error = core::num::TryFromIntError;

    fn try_from(message: EBaseUserMessages) -> Result<Self, Self::Error> {
        message.0.try_into()
    }
}

impl TryFrom<ECstrike15UserMessages> for i32 {
    type Error = core::num::TryFromIntError;

    fn try_from(message: ECstrike15UserMessages) -> Result<Self, Self::Error> {
        message.0.try_into()
    }
}

/// Resolves a generated message name to its numeric ID.
/// Short names prefer base messages. Use `UM_TextMsg` or `CS_UM_TextMsg_CSGOLegacy` to select explicitly.
/// Unknown names panic. No engine interfaces are required.
#[track_caller]
pub fn message_id(name: &str) -> i32 {
    let enums = [
        (&crate::schema::generated::enums::EBaseUserMessages::ENUM, "UM_"),
        (&crate::schema::generated::enums::ECstrike15UserMessages::ENUM, "CS_UM_"),
    ];
    for (schema, prefix) in enums {
        if let Some(item) = schema
            .items
            .iter()
            .find(|item| item.name == name || item.name.strip_prefix(prefix) == Some(name))
        {
            return i32::try_from(item.value).expect("user message ID exceeds the ABI range");
        }
    }
    panic!("unknown user message '{name}'");
}
