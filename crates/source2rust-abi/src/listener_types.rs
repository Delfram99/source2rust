use core::ffi::{c_char, c_void};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct S2RDamageInfo {
    pub inflictor: i32,
    pub attacker: i32,
    pub ability: i32,
    pub damage: f32,
    pub damage_type: u32,
    pub damage_custom: i32,
    pub damage_flags: u64,
    pub damage_force: [f32; 3],
    pub damage_position: [f32; 3],
    pub reported_position: [f32; 3],
    pub damage_direction: [f32; 3],
    pub hit_group: i32,
    pub objects_penetrated: i32,
    pub friendly_fire_reduction: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct S2RDamageResult {
    pub health_lost: i32,
    pub health_before: i32,
    pub damage_dealt: f32,
    pub pre_modified_damage: f32,
    pub total_health_lost: i32,
    pub total_damage_dealt: f32,
    pub was_suppressed: bool,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct S2RUserCmd {
    pub command_number: i32,
    pub client_tick: i32,
    pub prediction_offset_ticks_x256: u32,
    pub buttons: [u64; 3],
    pub view_angles: [f32; 3],
    pub forward_move: f32,
    pub left_move: f32,
    pub up_move: f32,
    pub impulse: i32,
    pub weapon_select: i32,
    pub random_seed: i32,
    pub mouse_dx: i32,
    pub mouse_dy: i32,
    pub pawn_handle: i32,
    pub consumed_server_angle_changes: u32,
    pub flags: i32,
    pub attack1_history_index: i32,
    pub attack2_history_index: i32,
    pub left_hand_desired: bool,
}

#[repr(C)]
pub struct S2RTransmitInfo {
    pub info_handle: u64,
}

#[repr(C)]
pub struct S2RResourceManifest {
    pub context: *mut c_void,
    pub add_resource: unsafe extern "C" fn(context: *mut c_void, resource: *const c_char),
}
