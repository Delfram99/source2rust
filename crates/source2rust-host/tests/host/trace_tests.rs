use source2rust_abi::{RSTraceOptions, RSTraceResult};
use source2rust_host::schema::SchemaObject;
use source2rust_host::{ApiError, clear_host, init_host};

use super::fixture::{FAIL, HOST_TEST, host};

pub(super) unsafe extern "C" fn contents(position: *const f32, mask: u64, result: *mut u64) -> bool {
    if FAIL.get() {
        return false;
    }

    assert_eq!(unsafe { *position.cast::<[f32; 3]>() }, [10.0, 20.0, 30.0]);
    unsafe { result.write(mask & (1 << 39)) };
    true
}

pub(super) unsafe extern "C" fn overlaps(
    area: *const source2rust_abi::RSNavArea,
    entity: *const source2rust_abi::RSSchemaObject,
    extrude: bool,
    result: *mut u8,
) -> bool {
    assert!(!area.is_null());
    assert_eq!(unsafe { (*entity).entity_handle }, i32::MIN + 17);
    unsafe { result.write(u8::from(extrude)) };
    true
}

pub(super) unsafe extern "C" fn bounds(entity: *const source2rust_abi::RSSchemaObject, mins: *mut f32, maxs: *mut f32) -> bool {
    assert_eq!(unsafe { (*entity).entity_handle }, i32::MIN + 17);
    unsafe {
        mins.cast::<[f32; 3]>().write([-16.0, -16.0, 10.0]);
        maxs.cast::<[f32; 3]>().write([16.0, 16.0, 82.0]);
    }
    true
}

pub(super) unsafe extern "C" fn line(
    start: *const f32,
    end: *const f32,
    options: *const RSTraceOptions,
    result: *mut RSTraceResult,
) -> bool {
    if FAIL.get() {
        return false;
    }

    let options = unsafe { &*options };
    assert_eq!(options.interacts_with, (1 << 39) | 1);
    assert_eq!(options.interacts_as, 1 << 32);
    assert_eq!(options.interacts_exclude, 1 << 39);
    assert!(options.ignore.is_null());
    unsafe {
        result.write(RSTraceResult {
            start: *start.cast(),
            end: *end.cast(),
            fraction: 1.0,
            entity_handle: -1,
            ..Default::default()
        })
    };
    true
}

pub(super) unsafe extern "C" fn hull(
    start: *const f32,
    end: *const f32,
    mins: *const f32,
    maxs: *const f32,
    options: *const RSTraceOptions,
    result: *mut RSTraceResult,
) -> bool {
    let options = unsafe { &*options };
    let ignore = unsafe { &*options.ignore };
    assert_eq!(ignore.entity_handle, i32::MIN + 17);
    assert_eq!(ignore.path_length, 0);
    assert_eq!(unsafe { *mins.cast::<[f32; 3]>() }, [-16.0, -12.0, 0.0]);
    assert_eq!(unsafe { *maxs.cast::<[f32; 3]>() }, [16.0, 12.0, 72.0]);
    unsafe {
        result.write(RSTraceResult {
            start: *start.cast(),
            end: *end.cast(),
            fraction: 0.0,
            entity_handle: i32::MIN + 42,
            start_solid: true,
            ..Default::default()
        })
    };
    true
}

#[test]
fn traces_preserve_misses_solid_starts_bounds_and_handle_bits() {
    let _host = HOST_TEST.lock().unwrap();
    use source2rust_host::trace;
    clear_host();
    assert!(unsafe { init_host(&host()) });

    let start = [10.0, 20.0, 30.0];
    let end = [40.0, 50.0, 60.0];
    let miss = trace::trace_end_shape(
        start,
        end,
        None,
        trace::TraceOptions {
            interacts_as: 1 << 32,
            interacts_with: (1 << 39) | 1,
            interacts_exclude: 1 << 39,
        },
    )
    .unwrap();
    assert_eq!(miss.start, start);
    assert_eq!(miss.end, end);
    assert_eq!(miss.fraction, 1.0);
    assert_eq!(miss.entity_handle, -1);
    let ignore = SchemaObject::from_entity(i32::MIN + 17);
    let hit = trace::trace_hull_shape(
        start,
        end,
        [[-16.0, -12.0, 0.0], [16.0, 12.0, 72.0]],
        Some(&ignore),
        trace::TraceOptions::default(),
    )
    .unwrap();
    assert!(hit.start_solid);
    assert_eq!(hit.fraction, 0.0);
    assert_eq!(hit.entity_handle, i32::MIN + 42);
    assert_eq!(trace::point_contents(start, (1 << 39) | 1).unwrap(), 1 << 39);
    assert_eq!(trace::point_contents(start, 0).unwrap(), 0);
    assert_eq!(
        trace::get_entity_world_space_aabb(&ignore).unwrap(),
        [[-16.0, -16.0, 10.0], [16.0, 16.0, 82.0]]
    );
    let direction = trace::trace_shape(
        start,
        end,
        None,
        trace::TraceOptions {
            interacts_as: 1 << 32,
            interacts_with: (1 << 39) | 1,
            interacts_exclude: 1 << 39,
        },
    )
    .unwrap();
    assert_eq!(direction.end, end);
    FAIL.set(true);
    assert_eq!(trace::point_contents(start, 0), Err(ApiError::TraceFailed));
    assert!(matches!(
        trace::trace_end_shape(start, end, None, trace::TraceOptions::default()),
        Err(ApiError::TraceFailed)
    ));
    FAIL.set(false);

    clear_host();
}
