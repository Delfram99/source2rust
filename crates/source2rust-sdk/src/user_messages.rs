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
//!     source2rust_sdk::info!("{}: recipients {:#x}", message.name(), message.recipients());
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
//! `incoming` hooks use the same reflection API for client-to-server protobufs
//! before processing. [`UserMessage::sender_slot`] identifies the sender. Incoming
//! hooks can edit or block a packet; they have no Post phase and no outgoing
//! recipient/reliability metadata. Bytes getters return owned copies, so replacing
//! a field cannot invalidate a previously returned buffer.

use crate::players::Player;
use crate::schema::{Color, QAngle, Vector, Vector2D};
pub use host::UserMessageHook;
use source2rust_host::expect_api;
use source2rust_host::user_messages::{self as host, ValueType};

/// A message borrowed for the duration of a hook callback.
pub struct UserMessage<'a>(host::UserMessage<'a>);

impl<'a> From<host::UserMessage<'a>> for UserMessage<'a> {
    fn from(message: host::UserMessage<'a>) -> Self {
        Self(message)
    }
}

impl UserMessage<'_> {
    /// Returns the sender slot for an incoming hook, or `None` for an outgoing hook.
    /// Resolve a player separately: early connection messages may precede its controller.
    #[track_caller]
    pub fn sender_slot(&self) -> Option<i32> {
        expect_api(self.0.sender_slot(), "user_message.sender_slot")
    }
}

/// An owning native protobuf message, freed on drop unless consumed by `send`.
pub struct OwnedUserMessage(host::OwnedUserMessage);

macro_rules! value_methods {
    ($get:ident, $set:ident, $get_repeated:ident, $set_repeated:ident, $add:ident, $ty:ty, $kind:ident, $size:literal, $decode:expr, $encode:expr) => {
        /// Reads a scalar field of the matching protobuf type; panics on reflection errors.
        #[track_caller]
        pub fn $get(&self, field: &str) -> $ty {
            ($decode)(expect_api(
                self.native().read::<$size>(field, -1, ValueType::$kind),
                concat!("user_message.", stringify!($get)),
            ))
        }

        /// Writes a scalar field of the matching protobuf type; panics on reflection errors.
        #[track_caller]
        pub fn $set(&self, field: &str, value: $ty) {
            expect_api(
                self.native().write(field, -1, ValueType::$kind, &($encode)(value)),
                concat!("user_message.", stringify!($set)),
            );
        }

        /// Reads an existing repeated element by zero-based index; panics on type or bounds errors.
        #[track_caller]
        pub fn $get_repeated(&self, field: &str, index: i32) -> $ty {
            assert!(index >= 0, "repeated index must be nonnegative");
            ($decode)(expect_api(
                self.native().read::<$size>(field, index, ValueType::$kind),
                concat!("user_message.", stringify!($get_repeated)),
            ))
        }

        /// Replaces an existing repeated element; does not append or resize.
        #[track_caller]
        pub fn $set_repeated(&self, field: &str, index: i32, value: $ty) {
            assert!(index >= 0, "repeated index must be nonnegative");
            expect_api(
                self.native().write(field, index, ValueType::$kind, &($encode)(value)),
                concat!("user_message.", stringify!($set_repeated)),
            );
        }

        /// Appends one value to a repeated field of the matching protobuf type.
        #[track_caller]
        pub fn $add(&self, field: &str, value: $ty) {
            expect_api(
                self.native().write(field, -2, ValueType::$kind, &($encode)(value)),
                concat!("user_message.", stringify!($add)),
            );
        }
    };
}

