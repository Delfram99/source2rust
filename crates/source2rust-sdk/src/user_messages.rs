//! Protobuf user-message reflection and ownership.
//!
//! Game events announce gameplay information; user messages carry protocol-specific
//! data to clients. Use the game SDK for named message IDs and worked examples with
//! that game's protobuf definitions.
//!
//! # Inspect an existing message
//!
//! ```no_run
//! use source2rust_sdk::user_messages::UserMessage;
//!
//! fn inspect(message: &UserMessage<'_>) {
//!     source2rust_sdk::info!("{} (ID {})", message.name(), message.id());
//!     // Useful for diagnostics, but allocates a full protobuf text dump.
//!     source2rust_sdk::info!("{}", message.debug_string());
//! }
//! ```
//!
//! # Field access
//!
//! Choose a getter/setter matching the protobuf type, not only the Rust value you
//! want. Scalar access, indexed repeated access and append operations are separate.
//! Indices are zero-based. Nested paths can address fields such as `items[0].name`;
//! [`OwnedUserMessage::add_message`] appends a nested repeated message and returns
//! its index. Unknown names, wrong types and invalid indices are errors, not defaults.
//! Field reflection rejects engine schemas with `oneof`, weak fields or maps.
//! [`UserMessage::debug_string`] formats a serialized snapshot. Messages without a
//! bundled protobuf descriptor display numeric field tags.
//! Writes to engine-owned messages are copied back through the engine's protobuf runtime.
//!
//! | Protobuf field | Rust value / method suffix | Example getter |
//! | --- | --- | --- |
//! | `int32`, `sint32`, `sfixed32`, enum | `i32` | [`UserMessage::get_i32`] |
//! | `int64`, `sint64`, `sfixed64` | `i64` | [`UserMessage::get_i64`] |
//! | `uint32`, `fixed32` | `u32` | [`UserMessage::get_u32`] |
//! | `uint64`, `fixed64` | `u64` | [`UserMessage::get_u64`] |
//! | `float`, `double`, `bool` | `f32`, `f64`, `bool` | [`UserMessage::get_f32`] |
//! | `string`, `bytes` | owned `String`, `Vec<u8>` | [`UserMessage::get_string`], [`UserMessage::get_bytes`] |
//! | Message with float `x`, `y` / `x`, `y`, `z` fields | `Vector2D`, `Vector`, `QAngle` | [`UserMessage::get_vec2`], [`UserMessage::get_vec3`], [`UserMessage::get_qangle`] |
//! | Message with int32 `r`, `g`, `b`, `a` fields | `Color` | [`UserMessage::get_color`] |
//!
//! Each typed family provides `get_*`, `set_*`, `get_repeated_*`,
//! `set_repeated_*` and `add_*`. Enum values use the `i32` family; accepted values
//! depend on the message's protobuf definition. Vector/color helpers require the
//! component layout above, not just any nested message of the same size.
//!
//! In `items[0].name`, `[0]` selects a repeated **parent message**. For a repeated
//! leaf field such as `param`, pass the index to `get_repeated_string("param", 0)`;
//! `get_string("param[0]")` is not supported. Check [`UserMessage::repeated_count`]
//! before indexing. [`UserMessage::has_field`] tests value presence, not whether
//! a field name exists in the schema; an unknown name still raises an error.
//!
//! # Sending and hooks
//!
//! [`OwnedUserMessage::new`] creates a native message by name;
//! [`OwnedUserMessage::from_id`] accepts a numeric or game SDK message ID.
//! [`UserMessage::type_name`] and [`OwnedUserMessage::type_name`] copy the full
//! protobuf type name, while `name()` returns the registered network message name.
//! Set fields and recipients, then [`send`](OwnedUserMessage::send) consumes it. An unsent owner frees its
//! message on drop. Recipient mask bit zero is player slot zero; masks select slots,
//! not persistent player identities, so resolve recipients when sending.
//!
//! A borrowed [`UserMessage`] is valid only during its callback. Pre hooks can edit
//! or block dispatch; Post hooks cannot undo delivery. Hook macros accept numeric
//! IDs in the common SDK; game SDKs additionally resolve names and generated IDs.
//! All engine operations require the game thread. SDK wrappers panic on host errors.
//!
//! In a `direct` hook, [`UserMessage::direct_recipient`] identifies the destination
//! connection. Field edits and blocking apply only to that send.
//!
//! `incoming` hooks use the same reflection API for client-to-server protobufs
//! before processing. [`UserMessage::sender_slot`] identifies the sender. Incoming
//! hooks can edit or block a packet; they have no Post phase and no outgoing
//! recipient/reliability metadata. Bytes getters return owned copies, so replacing
//! a field cannot invalidate a previously returned buffer.

mod fields;

use source2rust_host::{expect_api, user_messages as host};

use crate::players::Player;

pub use host::{DirectRecipient, UserMessageHook};

