// Adapted from CounterStrikeSharp, Core/Model/CCSNavArea.cs.
// GPL-3.0-only; see LICENSE.
//! Navigation areas from the current map. Saved areas become invalid on map change.
//!
//! # Example
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//! use schema::Vector;
//! let position = Vector { x: 0.0, y: 0.0, z: 0.0 };
//! if let Some((area, distance)) = CCSNavArea::get_closest_nav_area_with_distance(&position, -1.0) {
//!     info!("Nav area {}: distance={distance}, center={:?}", area.id(), area.center());
//! }
//! ```

use source2rust_abi::RSNavAreaData;
use source2rust_host::nav_mesh as host;

use crate::{expect_api, schema::Vector};

/// A map-scoped navigation area handle; invalid after the map changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CCSNavArea(host::NavArea);

fn vector(v: [f32; 3]) -> Vector {
    Vector { x: v[0], y: v[1], z: v[2] }
}

fn height_at(data: &RSNavAreaData, x: f32, y: f32) -> f32 {
    if data.normal[2].abs() <= 0.0001 {
        return data.center[2];
    }

    data.center[2] - (data.normal[0] * (x - data.center[0]) + data.normal[1] * (y - data.center[1])) / data.normal[2]
}

fn closest_point(data: &RSNavAreaData, position: &Vector) -> Vector {
    let x = position.x.clamp(data.min[0], data.max[0]);
    let y = position.y.clamp(data.min[1], data.max[1]);

    Vector {
        x,
        y,
        z: height_at(data, x, y),
    }
}

impl CCSNavArea {
    pub(crate) fn host(&self) -> &host::NavArea {
        &self.0
    }

    #[track_caller]
    fn data(&self) -> RSNavAreaData {
        expect_api(self.0.data(), "nav_area")
    }

    /// Whether this area still belongs to the current loaded navigation mesh.
    pub fn is_valid(&self) -> bool {
        self.0.is_valid()
    }

    /// Returns the engine area ID, scoped to this map.
    pub fn id(&self) -> u32 {
        self.data().id
    }

    /// Returns the world-space area center.
    pub fn center(&self) -> Vector {
        vector(self.data().center)
    }

    /// Returns the area plane normal.
    pub fn normal(&self) -> Vector {
        vector(self.data().normal)
    }

    /// Returns the minimum world-space bounds.
    pub fn min(&self) -> Vector {
        vector(self.data().min)
    }

    /// Returns the maximum world-space bounds.
    pub fn max(&self) -> Vector {
        vector(self.data().max)
    }

    /// Returns X extent in world units.
    pub fn width(&self) -> f32 {
        let data = self.data();
        (data.max[0] - data.min[0]).abs()
    }

    /// Returns Y extent in world units, not vertical Z height.
    pub fn height(&self) -> f32 {
        let data = self.data();
        (data.max[1] - data.min[1]).abs()
    }

    /// Returns the area of the XY bounds in squared world units.
    pub fn area_2d(&self) -> f32 {
        let data = self.data();
        (data.max[0] - data.min[0]).abs() * (data.max[1] - data.min[1]).abs()
    }

    /// Sharp's default `z_tolerance` is 32 units.
    pub fn contains_point(&self, position: &Vector, z_tolerance: f32) -> bool {
        let data = self.data();
        position.x >= data.min[0]
            && position.x <= data.max[0]
            && position.y >= data.min[1]
            && position.y <= data.max[1]
            && (position.z - height_at(&data, position.x, position.y)).abs() <= z_tolerance
    }

