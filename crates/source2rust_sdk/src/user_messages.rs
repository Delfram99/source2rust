//! Protobuf user messages. New messages are reliable and start with no recipients.
//! `send()` consumes the message; dropping it without sending frees it.
//! Pre hooks may edit or block messages. Post hooks observe messages after engine dispatch;
//! this is not an acknowledgement from the client. Post mutations fail.
//! Nested field paths use `origin.x` or `items[0].name`.
//! Hooks use numeric message IDs and can be registered during plugin load.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//! let message = OwnedUserMessage::new("TextMsg");
//! message.set_u32("dest", 3);
//! message.add_string("param", "Hello from Source2Rust");
//! message.add_all_recipients();
//! message.send();
//! ```
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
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
//! use source2rust_sdk::prelude::*;
//!
//! #[user_message_handler("TextMsg")]
//! fn on_text(_message: UserMessage<'_>) {}
//!
//! #[user_message_handler(124, pre)]
//! fn on_text_pre(_message: UserMessage<'_>) {}
//! ```

use crate::CCSPlayerController;
pub use crate::schema::enums::{EBaseUserMessages, ECstrike15UserMessages};
use crate::schema::{Color, QAngle, Vector, Vector2D};
pub use host::UserMessageHook;
use source2rust_host::expect_api;
use source2rust_host::user_messages::{self as host, ValueType};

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

pub struct UserMessage<'a>(host::UserMessage<'a>);

impl<'a> From<host::UserMessage<'a>> for UserMessage<'a> {
    fn from(message: host::UserMessage<'a>) -> Self {
        Self(message)
    }
}

pub struct OwnedUserMessage(host::OwnedUserMessage);

macro_rules! value_methods {
    ($get:ident, $set:ident, $get_repeated:ident, $set_repeated:ident, $add:ident, $ty:ty, $kind:ident, $size:literal, $decode:expr, $encode:expr) => {
        #[track_caller]
        pub fn $get(&self, field: &str) -> $ty {
            ($decode)(expect_api(
                self.native().read::<$size>(field, -1, ValueType::$kind),
                concat!("user_message.", stringify!($get)),
            ))
        }
        #[track_caller]
        pub fn $set(&self, field: &str, value: $ty) {
            expect_api(
                self.native().write(field, -1, ValueType::$kind, &($encode)(value)),
                concat!("user_message.", stringify!($set)),
            );
        }
        #[track_caller]
        pub fn $get_repeated(&self, field: &str, index: i32) -> $ty {
            assert!(index >= 0, "repeated index must be nonnegative");
            ($decode)(expect_api(
                self.native().read::<$size>(field, index, ValueType::$kind),
                concat!("user_message.", stringify!($get_repeated)),
            ))
        }
        #[track_caller]
        pub fn $set_repeated(&self, field: &str, index: i32, value: $ty) {
            assert!(index >= 0, "repeated index must be nonnegative");
            expect_api(
                self.native().write(field, index, ValueType::$kind, &($encode)(value)),
                concat!("user_message.", stringify!($set_repeated)),
            );
        }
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

        #[track_caller]
        pub fn name(&self) -> String {
            expect_api(self.native().name(), "user_message.name")
        }
        #[track_caller]
        pub fn id(&self) -> i32 {
            expect_api(self.native().id(), "user_message.id")
        }
        /// Bit zero addresses player slot zero.
        #[track_caller]
        pub fn recipients(&self) -> u64 {
            expect_api(self.native().recipients(), "user_message.recipients")
        }
        #[track_caller]
        pub fn set_recipients(&self, mask: u64) {
            expect_api(self.native().set_recipients(mask), "user_message.set_recipients");
        }
        #[track_caller]
        pub fn add_recipient(&self, player: &CCSPlayerController) {
            let slot = player.slot();
            assert!((0..64).contains(&slot), "invalid recipient slot");
            self.set_recipients(self.recipients() | (1u64 << slot));
        }
        #[track_caller]
        pub fn remove_recipient(&self, player: &CCSPlayerController) {
            let slot = player.slot();
            assert!((0..64).contains(&slot), "invalid recipient slot");
            self.set_recipients(self.recipients() & !(1u64 << slot));
        }
        #[track_caller]
        pub fn add_all_recipients(&self) {
            self.set_recipients(u64::MAX);
        }
        #[track_caller]
        pub fn reliable(&self) -> bool {
            expect_api(self.native().reliable(), "user_message.reliable")
        }
        #[track_caller]
        pub fn set_reliable(&self, value: bool) {
            expect_api(self.native().set_reliable(value), "user_message.set_reliable");
        }
        /// Whether a scalar is present or a repeated field is nonempty. An unknown name is an error.
        #[track_caller]
        pub fn has_field(&self, field: &str) -> bool {
            expect_api(self.native().has_field(field), "user_message.has_field")
        }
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
        #[track_caller]
        pub fn clear_field(&self, field: &str) {
            expect_api(self.native().clear_field(field), "user_message.clear_field");
        }
        #[track_caller]
        pub fn debug_string(&self) -> String {
            expect_api(self.native().debug_string(), "user_message.debug_string")
        }
        #[track_caller]
        pub fn get_bytes(&self, field: &str) -> Vec<u8> {
            let bytes = expect_api(self.native().read_bytes(field, -1), "user_message.get_bytes");
            bytes
        }
        #[track_caller]
        pub fn get_repeated_bytes(&self, field: &str, index: i32) -> Vec<u8> {
            assert!(index >= 0, "repeated index must be nonnegative");
            let bytes = expect_api(self.native().read_bytes(field, index), "user_message.get_repeated_bytes");
            bytes
        }
        #[track_caller]
        pub fn set_bytes(&self, field: &str, value: &[u8]) {
            expect_api(self.native().write_bytes(field, -1, value), "user_message.set_bytes");
        }
        #[track_caller]
        pub fn set_repeated_bytes(&self, field: &str, index: i32, value: &[u8]) {
            assert!(index >= 0, "repeated index must be nonnegative");
            expect_api(
                self.native().write_bytes(field, index, value),
                "user_message.set_repeated_bytes",
            );
        }
        #[track_caller]
        pub fn add_bytes(&self, field: &str, value: &[u8]) {
            expect_api(self.native().write_bytes(field, -2, value), "user_message.add_bytes");
        }
        #[track_caller]
        pub fn get_string(&self, field: &str) -> String {
            expect_api(self.native().read_string(field, -1), "user_message.get_string")
        }
        #[track_caller]
        pub fn get_repeated_string(&self, field: &str, index: i32) -> String {
            assert!(index >= 0, "repeated index must be nonnegative");
            expect_api(self.native().read_string(field, index), "user_message.get_repeated_string")
        }
        #[track_caller]
        pub fn set_string(&self, field: &str, value: &str) {
            expect_api(
                self.native().write_bytes(field, -1, value.as_bytes()),
                "user_message.set_string",
            );
        }
        #[track_caller]
        pub fn set_repeated_string(&self, field: &str, index: i32, value: &str) {
            assert!(index >= 0, "repeated index must be nonnegative");
            expect_api(
                self.native().write_bytes(field, index, value.as_bytes()),
                "user_message.set_repeated_string",
            );
        }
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
    #[track_caller]
    pub fn new(name: &str) -> Self {
        Self(expect_api(host::OwnedUserMessage::create(name), "user_message.create"))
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