macro_rules! message_methods {
    () => {
        value_methods!(
            get_i32,
            set_i32,
            get_repeated_i32,
            set_repeated_i32,
            add_i32,
            i32,
            Int32,
            4,
            i32::from_ne_bytes,
            i32::to_ne_bytes
        );
        value_methods!(
            get_i64,
            set_i64,
            get_repeated_i64,
            set_repeated_i64,
            add_i64,
            i64,
            Int64,
            8,
            i64::from_ne_bytes,
            i64::to_ne_bytes
        );
        value_methods!(
            get_u32,
            set_u32,
            get_repeated_u32,
            set_repeated_u32,
            add_u32,
            u32,
            UInt32,
            4,
            u32::from_ne_bytes,
            u32::to_ne_bytes
        );
        value_methods!(
            get_u64,
            set_u64,
            get_repeated_u64,
            set_repeated_u64,
            add_u64,
            u64,
            UInt64,
            8,
            u64::from_ne_bytes,
            u64::to_ne_bytes
        );
        value_methods!(
            get_f32,
            set_f32,
            get_repeated_f32,
            set_repeated_f32,
            add_f32,
            f32,
            Float32,
            4,
            f32::from_ne_bytes,
            f32::to_ne_bytes
        );
        value_methods!(
            get_f64,
            set_f64,
            get_repeated_f64,
            set_repeated_f64,
            add_f64,
            f64,
            Float64,
            8,
            f64::from_ne_bytes,
            f64::to_ne_bytes
        );
        value_methods!(
            get_bool,
            set_bool,
            get_repeated_bool,
            set_repeated_bool,
            add_bool,
            bool,
            Bool,
            1,
            |bytes: [u8; 1]| bytes[0] != 0,
            |value: bool| [u8::from(value)]
        );
        value_methods!(
            get_vec2,
            set_vec2,
            get_repeated_vec2,
            set_repeated_vec2,
            add_vec2,
            Vector2D,
            Vector2D,
            8,
            decode_vec2,
            encode_vec2
        );
        value_methods!(
            get_vec3,
            set_vec3,
            get_repeated_vec3,
            set_repeated_vec3,
            add_vec3,
            Vector,
            Vector,
            12,
            decode_vec3,
            encode_vec3
        );
        value_methods!(
            get_qangle,
            set_qangle,
            get_repeated_qangle,
            set_repeated_qangle,
            add_qangle,
            QAngle,
            QAngle,
            12,
            decode_qangle,
            encode_qangle
        );
        value_methods!(
            get_color,
            set_color,
            get_repeated_color,
            set_repeated_color,
            add_color,
            Color,
            Color,
            16,
            decode_color,
            encode_color
        );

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

        /// Bit zero addresses player slot zero.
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

        /// Returns whether reliable delivery is requested.
        #[track_caller]
        pub fn reliable(&self) -> bool {
            expect_api(self.native().reliable(), "user_message.reliable")
        }

        /// Selects reliable or unreliable delivery for dispatch.
        #[track_caller]
        pub fn set_reliable(&self, value: bool) {
            expect_api(self.native().set_reliable(value), "user_message.set_reliable");
        }

        /// Whether a scalar is present or a repeated field is nonempty. An unknown name is an error.
        #[track_caller]
        pub fn has_field(&self, field: &str) -> bool {
            expect_api(self.native().has_field(field), "user_message.has_field")
        }

        /// Returns the number of elements in a repeated field.
        #[track_caller]
        pub fn repeated_count(&self, field: &str) -> i32 {
            expect_api(self.native().repeated_count(field), "user_message.repeated_count")
        }

        /// Removes an element while preserving the order of the remaining values.
        #[track_caller]
        pub fn remove_repeated(&self, field: &str, index: i32) {
            expect_api(self.native().remove_repeated(field, index), "user_message.remove_repeated");
        }

        /// Returns the new index, usable in a path such as `items[0].name`.
        #[track_caller]
        pub fn add_message(&self, field: &str) -> i32 {
            expect_api(self.native().add_message(field), "user_message.add_message")
        }

        /// Clears a scalar or repeated field through protobuf reflection.
        #[track_caller]
        pub fn clear_field(&self, field: &str) {
            expect_api(self.native().clear_field(field), "user_message.clear_field");
        }

        /// Allocates a protobuf text dump for diagnostics; avoid in per-frame hot paths.
        #[track_caller]
        pub fn debug_string(&self) -> String {
            expect_api(self.native().debug_string(), "user_message.debug_string")
        }

        /// Copies a scalar bytes field into an owned Rust value.
        #[track_caller]
        pub fn get_bytes(&self, field: &str) -> Vec<u8> {
            let bytes = expect_api(self.native().read_bytes(field, -1), "user_message.get_bytes");
            bytes
        }

        /// Copies one repeated bytes element by zero-based index.
        #[track_caller]
        pub fn get_repeated_bytes(&self, field: &str, index: i32) -> Vec<u8> {
            assert!(index >= 0, "repeated index must be nonnegative");
            let bytes = expect_api(self.native().read_bytes(field, index), "user_message.get_repeated_bytes");
            bytes
        }

        /// Copies a value into a scalar bytes field.
        #[track_caller]
        pub fn set_bytes(&self, field: &str, value: &[u8]) {
            expect_api(self.native().write_bytes(field, -1, value), "user_message.set_bytes");
        }

        /// Replaces one existing repeated bytes element; does not append.
        #[track_caller]
        pub fn set_repeated_bytes(&self, field: &str, index: i32, value: &[u8]) {
            assert!(index >= 0, "repeated index must be nonnegative");
            expect_api(
                self.native().write_bytes(field, index, value),
                "user_message.set_repeated_bytes",
            );
        }

        /// Appends one copied value to a repeated bytes field.
        #[track_caller]
        pub fn add_bytes(&self, field: &str, value: &[u8]) {
            expect_api(self.native().write_bytes(field, -2, value), "user_message.add_bytes");
        }

        /// Copies a scalar string field into an owned Rust value.
        #[track_caller]
        pub fn get_string(&self, field: &str) -> String {
            expect_api(self.native().read_string(field, -1), "user_message.get_string")
        }

        /// Copies one repeated string element by zero-based index.
        #[track_caller]
        pub fn get_repeated_string(&self, field: &str, index: i32) -> String {
            assert!(index >= 0, "repeated index must be nonnegative");
            expect_api(self.native().read_string(field, index), "user_message.get_repeated_string")
        }

        /// Copies a value into a scalar string field.
        #[track_caller]
        pub fn set_string(&self, field: &str, value: &str) {
            expect_api(
                self.native().write_bytes(field, -1, value.as_bytes()),
                "user_message.set_string",
            );
        }

        /// Replaces one existing repeated string element; does not append.
        #[track_caller]
        pub fn set_repeated_string(&self, field: &str, index: i32, value: &str) {
            assert!(index >= 0, "repeated index must be nonnegative");
            expect_api(
                self.native().write_bytes(field, index, value.as_bytes()),
                "user_message.set_repeated_string",
            );
        }

        /// Appends one copied value to a repeated string field.
        #[track_caller]
        pub fn add_string(&self, field: &str, value: &str) {
            expect_api(
                self.native().write_bytes(field, -2, value.as_bytes()),
                "user_message.add_string",
            );
        }
    };
}

