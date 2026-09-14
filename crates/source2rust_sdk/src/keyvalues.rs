//! Native KeyValues (KV1) trees. The root owns its children and frees them when dropped.
//! `find_key` borrows a child; `make_copy` creates an independent tree.
//! Pass an empty key name to read or write the current node's value.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! let mut settings = KeyValues::new("settings");
//! settings.set_int("health", 100);
//! settings.set_bool("enabled", true);
//! settings.find_or_create_key("display").set_string("title", "Hello");
//! let health = settings.get_int("health", 0);
//!
//! let mut extra = KeyValues::new("extra");
//! extra.set_float("scale", 0.5);
//! settings.add_sub_key(extra);
//!
//! let mut cursor = settings.first_sub_key();
//! while let Some(key) = cursor {
//!     info!("Key: {}", key.name());
//!     cursor = key.next_key();
//! }
//! ```
//!
//! A borrowed child cannot outlive its root or survive clearing the parent:
//!
//! ```compile_fail
//! use source2rust_sdk::prelude::*;
//! let mut root = KeyValues::new("root");
//! let child = root.create_key("child");
//! root.clear();
//! let name = child.name();
//! ```

use std::ffi::c_void;

use source2rust_abi::S2RColor;
use source2rust_host::{expect_api, keyvalues as host};

use crate::schema::Color;

pub struct KeyValues(host::KeyValues);
pub struct KeyValuesRef<'a>(host::KeyValuesRef<'a>);

impl KeyValues {
    #[track_caller]
    pub fn new(name: &str) -> Self {
        Self(expect_api(host::KeyValues::new(name), "keyvalues::new"))
    }
}

impl<'a> KeyValuesRef<'a> {
    /// Advances to the next sibling, releasing the current borrow.
    #[track_caller]
    pub fn next_key(self) -> Option<Self> {
        expect_api(self.0.next_key(), "keyvalues::next_key").map(Self)
    }
}

macro_rules! value_methods {
    ($get:ident, $set:ident, $ty:ty) => {
        #[track_caller]
        pub fn $get(&self, key: &str, default: $ty) -> $ty {
            expect_api(self.0.$get(key, default), concat!("keyvalues::", stringify!($get)))
        }

        #[track_caller]
        pub fn $set(&mut self, key: &str, value: $ty) {
            expect_api(self.0.$set(key, value), concat!("keyvalues::", stringify!($set)));
        }
    };
}

macro_rules! node_methods {
    () => {
        #[track_caller]
        pub fn make_copy(&self) -> KeyValues {
            KeyValues(expect_api(self.0.make_copy(), "keyvalues::make_copy"))
        }

        #[track_caller]
        pub fn clear(&mut self) {
            expect_api(self.0.clear(), "keyvalues::clear");
        }

        #[track_caller]
        pub fn name(&self) -> String {
            expect_api(self.0.name(), "keyvalues::name")
        }

        #[track_caller]
        pub fn set_name(&mut self, name: &str) {
            expect_api(self.0.set_name(name), "keyvalues::set_name");
        }

        #[track_caller]
        pub fn find_key(&mut self, name: &str) -> Option<KeyValuesRef<'_>> {
            expect_api(self.0.find_key(name), "keyvalues::find_key").map(KeyValuesRef)
        }

        /// Reuses an existing key, or creates the requested path.
        #[track_caller]
        pub fn find_or_create_key(&mut self, name: &str) -> KeyValuesRef<'_> {
            KeyValuesRef(expect_api(self.0.find_or_create_key(name), "keyvalues::find_or_create_key"))
        }

        /// Appends a new child, even when another child has the same name.
        #[track_caller]
        pub fn create_key(&mut self, name: &str) -> KeyValuesRef<'_> {
            KeyValuesRef(expect_api(self.0.create_key(name), "keyvalues::create_key"))
        }

        /// Creates a child with the next available integer name.
        #[track_caller]
        pub fn create_new_key(&mut self) -> KeyValuesRef<'_> {
            KeyValuesRef(expect_api(self.0.create_new_key(), "keyvalues::create_new_key"))
        }

        /// Transfers ownership of the entire supplied tree to this node.
        #[track_caller]
        pub fn add_sub_key(&mut self, key: KeyValues) {
            expect_api(self.0.add_sub_key(key.0), "keyvalues::add_sub_key");
        }

        /// Includes both sections and leaf values, in engine order.
        #[track_caller]
        pub fn first_sub_key(&mut self) -> Option<KeyValuesRef<'_>> {
            expect_api(self.0.first_sub_key(), "keyvalues::first_sub_key").map(KeyValuesRef)
        }

        #[track_caller]
        pub fn is_empty(&self, key: &str) -> bool {
            expect_api(self.0.is_empty(key), "keyvalues::is_empty")
        }

        value_methods!(get_int, set_int, i32);
        value_methods!(get_float, set_float, f32);
        value_methods!(get_bool, set_bool, bool);
        value_methods!(get_ptr, set_ptr, *mut c_void);

        #[track_caller]
        pub fn get_color(&self, key: &str, default: Color) -> Color {
            let value = expect_api(
                self.0.get_color(
                    key,
                    S2RColor {
                        r: default.r,
                        g: default.g,
                        b: default.b,
                        a: default.a,
                    },
                ),
                "keyvalues::get_color",
            );
            Color {
                r: value.r,
                g: value.g,
                b: value.b,
                a: value.a,
            }
        }

        #[track_caller]
        pub fn set_color(&mut self, key: &str, value: Color) {
            expect_api(
                self.0.set_color(
                    key,
                    S2RColor {
                        r: value.r,
                        g: value.g,
                        b: value.b,
                        a: value.a,
                    },
                ),
                "keyvalues::set_color",
            );
        }

        #[track_caller]
        pub fn get_string(&self, key: &str, default: &str) -> String {
            expect_api(self.0.get_string(key, default), "keyvalues::get_string")
        }

        #[track_caller]
        pub fn set_string(&mut self, key: &str, value: &str) {
            expect_api(self.0.set_string(key, value), "keyvalues::set_string");
        }
    };
}

impl KeyValues {
    node_methods!();
}

impl KeyValuesRef<'_> {
    node_methods!();
}