// The game SDK can resolve names without overlapping the numeric ID implementation.
#[doc(hidden)]
pub trait HookMessageId<Kind> {
    fn resolve(self) -> impl TryInto<i32>;
}

impl<T: TryInto<i32>> HookMessageId<i32> for T {
    fn resolve(self) -> impl TryInto<i32> {
        self
    }
}

/// A message borrowed for the duration of a hook callback.
pub struct UserMessage<'a>(host::UserMessage<'a>);

impl<'a> From<host::UserMessage<'a>> for UserMessage<'a> {
    fn from(message: host::UserMessage<'a>) -> Self {
        Self(message)
    }
}

impl UserMessage<'_> {
    /// Returns the destination connection in a `direct` hook, including during signon.
    /// Returns `None` outside a direct hook.
    #[track_caller]
    pub fn direct_recipient(&self) -> Option<DirectRecipient> {
        expect_api(self.0.direct_recipient(), "user_message.direct_recipient")
    }

    /// Returns the sender slot for an incoming hook, or `None` for an outgoing hook.
    /// Resolve a player separately: early connection messages may precede its controller.
    #[track_caller]
    pub fn sender_slot(&self) -> Option<i32> {
        expect_api(self.0.sender_slot(), "user_message.sender_slot")
    }
}

/// An owning native protobuf message, freed on drop unless consumed by `send`.
pub struct OwnedUserMessage(host::OwnedUserMessage);

macro_rules! delivery_methods {
    () => {
        /// Copies the registered message name.
        #[track_caller]
        pub fn name(&self) -> String {
            expect_api(self.native().name(), "user_message.name")
        }

        /// Copies the full protobuf message type name from its descriptor.
        #[track_caller]
        pub fn type_name(&self) -> String {
            expect_api(self.native().type_name(), "user_message.type_name")
        }

        /// Returns the engine protocol message ID.
        #[track_caller]
        pub fn id(&self) -> i32 {
            expect_api(self.native().id(), "user_message.id")
        }

        /// Returns the slot mask for game event dispatch. Bit zero addresses player slot zero.
        /// In a `direct` hook, use [`UserMessage::direct_recipient`].
        #[track_caller]
        pub fn recipients(&self) -> u64 {
            expect_api(self.native().recipients(), "user_message.recipients")
        }

        /// Replaces the recipient slot mask; bit zero selects slot zero.
        #[track_caller]
        pub fn set_recipients(&self, mask: u64) {
            expect_api(self.native().set_recipients(mask), "user_message.set_recipients");
        }

        /// Adds the wrapper's current slot to the mask; ensure its identity is still valid before sending.
        #[track_caller]
        pub fn add_recipient(&self, player: &impl Player) {
            let slot = player.slot();
            assert!((0..64).contains(&slot), "invalid recipient slot");

            self.set_recipients(self.recipients() | (1u64 << slot));
        }

        /// Clears the wrapper's slot from the recipient mask.
        #[track_caller]
        pub fn remove_recipient(&self, player: &impl Player) {
            let slot = player.slot();
            assert!((0..64).contains(&slot), "invalid recipient slot");

            self.set_recipients(self.recipients() & !(1u64 << slot));
        }

        /// Selects all 64 recipient bits; the engine resolves connected recipients at dispatch.
        #[track_caller]
        pub fn add_all_recipients(&self) {
            self.set_recipients(u64::MAX);
        }

        /// Returns whether this send uses reliable delivery, including the message type's default.
        #[track_caller]
        pub fn reliable(&self) -> bool {
            expect_api(self.native().reliable(), "user_message.reliable")
        }

        /// Selects reliable or unreliable delivery for dispatch.
        #[track_caller]
        pub fn set_reliable(&self, value: bool) {
            expect_api(self.native().set_reliable(value), "user_message.set_reliable");
        }
    };
}

impl UserMessage<'_> {
    fn native(&self) -> &host::UserMessage<'_> {
        &self.0
    }

    delivery_methods!();
}

impl OwnedUserMessage {
    /// Creates a native message by its exact short name or enum name.
    /// Panics if the name is unknown or the server cannot create the message.
    #[track_caller]
    pub fn new(name: &str) -> Self {
        Self(expect_api(host::OwnedUserMessage::create(name), "user_message.create"))
    }

    /// Creates a native message by its registered protocol ID.
    ///
    /// Accepts integer IDs and game SDK message constants. Panics for an unknown
    /// or out-of-range ID, or on allocation failure. Requires the game thread.
    #[track_caller]
    pub fn from_id(message_id: impl TryInto<i32>) -> Self {
        Self(expect_api(
            host::OwnedUserMessage::create_by_id(message_id),
            "user_message.create_by_id",
        ))
    }

    fn native(&self) -> host::UserMessage<'_> {
        self.0.message()
    }

    /// Queues the message for dispatch and consumes it. Hooks can still block delivery.
    #[track_caller]
    pub fn send(self) {
        expect_api(self.0.send(), "user_message.send");
    }

    delivery_methods!();
}
