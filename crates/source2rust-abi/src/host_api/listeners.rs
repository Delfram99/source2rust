use core::ffi::{c_char, c_void};

pub const IFACE_LISTENER: &[u8] = b"RSListenerApi\0";

/// Registers plugin callbacks for engine notifications by listener ID.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSListenerApi {
    pub register_listener_with_priority: Option<unsafe extern "C" fn(listener_id: i32, callback: *const c_void, priority: i32) -> bool>,
    pub unregister_listener: Option<unsafe extern "C" fn(listener_id: i32, callback: *const c_void) -> bool>,
}

/// Damage callback data copied from the engine. Mutable Pre callbacks write supported fields back.
///
/// Entity references are full handles, not client slots. Vector components use engine XYZ order.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RSDamageInfo {
    /// Full handle of the immediate source, such as a projectile.
    pub inflictor: i32,
    /// Full handle of the entity credited with the damage; for players this is the pawn.
    pub attacker: i32,
    /// Full handle of the weapon or ability associated with the damage.
    pub ability: i32,
    /// Requested damage amount before later engine processing.
    pub damage: f32,
    /// Engine damage-type bits (`DamageTypes_t` in the CS2 SDK).
    pub damage_type: u32,
    /// Engine/game-specific custom damage code.
    pub damage_custom: i32,
    /// Engine damage-processing flags (`TakeDamageFlags_t` in the CS2 SDK).
    pub damage_flags: u64,
    /// Physics impulse vector, separate from the damage amount.
    pub damage_force: [f32; 3],
    /// World-space damage position.
    pub damage_position: [f32; 3],
    /// Position reported by the engine damage record.
    pub reported_position: [f32; 3],
    /// Direction vector stored by the engine damage record.
    pub damage_direction: [f32; 3],
    /// Engine hitgroup code.
    pub hit_group: i32,
    /// Number of objects penetrated according to the damage record.
    pub objects_penetrated: i32,
    /// Engine friendly-fire damage-reduction ratio.
    pub friendly_fire_reduction: f32,
}

/// Read-only result copied from the engine after damage processing.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RSDamageResult {
    /// Health lost in this damage result.
    pub health_lost: i32,
    /// Health before the reported damage.
    pub health_before: i32,
    /// Damage dealt according to the engine result.
    pub damage_dealt: f32,
    /// Damage amount retained by the engine before its modifications.
    pub pre_modified_damage: f32,
    /// Total health loss recorded by the engine result.
    pub total_health_lost: i32,
    /// Total damage recorded by the engine result.
    pub total_damage_dealt: f32,
    /// Whether the engine marked this damage as suppressed.
    pub was_suppressed: bool,
}

/// Editable base user-command fields for `OnProcessUsercmds`.
///
/// This is not a copy of the full subtick/input-history protobuf. History indices
/// refer to engine-owned data that is not exposed by this structure.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RSUserCmd {
    /// Command sequence number.
    pub command_number: i32,
    /// Client tick associated with this command.
    pub client_tick: i32,
    /// Prediction offset represented in 1/256-tick units.
    pub prediction_offset_ticks_x256: u32,
    /// The three engine button-state words, preserved in native order.
    pub buttons: [u64; 3],
    /// Pitch, yaw and roll in degrees.
    pub view_angles: [f32; 3],
    /// Forward movement input.
    pub forward_move: f32,
    /// Left/right movement input.
    pub left_move: f32,
    /// Vertical movement input.
    pub up_move: f32,
    /// Impulse command value.
    pub impulse: i32,
    /// Engine weapon-selection value.
    pub weapon_select: i32,
    /// Command random seed.
    pub random_seed: i32,
    /// Mouse X delta.
    pub mouse_dx: i32,
    /// Mouse Y delta.
    pub mouse_dy: i32,
    /// Full pawn handle recorded in the command.
    pub pawn_handle: i32,
    /// Engine counter of consumed server angle changes.
    pub consumed_server_angle_changes: u32,
    /// Engine base user-command flags.
    pub flags: i32,
    /// Primary-attack input-history index; the history itself is not copied.
    pub attack1_history_index: i32,
    /// Secondary-attack input-history index; the history itself is not copied.
    pub attack2_history_index: i32,
    /// Whether the command requests left-handed viewmodel presentation.
    pub left_hand_desired: bool,
}

#[repr(C)]
pub struct RSTransmitInfo {
    pub info_handle: u64,
}

#[repr(C)]
pub struct RSResourceManifest {
    pub context: *mut c_void,
    pub add_resource: unsafe extern "C" fn(context: *mut c_void, resource: *const c_char),
}
