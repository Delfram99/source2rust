use source2rust_abi::{RSNavArea, RSNavAreaData};
use source2rust_host::schema::SchemaObject;
use source2rust_host::{ApiError, clear_host, init_host, nav_mesh, trace};

use super::fixture::{FAIL, HOST_TEST, host};

const AREA: RSNavArea = RSNavArea {
    generation: 7,
    index: 1,
    id: 42,
};

pub(super) unsafe extern "C" fn all(areas: *mut RSNavArea, capacity: u32, count: *mut u32) -> bool {
    if areas.is_null() {
        unsafe { count.write(3) };
        return true;
    }

    assert_eq!(capacity, 3);
    unsafe {
        areas.write(AREA);
        areas.add(1).write(RSNavArea { index: 3, id: 56, ..AREA });
        count.write(2);
    }
    true
}

pub(super) unsafe extern "C" fn closest(position: *const f32, maximum: f32, area: *mut RSNavArea, distance: *mut f32) -> bool {
    assert_eq!(unsafe { *position.cast::<[f32; 3]>() }, [0.0; 3]);
    let found = maximum <= 0.0 || maximum >= 3.0;
    unsafe {
        area.write(if found { AREA } else { RSNavArea::default() });
        distance.write(if found { 3.0 } else { f32::MAX });
    }
    true
}

pub(super) unsafe extern "C" fn data(area: *const RSNavArea, result: *mut RSNavAreaData) -> bool {
    if FAIL.get() || unsafe { (*area).generation } != 7 {
        return false;
    }

    unsafe {
        result.write(RSNavAreaData {
            id: (*area).id,
            center: [1.0, 2.0, 3.0],
            ..Default::default()
        });
    }
    true
}
#[test]
fn nav_areas_handle_absence_compacted_lists_and_expired_maps() {
    let _host = HOST_TEST.lock().unwrap();
    clear_host();
    FAIL.set(false);
    assert!(unsafe { init_host(&host()) });

    let all = nav_mesh::get_all_nav_areas().unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[1].data().unwrap().id, 56);
    assert!(nav_mesh::get_closest_nav_area([0.0; 3], 2.0).unwrap().is_none());
    let (area, distance) = nav_mesh::get_closest_nav_area([0.0; 3], -1.0).unwrap().unwrap();
    assert_eq!(distance, 3.0);
    assert_eq!(area.data().unwrap().center, [1.0, 2.0, 3.0]);
    let entity = SchemaObject::from_entity(i32::MIN + 17);
    assert!(!trace::check_area_overlapping_entity(&area, &entity, false).unwrap());
    assert!(trace::check_area_overlapping_entity(&area, &entity, true).unwrap());
    FAIL.set(true);
    assert!(!area.is_valid());
    assert!(matches!(area.data(), Err(ApiError::NavAreaUnavailable)));
    FAIL.set(false);

    clear_host();
}
