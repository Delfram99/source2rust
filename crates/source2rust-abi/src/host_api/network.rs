use core::ffi::c_char;

pub const IFACE_TRANSMIT: &[u8] = b"RSTransmitApi\0";
pub const IFACE_USER_MESSAGE: &[u8] = b"RSUserMessageApi\0";

/// Reads and edits the set of entities transmitted to a client.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSTransmitApi {
    pub transmit_set_entity: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_clear_entity: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_is_entity_set: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32) -> bool>,
    pub transmit_set_non_players: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_clear_non_players: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_is_non_players_set: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32) -> bool>,
    pub transmit_set_out_of_pvs: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_clear_out_of_pvs: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_is_out_of_pvs_set: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32) -> bool>,
    pub transmit_set_hltv: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_clear_hltv: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32)>,
    pub transmit_is_hltv_set: Option<unsafe extern "C" fn(info_handle: u64, entity_handle: i32) -> bool>,
    pub transmit_get_player_slot: Option<unsafe extern "C" fn(info_handle: u64) -> i32>,
    pub transmit_is_full_update: Option<unsafe extern "C" fn(info_handle: u64) -> bool>,
}

pub type RSUserMessageCallback = unsafe extern "C" fn(message: u64) -> i32;

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RSUserMessageValueType {
    Int32,
    Int64,
    UInt32,
    UInt64,
    Float32,
    Float64,
    Bool,
    Vector2D,
    Vector,
    QAngle,
    Color,
}

/// Snapshot of the connection receiving a direct engine message.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct RSMessageRecipient {
    /// Steam ID, or zero when unavailable during signon.
    pub steam_id: u64,
    /// Slot in the receiving game or SourceTV server.
    pub slot: i32,
    /// Steam Networking connection handle, or zero without a network channel.
    pub connection: u32,
    /// Listening UDP port of the receiving server, or zero if unavailable.
    pub server_port: u16,
    /// True for a viewer on a SourceTV server.
    pub is_hltv: bool,
    pub is_fake: bool,
}

/// Creates and inspects protobuf user messages and registers message hooks.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSUserMessageApi {
    pub umsg_create: Option<unsafe extern "C" fn(name: *const c_char) -> u64>,
    pub umsg_destroy: Option<unsafe extern "C" fn(message: u64) -> bool>,
    pub umsg_send: Option<unsafe extern "C" fn(message: u64) -> bool>,
    pub umsg_get_name: Option<unsafe extern "C" fn(message: u64) -> *const c_char>,
    pub umsg_get_id: Option<unsafe extern "C" fn(message: u64) -> i32>,
    pub umsg_get_recipients: Option<unsafe extern "C" fn(message: u64, output: *mut u64) -> bool>,
    pub umsg_set_recipients: Option<unsafe extern "C" fn(message: u64, recipients: u64) -> bool>,
    pub umsg_get_reliable: Option<unsafe extern "C" fn(message: u64, output: *mut u8) -> bool>,
    pub umsg_set_reliable: Option<unsafe extern "C" fn(message: u64, reliable: bool) -> bool>,

    pub umsg_has_field: Option<unsafe extern "C" fn(message: u64, field: *const c_char, output: *mut u8) -> bool>,
    pub umsg_read: Option<
        unsafe extern "C" fn(
            message: u64,
            field: *const c_char,
            index: i32,
            kind: RSUserMessageValueType,
            output: *mut u8,
            size: u32,
        ) -> bool,
    >,
    pub umsg_write: Option<
        unsafe extern "C" fn(
            message: u64,
            field: *const c_char,
            index: i32,
            kind: RSUserMessageValueType,
            input: *const u8,
            size: u32,
        ) -> bool,
    >,
    /// Copies bytes without a terminator. A short buffer returns false and sets the required length.
    /// Other failures leave the length unchanged. Both string and bytes fields use this contract.
    pub umsg_read_string: Option<
        unsafe extern "C" fn(message: u64, field: *const c_char, index: i32, output: *mut u8, capacity: u32, length: *mut u32) -> bool,
    >,
    pub umsg_write_string:
        Option<unsafe extern "C" fn(message: u64, field: *const c_char, index: i32, input: *const u8, length: u32) -> bool>,

    pub umsg_repeated_count: Option<unsafe extern "C" fn(message: u64, field: *const c_char, output: *mut i32) -> bool>,
    pub umsg_remove_repeated: Option<unsafe extern "C" fn(message: u64, field: *const c_char, index: i32) -> bool>,
    pub umsg_add_message: Option<unsafe extern "C" fn(message: u64, field: *const c_char, index: *mut i32) -> bool>,
    pub umsg_clear_field: Option<unsafe extern "C" fn(message: u64, field: *const c_char) -> bool>,
    pub umsg_debug_string: Option<unsafe extern "C" fn(message: u64, output: *mut u8, capacity: u32, length: *mut u32) -> bool>,

    pub umsg_hook: Option<unsafe extern "C" fn(message_id: i32, mode: i32, incoming: bool, callback: RSUserMessageCallback) -> bool>,
    pub umsg_unhook: Option<unsafe extern "C" fn(message_id: i32, mode: i32, incoming: bool, callback: RSUserMessageCallback) -> bool>,
    pub clear_plugin: Option<unsafe extern "C" fn(plugin_id: usize)>,

    pub umsg_create_by_id: Option<unsafe extern "C" fn(message_id: i32) -> u64>,
    /// Borrows the full protobuf type name for the valid message; null on an invalid handle.
    pub umsg_get_type_name: Option<unsafe extern "C" fn(message: u64) -> *const c_char>,
    /// Returns the incoming sender slot; -1 for outgoing messages or an invalid handle.
    pub umsg_get_sender: Option<unsafe extern "C" fn(message: u64) -> i32>,
    /// Copies the receiving connection during a direct hook. Returns false outside direct dispatch.
    pub umsg_get_direct_recipient: Option<unsafe extern "C" fn(message: u64, output: *mut RSMessageRecipient) -> bool>,
}
