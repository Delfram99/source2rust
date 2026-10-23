use crate::nav_mesh::NavArea;
use crate::{ApiError, host, schema::SchemaObject};
use source2rust_abi::{S2RSchemaObject, S2RTraceOptions, S2RTraceResult};

/// Collision layers used by engine traces. Defaults include all target layers and no exclusions.
#[derive(Debug, Clone, Copy)]
pub struct TraceOptions {
    /// Layers the trace presents itself as; zero by default.
    pub interacts_as: u64,
    /// Target content layers eligible for intersection; all bits by default.
    pub interacts_with: u64,
    /// Content layers excluded by the trace filter; zero by default.
    pub interacts_exclude: u64,
}

impl Default for TraceOptions {
    fn default() -> Self {
        Self {
            interacts_as: 0,
            interacts_with: u64::MAX,
            interacts_exclude: 0,
        }
    }
}

fn with_options<T>(
    ignore: Option<&SchemaObject>,
    options: TraceOptions,
    call: impl FnOnce(&S2RTraceOptions) -> Result<T, ApiError>,
) -> Result<T, ApiError> {
    let invoke = |ignore: *const S2RSchemaObject| {
        call(&S2RTraceOptions {
            ignore,
            interacts_as: options.interacts_as,
            interacts_with: options.interacts_with,
            interacts_exclude: options.interacts_exclude,
        })
    };
    match ignore {
        Some(object) => object.with_object(|object| invoke(object)),
        None => invoke(std::ptr::null()),
    }
}

fn check(success: bool) -> Result<(), ApiError> {
    if success { Ok(()) } else { Err(ApiError::TraceFailed) }
}

type TraceFn = unsafe extern "C" fn(*const f32, *const f32, *const S2RTraceOptions, *mut S2RTraceResult) -> bool;

fn trace(
    function: Option<TraceFn>,
    start: [f32; 3],
    end: [f32; 3],
    ignore: Option<&SchemaObject>,
    options: TraceOptions,
) -> Result<S2RTraceResult, ApiError> {
    let function = function.ok_or(ApiError::FunctionNotAvailable)?;
    with_options(ignore, options, |options| {
        let mut result = S2RTraceResult::default();
        check(unsafe { function(start.as_ptr(), end.as_ptr(), options, &mut result) })?;
        Ok(result)
    })
}

pub fn trace_shape(
    start: [f32; 3],
    angles: [f32; 3],
    ignore: Option<&SchemaObject>,
    options: TraceOptions,
) -> Result<S2RTraceResult, ApiError> {
    trace(host::trace_api()?.trace_shape, start, angles, ignore, options)
}

pub fn trace_end_shape(
    start: [f32; 3],
    end: [f32; 3],
    ignore: Option<&SchemaObject>,
    options: TraceOptions,
) -> Result<S2RTraceResult, ApiError> {
    trace(host::trace_api()?.trace_end_shape, start, end, ignore, options)
}

pub fn trace_hull_shape(
    start: [f32; 3],
    end: [f32; 3],
    bounds: [[f32; 3]; 2],
    ignore: Option<&SchemaObject>,
    options: TraceOptions,
) -> Result<S2RTraceResult, ApiError> {
    let function = host::trace_api()?.trace_hull_shape.ok_or(ApiError::FunctionNotAvailable)?;
    with_options(ignore, options, |options| {
        let mut result = S2RTraceResult::default();
        check(unsafe {
            function(
                start.as_ptr(),
                end.as_ptr(),
                bounds[0].as_ptr(),
                bounds[1].as_ptr(),
                options,
                &mut result,
            )
        })?;
        Ok(result)
    })
}

pub fn point_contents(position: [f32; 3], mask: u64) -> Result<u64, ApiError> {
    let function = host::trace_api()?.point_contents.ok_or(ApiError::FunctionNotAvailable)?;
    let mut result = 0;
    check(unsafe { function(position.as_ptr(), mask, &mut result) })?;
    Ok(result)
}

pub fn check_area_overlapping_entity(area: &NavArea, entity: &SchemaObject, extrude_hull_height: bool) -> Result<bool, ApiError> {
    let function = host::trace_api()?
        .check_area_overlapping_entity
        .ok_or(ApiError::FunctionNotAvailable)?;
    entity.with_object(|object| {
        let mut result = 0;
        check(unsafe { function(area.raw(), object, extrude_hull_height, &mut result) })?;
        Ok(result != 0)
    })
}

pub fn get_entity_world_space_aabb(entity: &SchemaObject) -> Result<[[f32; 3]; 2], ApiError> {
    let function = host::trace_api()?
        .get_entity_world_space_aabb
        .ok_or(ApiError::FunctionNotAvailable)?;
    entity.with_object(|object| {
        let mut mins = [0.0; 3];
        let mut maxs = [0.0; 3];
        check(unsafe { function(object, mins.as_mut_ptr(), maxs.as_mut_ptr()) })?;
        Ok([mins, maxs])
    })
}
