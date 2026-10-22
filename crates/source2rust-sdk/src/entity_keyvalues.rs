//! KV3-backed entity spawn parameters. Values are copied into engine-owned storage.
//! Drop releases this object's reference, including when a callback panics.
//!
//! ```no_run
//! use source2rust_sdk::{prelude::*, schema::{Vector, QAngle}};
//!
//! let mut keys = EntityKeyValues::new();
//! keys.set_string("targetname", "example_button");
//! keys.set_string("model", "models/example/button.vmdl"); // Precache the model first.
//! keys.set_vector("origin", Vector { x: 0.0, y: 0.0, z: 64.0 });
//! keys.set_angle("angles", QAngle::default());
//! keys.set_float("wait", 0.0);
//! // Pass these values to the entity spawn operation in your game SDK.
//! ```

use std::ffi::c_void;

use source2rust_host::{entity_keyvalues as host, expect_api};

use crate::schema::{Color, EntityHandle, Matrix3x4, QAngle, Quaternion, StringToken, Vector, Vector2D, Vector4D};

pub struct EntityKeyValues(host::EntityKeyValues);

macro_rules! value_methods {
    ($get:ident, $set:ident, $ty:ty) => {
        #[track_caller]
        pub fn $get(&self, key: &str, default: $ty) -> $ty {
            expect_api(self.0.$get(key, default), concat!("entity_keyvalues::", stringify!($get)))
        }

        #[track_caller]
        pub fn $set(&mut self, key: &str, value: $ty) {
            expect_api(self.0.$set(key, value), concat!("entity_keyvalues::", stringify!($set)));
        }
    };
}

macro_rules! component_methods {
    ($get:ident, $set:ident, $ty:ident, $($field:ident),+) => {
        #[track_caller]
        pub fn $get(&self, key: &str, default: $ty) -> $ty {
            let [$($field),+] = expect_api(self.0.$get(key, [$(default.$field),+]), concat!("entity_keyvalues::", stringify!($get)));
            $ty { $($field),+ }
        }

        #[track_caller]
        pub fn $set(&mut self, key: &str, value: $ty) {
            expect_api(self.0.$set(key, [$(value.$field),+]), concat!("entity_keyvalues::", stringify!($set)));
        }
    };
}

impl EntityKeyValues {
    /// Borrows the host object for game-specific spawn operations.
    #[doc(hidden)]
    pub fn as_host(&self) -> &host::EntityKeyValues {
        &self.0
    }

    #[track_caller]
    pub fn new() -> Self {
        Self(expect_api(host::EntityKeyValues::new(), "entity_keyvalues::new"))
    }

    #[track_caller]
    pub fn has_value(&self, key: &str) -> bool {
        expect_api(self.0.has_value(key), "entity_keyvalues::has_value")
    }

    #[track_caller]
    pub fn get_string(&self, key: &str, default: &str) -> String {
        expect_api(self.0.get_string(key, default), "entity_keyvalues::get_string")
    }

    #[track_caller]
    pub fn set_string(&mut self, key: &str, value: &str) {
        expect_api(self.0.set_string(key, value), "entity_keyvalues::set_string");
    }

    value_methods!(get_bool, set_bool, bool);
    value_methods!(get_int, set_int, i32);
    value_methods!(get_uint, set_uint, u32);
    value_methods!(get_int64, set_int64, i64);
    value_methods!(get_uint64, set_uint64, u64);
    value_methods!(get_float, set_float, f32);
    value_methods!(get_double, set_double, f64);
    value_methods!(get_ptr, set_ptr, *mut c_void);
    component_methods!(get_vector, set_vector, Vector, x, y, z);
    component_methods!(get_vector2d, set_vector2d, Vector2D, x, y);
    component_methods!(get_vector4d, set_vector4d, Vector4D, x, y, z, w);
    component_methods!(get_quaternion, set_quaternion, Quaternion, x, y, z, w);
    component_methods!(get_angle, set_angle, QAngle, x, y, z);
    component_methods!(get_color, set_color, Color, r, g, b, a);

    #[track_caller]
    pub fn get_string_token(&self, key: &str, default: StringToken) -> StringToken {
        StringToken(expect_api(
            self.0.get_string_token(key, default.0),
            "entity_keyvalues::get_string_token",
        ))
    }

    #[track_caller]
    pub fn set_string_token(&mut self, key: &str, value: StringToken) {
        expect_api(self.0.set_string_token(key, value.0), "entity_keyvalues::set_string_token");
    }

    #[track_caller]
    pub fn get_entity_handle<T>(&self, key: &str, default: EntityHandle<T>) -> EntityHandle<T> {
        EntityHandle::new(expect_api(
            self.0.get_entity_handle(key, default.value()),
            "entity_keyvalues::get_entity_handle",
        ))
    }

    #[track_caller]
    pub fn set_entity_handle<T>(&mut self, key: &str, value: EntityHandle<T>) {
        expect_api(self.0.set_entity_handle(key, value.value()), "entity_keyvalues::set_entity_handle");
    }

    #[track_caller]
    pub fn get_matrix3x4(&self, key: &str, default: Matrix3x4) -> Matrix3x4 {
        Matrix3x4(expect_api(self.0.get_matrix3x4(key, default.0), "entity_keyvalues::get_matrix3x4"))
    }

    #[track_caller]
    pub fn set_matrix3x4(&mut self, key: &str, value: Matrix3x4) {
        expect_api(self.0.set_matrix3x4(key, value.0), "entity_keyvalues::set_matrix3x4");
    }
}

impl Default for EntityKeyValues {
    fn default() -> Self {
        Self::new()
    }
}
