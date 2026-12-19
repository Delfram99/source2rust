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
//! [`OwnedUserMessage::new`] and hooks accept exact short names (`VoteFailed`) or enum
//! names (`CS_UM_VoteFailed`). Short names prefer base messages. Only messages
//! registered on the running server can be created.
//! To create a message of the same kind as a received one, use
//! [`OwnedUserMessage::from_id`] with [`UserMessage::id`].
//!
//! Use `EBaseUserMessages` for base messages or `ECstrike15UserMessages` for CS-specific messages.
//! Both hook macros accept a name (`&str`), a generated constant or an integer ID.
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
//! In [`on_load`](crate#register-handlers-in-on_load), use [`register_user_message!`](crate::register_user_message!)
//! with a plain function. The default mode is `post`.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! fn observe(message: UserMessage<'_>) {
//!     info!("Message {}: recipients {:#x}", message.name(), message.recipients());
//! }
//!
//! // Inside on_load
//! register_user_message!("TextMsg", observe);
//! ```
//!
//! The hook stays active until plugin unload or [`UserMessageHook::unregister`].
//!
//! # Direct sends to one client
//!
//! Use `direct` to intercept game-thread calls to a client's `SendNetMessage`, including signon
//! and SourceTV viewers. `pre` and `post` observe game event system dispatch instead.
//! The receiving connection is available before a player controller exists:
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[user_message_handler(NET_Messages::net_SignonState, direct)]
//! fn observe_signon(message: UserMessage<'_>) {
//!     if let Some(client) = message.direct_recipient() {
//!         info!("Slot {} entered signon state {}", client.slot, message.get_i32("signon_state"));
//!     }
//! }
//! ```
//!
//! A direct hook can change fields for this send or block it with `Handled` or
//! `Stop`. Reading leaves the original message in place. The first field edit
//! creates a private copy shared by the remaining direct handlers for that send.
//! Use `direct_recipient()` for the destination. Recipient masks apply to game
//! event dispatch. The earlier connection reply is outside both protobuf paths.
//!
//! # Incoming network messages
//!
//! `incoming` filters client-to-server protobufs before the engine processes them.
//! This includes [`CLC_Messages::clc_Move`], whose `data` field contains encoded
//! movement commands. It is a network message, not an outgoing user message.
//! The same field accessors support scalar, bytes, nested and repeated fields.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[user_message_handler(CLC_Messages::clc_Move, incoming)]
//! fn movement(message: UserMessage<'_>) -> Action {
//!     let sender = message.sender_slot().expect("incoming message");
//!     let bytes = message.get_bytes("data");
//!     // A replacement must contain valid movement encoding for the game.
//!     message.set_bytes("data", &bytes);
//!     info!("Received {} movement bytes from slot {sender}", bytes.len());
//!     Action::Changed
//! }
//! ```
//!
//! Incoming hooks run before processing, with no Post phase. `Handled` blocks
//! processing while allowing the remaining handlers; `Stop` also stops handlers.
//! Edits are immediate and visible to subsequent handlers. Missing required protobuf
//! fields block processing. Payload validity remains the plugin's responsibility.
//! Recipient and reliability operations apply only to outgoing messages and raise
//! an error in incoming hooks. A sender slot may not yet have a player controller.
//! Bots do not send network movement packets. Hooks are removed on plugin unload;
//! the engine filter is detached when a client disconnects.

pub use crate::schema::enums::{CLC_Messages, EBaseUserMessages, ECstrike15UserMessages, NET_Messages};
pub use source2rust_sdk::user_messages::*;

#[doc(hidden)]
pub enum MessageName {}

impl HookMessageId<MessageName> for &str {
    fn resolve(self) -> impl TryInto<i32> {
        message_id(self)
    }
}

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

impl TryFrom<CLC_Messages> for i32 {
    type Error = core::num::TryFromIntError;

    fn try_from(message: CLC_Messages) -> Result<Self, Self::Error> {
        message.0.try_into()
    }
}

impl TryFrom<NET_Messages> for i32 {
    type Error = core::num::TryFromIntError;

    fn try_from(message: NET_Messages) -> Result<Self, Self::Error> {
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
        (&crate::schema::generated::enums::CLC_Messages::ENUM, "clc_"),
        (&crate::schema::generated::enums::NET_Messages::ENUM, "net_"),
    ];

    for (schema, prefix) in enums {
        if let Some(item) = schema
            .items
            .iter()
            .find(|item| item.name == name || item.name.strip_prefix(prefix) == Some(name))
            .filter(|item| item.name != "UM_MAX_BASE")
        {
            return i32::try_from(item.value).expect("user message ID exceeds the ABI range");
        }
    }

    panic!("unknown user message '{name}'");
}
