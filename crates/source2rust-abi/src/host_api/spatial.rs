use core::ffi::c_void;

use crate::RSSchemaObject;

pub const IFACE_TRACE: &[u8] = b"RSTraceApi\0";
pub const IFACE_NAV_MESH: &[u8] = b"RSNavMeshApi\0";

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSTraceOptions {
    pub ignore: *const RSSchemaObject,
    pub interacts_as: u64,
    pub interacts_with: u64,
    pub interacts_exclude: u64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct RSTraceResult {
    pub start: [f32; 3],
    pub end: [f32; 3],
    pub normal: [f32; 3],
    pub hit_point: [f32; 3],
    pub fraction: f32,

    pub contents: u64,
    pub entity_handle: i32,
    pub hitbox: i32,
    pub hitgroup: i32,
    pub bone: i16,
    pub start_solid: bool,
    pub exact_hit_point: bool,

    pub hit_offset: f32,
    pub triangle_index: i32,
    pub ray_type: u8,

    pub surface: *const c_void,
    pub entity: *const c_void,
    pub hitbox_ptr: *const c_void,
    pub body: *const c_void,
    pub shape: *const c_void,
}

/// World and entity collision queries.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSTraceApi {
    pub trace_shape: Option<
        unsafe extern "C" fn(start: *const f32, angles: *const f32, options: *const RSTraceOptions, result: *mut RSTraceResult) -> bool,
    >,
    pub trace_end_shape: Option<
        unsafe extern "C" fn(start: *const f32, end: *const f32, options: *const RSTraceOptions, result: *mut RSTraceResult) -> bool,
    >,
    pub trace_hull_shape: Option<
        unsafe extern "C" fn(
            start: *const f32,
            end: *const f32,
            mins: *const f32,
            maxs: *const f32,
            options: *const RSTraceOptions,
            result: *mut RSTraceResult,
        ) -> bool,
    >,
    pub point_contents: Option<unsafe extern "C" fn(position: *const f32, mask: u64, result: *mut u64) -> bool>,
    pub check_area_overlapping_entity: Option<
        unsafe extern "C" fn(area: *const RSNavArea, entity: *const RSSchemaObject, extrude_hull_height: bool, result: *mut u8) -> bool,
    >,
    pub get_entity_world_space_aabb: Option<unsafe extern "C" fn(entity: *const RSSchemaObject, mins: *mut f32, maxs: *mut f32) -> bool>,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RSNavArea {
    pub generation: u64,
    pub index: u32,
    pub id: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct RSNavAreaData {
    pub id: u32,
    pub center: [f32; 3],
    pub normal: [f32; 3],
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// Navigation area lookup and geometry.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSNavMeshApi {
    pub get_all_nav_areas: Option<unsafe extern "C" fn(areas: *mut RSNavArea, capacity: u32, count: *mut u32) -> bool>,
    pub get_closest_nav_area:
        Option<unsafe extern "C" fn(position: *const f32, maximum_distance: f32, area: *mut RSNavArea, distance: *mut f32) -> bool>,
    pub get_nav_area_data: Option<unsafe extern "C" fn(area: *const RSNavArea, data: *mut RSNavAreaData) -> bool>,
}
