//! Engine ray, hull, contents and bounds queries.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//! use schema::Vector;
//!
//! let start = Vector { x: 0.0, y: 0.0, z: 500.0 };
//! let end = Vector { x: 0.0, y: 0.0, z: -500.0 };
//! let options = TraceOptions { interacts_with: trace::masks::SOLID, ..Default::default() };
//! let hit = trace::trace_end_shape(&start, &end, None, options);
//! if hit.did_hit() {
//!     info!("Hit at {:?}, entity={:?}", hit.end_pos, hit.hit_entity());
//! }
//! ```

use crate::{
    expect_api,
    schema::{
        QAngle, SchemaObject, Vector,
        wrappers::{CBaseEntity, CEntityInstance},
    },
};
use source2rust_host::trace as host;
use std::ffi::c_void;

use crate::nav_mesh::CCSNavArea;
pub use host::TraceOptions;
pub use trace_contents::{contents, masks};
#[path = "trace_contents.rs"]
mod trace_contents;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RayType(pub u8);

impl RayType {
    pub const LINE: Self = Self(0);
    pub const SPHERE: Self = Self(1);
    pub const HULL: Self = Self(2);
    pub const CAPSULE: Self = Self(3);
    pub const MESH: Self = Self(4);
}

/// Scalar results are copied. Opaque pointers remain owned by the engine and may become stale.
#[derive(Debug, Clone, Copy)]
pub struct TraceResult {
    pub start_pos: Vector,
    pub end_pos: Vector,
    pub normal: Vector,
    pub hit_point: Vector,
    pub fraction: f32,
    pub contents: u64,
    pub hit_offset: f32,
    pub triangle_index: i32,
    pub hitbox_bone_index: i16,
    pub ray_type: RayType,
    pub start_solid: bool,
    pub exact_hit_point: bool,
    pub hitbox_index: i32,
    pub hitgroup: i32,
    entity_handle: i32,
    entity: *const c_void,
    surface: *const c_void,
    hitbox: *const c_void,
    body: *const c_void,
    shape: *const c_void,
}

impl TraceResult {
    pub fn did_hit(&self) -> bool {
        self.fraction < 1.0 || self.start_solid
    }

    /// Matches Sharp's `IsAllSolid`: reports that the starting position is solid.
    pub fn is_all_solid(&self) -> bool {
        self.start_solid
    }
    pub fn has_exact_hit_point(&self) -> bool {
        self.exact_hit_point
    }

    pub fn hit_entity(&self) -> Option<CEntityInstance> {
        (self.entity_handle != source2rust_abi::INVALID_ENTITY_HANDLE)
            .then(|| CEntityInstance::new(SchemaObject::from_entity(self.entity_handle)))
    }

    pub fn entity_ptr(&self) -> *const c_void {
        self.entity
    }
    pub fn hitbox(&self) -> *const c_void {
        self.hitbox
    }
    pub fn body(&self) -> *const c_void {
        self.body
    }
    pub fn shape(&self) -> *const c_void {
        self.shape
    }
    pub fn surface(&self) -> *const c_void {
        self.surface
    }
}

fn vector(value: [f32; 3]) -> Vector {
    Vector {
        x: value[0],
        y: value[1],
        z: value[2],
    }
}
fn components(value: &Vector) -> [f32; 3] {
    [value.x, value.y, value.z]
}

impl From<source2rust_abi::S2RTraceResult> for TraceResult {
    fn from(value: source2rust_abi::S2RTraceResult) -> Self {
        Self {
            start_pos: vector(value.start),
            end_pos: vector(value.end),
            normal: vector(value.normal),
            hit_point: vector(value.hit_point),
            fraction: value.fraction,
            contents: value.contents,
            hit_offset: value.hit_offset,
            triangle_index: value.triangle_index,
            hitbox_bone_index: value.bone,
            ray_type: RayType(value.ray_type),
            start_solid: value.start_solid,
            exact_hit_point: value.exact_hit_point,
            hitbox_index: value.hitbox,
            hitgroup: value.hitgroup,
            entity_handle: value.entity_handle,
            entity: value.entity,
            surface: value.surface,
            hitbox: value.hitbox_ptr,
            body: value.body,
            shape: value.shape,
        }
    }
}

/// Traces 8192 units in the direction specified by pitch, yaw and roll in degrees.
#[track_caller]
pub fn trace_shape(start: &Vector, angles: &QAngle, ignore: Option<&CBaseEntity>, options: TraceOptions) -> TraceResult {
    expect_api(
        host::trace_shape(
            components(start),
            [angles.x, angles.y, angles.z],
            ignore.map(CBaseEntity::schema),
            options,
        ),
        "trace::trace_shape",
    )
    .into()
}

#[track_caller]
pub fn trace_end_shape(start: &Vector, end: &Vector, ignore: Option<&CBaseEntity>, options: TraceOptions) -> TraceResult {
    expect_api(
        host::trace_end_shape(components(start), components(end), ignore.map(CBaseEntity::schema), options),
        "trace::trace_end_shape",
    )
    .into()
}

/// `mins` and `maxs` are offsets from the moving origin, not world-space bounds.
#[track_caller]
pub fn trace_hull_shape(
    start: &Vector,
    end: &Vector,
    mins: &Vector,
    maxs: &Vector,
    ignore: Option<&CBaseEntity>,
    options: TraceOptions,
) -> TraceResult {
    expect_api(
        host::trace_hull_shape(
            components(start),
            components(end),
            [components(mins), components(maxs)],
            ignore.map(CBaseEntity::schema),
            options,
        ),
        "trace::trace_hull_shape",
    )
    .into()
}

/// Experimental, matching Sharp: the engine function's behaviour is not fully understood.
/// Pass `contents::EMPTY` for Sharp's default contents mask.
#[track_caller]
pub fn point_contents(position: &Vector, mask: u64) -> u64 {
    expect_api(host::point_contents(components(position), mask), "trace::point_contents")
}

/// Experimental, matching Sharp. The area must come from the current engine nav mesh.
#[track_caller]
pub fn check_area_overlapping_entity(area: &CCSNavArea, entity: &CBaseEntity, extrude_hull_height: bool) -> bool {
    expect_api(
        host::check_area_overlapping_entity(area.host(), entity.schema(), extrude_hull_height),
        "trace::check_area_overlapping_entity",
    )
}

/// Returns world-space minimum and maximum corners.
#[track_caller]
pub fn get_entity_world_space_aabb(entity: &CBaseEntity) -> (Vector, Vector) {
    let [mins, maxs] = expect_api(
        host::get_entity_world_space_aabb(entity.schema()),
        "trace::get_entity_world_space_aabb",
    );
    (vector(mins), vector(maxs))
}