    /// Tests XY containment and the box bottom against the area plane at all four corners.
    ///
    /// `z_tolerance` is in world units; this is not a full polygon collision query.
    pub fn contains_box(&self, mins: &Vector, maxs: &Vector, z_tolerance: f32) -> bool {
        let data = self.data();
        let min_x = mins.x.min(maxs.x);
        let max_x = mins.x.max(maxs.x);
        let min_y = mins.y.min(maxs.y);
        let max_y = mins.y.max(maxs.y);
        let bottom_z = mins.z.min(maxs.z);

        min_x >= data.min[0]
            && max_x <= data.max[0]
            && min_y >= data.min[1]
            && max_y <= data.max[1]
            && (bottom_z - height_at(&data, min_x, min_y)).abs() <= z_tolerance
            && (bottom_z - height_at(&data, min_x, max_y)).abs() <= z_tolerance
            && (bottom_z - height_at(&data, max_x, min_y)).abs() <= z_tolerance
            && (bottom_z - height_at(&data, max_x, max_y)).abs() <= z_tolerance
    }

    /// Tests XY overlap and plane height near the clamped box center.
    ///
    /// This bounds/plane test is an approximation, not a full polygon collision query.
    pub fn intersects_box(&self, mins: &Vector, maxs: &Vector, z_tolerance: f32) -> bool {
        let data = self.data();
        let min_x = mins.x.min(maxs.x);
        let max_x = mins.x.max(maxs.x);
        let min_y = mins.y.min(maxs.y);
        let max_y = mins.y.max(maxs.y);

        if max_x < data.min[0] || min_x > data.max[0] || max_y < data.min[1] || min_y > data.max[1] {
            return false;
        }

        let x = ((min_x + max_x) * 0.5).clamp(data.min[0], data.max[0]);
        let y = ((min_y + max_y) * 0.5).clamp(data.min[1], data.max[1]);
        let z = height_at(&data, x, y);

        z >= mins.z.min(maxs.z) - z_tolerance && z <= mins.z.max(maxs.z) + z_tolerance
    }

    /// Clamps XY to the area bounds and projects Z onto its plane.
    pub fn get_closest_point(&self, position: &Vector) -> Vector {
        closest_point(&self.data(), position)
    }

    /// Returns Euclidean distance to the projected closest point.
    pub fn get_distance_to_point(&self, position: &Vector) -> f32 {
        let point = self.get_closest_point(position);
        ((position.x - point.x).powi(2) + (position.y - point.y).powi(2) + (position.z - point.z).powi(2)).sqrt()
    }

    /// A maximum distance <= 0 disables the distance limit, matching Sharp.
    #[track_caller]
    pub fn get_closest_nav_area(position: &Vector, maximum_distance: f32) -> Option<Self> {
        Self::get_closest_nav_area_with_distance(position, maximum_distance).map(|(area, _)| area)
    }

    /// Finds the closest area and distance in world units; a nonpositive limit disables the distance bound.
    #[track_caller]
    pub fn get_closest_nav_area_with_distance(position: &Vector, maximum_distance: f32) -> Option<(Self, f32)> {
        expect_api(
            host::get_closest_nav_area([position.x, position.y, position.z], maximum_distance),
            "nav_mesh::get_closest_nav_area",
        )
        .map(|(area, distance)| (Self(area), distance))
    }

    /// Allocates a vector of current map area handles. Cache it per map rather than querying every frame.
    #[track_caller]
    pub fn get_all_nav_areas() -> Vec<Self> {
        expect_api(host::get_all_nav_areas(), "nav_mesh::get_all_nav_areas")
            .into_iter()
            .map(Self)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slope_projection_clamps_xy_and_handles_vertical_normals() {
        let mut data = RSNavAreaData {
            center: [0.0, 0.0, 10.0],
            normal: [-1.0, 0.0, 1.0],
            min: [-5.0, -5.0, 5.0],
            max: [5.0, 5.0, 15.0],
            ..Default::default()
        };
        let point = closest_point(
            &data,
            &Vector {
                x: 20.0,
                y: -10.0,
                z: 100.0,
            },
        );
        assert_eq!([point.x, point.y, point.z], [5.0, -5.0, 15.0]);
        assert_eq!(height_at(&data, -5.0, 0.0), 5.0);
        data.normal[2] = 0.0;
        assert_eq!(height_at(&data, 4.0, 0.0), 10.0);
    }
}
