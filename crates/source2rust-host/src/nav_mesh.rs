use crate::{ApiError, host};
use source2rust_abi::{S2RNavArea, S2RNavAreaData};

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavArea(S2RNavArea);

impl NavArea {
    pub(crate) fn raw(&self) -> &S2RNavArea {
        &self.0
    }

    pub fn data(&self) -> Result<S2RNavAreaData, ApiError> {
        let function = host::nav_mesh_api()?.get_nav_area_data.ok_or(ApiError::FunctionNotAvailable)?;
        let mut result = S2RNavAreaData::default();
        if unsafe { function(&self.0, &mut result) } {
            Ok(result)
        } else {
            Err(ApiError::NavAreaUnavailable)
        }
    }

    pub fn is_valid(&self) -> bool {
        self.data().is_ok()
    }
}

pub fn get_all_nav_areas() -> Result<Vec<NavArea>, ApiError> {
    let function = host::nav_mesh_api()?.get_all_nav_areas.ok_or(ApiError::FunctionNotAvailable)?;
    let mut count = 0;
    if !unsafe { function(std::ptr::null_mut(), 0, &mut count) } {
        return Err(ApiError::NavAreaUnavailable);
    }
    if count == 0 {
        return Ok(Vec::new());
    }
    let mut areas = vec![NavArea(S2RNavArea::default()); count as usize];
    if !unsafe { function(areas.as_mut_ptr().cast(), count, &mut count) } || count as usize > areas.len() {
        return Err(ApiError::NavAreaUnavailable);
    }
    areas.truncate(count as usize);
    Ok(areas)
}

pub fn get_closest_nav_area(position: [f32; 3], maximum_distance: f32) -> Result<Option<(NavArea, f32)>, ApiError> {
    let function = host::nav_mesh_api()?.get_closest_nav_area.ok_or(ApiError::FunctionNotAvailable)?;
    let mut area = S2RNavArea::default();
    let mut distance = f32::MAX;
    if !unsafe { function(position.as_ptr(), maximum_distance, &mut area, &mut distance) } {
        return Err(ApiError::NavAreaUnavailable);
    }
    Ok((area.generation != 0).then_some((NavArea(area), distance)))
}