impl UserMessage<'_> {
    fn native(&self) -> &host::UserMessage<'_> {
        &self.0
    }

    message_methods!();
}

impl OwnedUserMessage {
    /// Creates a native message by registered name; panics for unknown names or allocation failure.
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

    message_methods!();
}

fn decode_vec2(bytes: [u8; 8]) -> Vector2D {
    Vector2D {
        x: f32::from_ne_bytes(bytes[0..4].try_into().unwrap()),
        y: f32::from_ne_bytes(bytes[4..8].try_into().unwrap()),
    }
}

fn encode_vec2(value: Vector2D) -> [u8; 8] {
    let mut bytes = [0; 8];
    bytes[0..4].copy_from_slice(&value.x.to_ne_bytes());
    bytes[4..8].copy_from_slice(&value.y.to_ne_bytes());
    bytes
}

fn decode_vec3(bytes: [u8; 12]) -> Vector {
    Vector {
        x: f32::from_ne_bytes(bytes[0..4].try_into().unwrap()),
        y: f32::from_ne_bytes(bytes[4..8].try_into().unwrap()),
        z: f32::from_ne_bytes(bytes[8..12].try_into().unwrap()),
    }
}

fn encode_vec3(value: Vector) -> [u8; 12] {
    let mut bytes = [0; 12];
    bytes[0..4].copy_from_slice(&value.x.to_ne_bytes());
    bytes[4..8].copy_from_slice(&value.y.to_ne_bytes());
    bytes[8..12].copy_from_slice(&value.z.to_ne_bytes());
    bytes
}

fn decode_qangle(bytes: [u8; 12]) -> QAngle {
    QAngle {
        x: f32::from_ne_bytes(bytes[0..4].try_into().unwrap()),
        y: f32::from_ne_bytes(bytes[4..8].try_into().unwrap()),
        z: f32::from_ne_bytes(bytes[8..12].try_into().unwrap()),
    }
}

fn encode_qangle(value: QAngle) -> [u8; 12] {
    let mut bytes = [0; 12];
    bytes[0..4].copy_from_slice(&value.x.to_ne_bytes());
    bytes[4..8].copy_from_slice(&value.y.to_ne_bytes());
    bytes[8..12].copy_from_slice(&value.z.to_ne_bytes());
    bytes
}

fn decode_color(bytes: [u8; 16]) -> Color {
    Color {
        r: u8::try_from(i32::from_ne_bytes(bytes[0..4].try_into().unwrap())).expect("color component outside 0..255"),
        g: u8::try_from(i32::from_ne_bytes(bytes[4..8].try_into().unwrap())).expect("color component outside 0..255"),
        b: u8::try_from(i32::from_ne_bytes(bytes[8..12].try_into().unwrap())).expect("color component outside 0..255"),
        a: u8::try_from(i32::from_ne_bytes(bytes[12..16].try_into().unwrap())).expect("color component outside 0..255"),
    }
}

fn encode_color(value: Color) -> [u8; 16] {
    let mut bytes = [0; 16];
    bytes[0..4].copy_from_slice(&i32::from(value.r).to_ne_bytes());
    bytes[4..8].copy_from_slice(&i32::from(value.g).to_ne_bytes());
    bytes[8..12].copy_from_slice(&i32::from(value.b).to_ne_bytes());
    bytes[12..16].copy_from_slice(&i32::from(value.a).to_ne_bytes());
    bytes
}
