//! Protobuf user messages. New messages are reliable and start with no recipients.
//! `send()` consumes the message; dropping it without sending frees it.
//! Pre hooks may edit or block messages. Post hooks observe messages after engine dispatch;
//! this is not an acknowledgement from the client. Post mutations fail.
//! Nested field paths use `origin.x` or `items[0].name`.
//! Hooks use numeric message IDs and can be registered during plugin load.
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
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[user_message_handler(EBaseUserMessages::UM_TextMsg, pre)]
//! fn on_text(message: UserMessage<'_>) -> Action {
//!     message.set_repeated_string("param", 0, "Modified text");
//!     Action::Changed
//! }
//! ```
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
