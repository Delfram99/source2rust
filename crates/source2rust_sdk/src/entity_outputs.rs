//! Entity outputs support exact class/output names and `"*"` in either position.
//! Hooks default to Pre. Handled blocks the output; Stop also skips remaining Pre handlers.
//! Post runs after the original output and ignores the returned Action.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[entity_output_hook("*", "OnPressed")]
//! fn on_pressed(
//!     _output: CEntityIOOutput<'_>, name: &str,
//!     activator: Option<wrappers::CEntityInstance>, caller: Option<wrappers::CEntityInstance>,
//!     value: CVariant<'_>, delay: f32,
//! ) -> Action {
//!     info!("{name}: activator={activator:?}, caller={caller:?}, type={:?}, delay={delay}", value.field_type());
//!     Action::Continue
//! }
//! ```

use std::borrow::Cow;

use source2rust_host::events::entity_outputs as host;
use source2rust_host::schema::SchemaObject;

use crate::expect_api;
use crate::schema::{enums::fieldtype_t, wrappers::CEntityInstance};

pub use host::{EntityOutputHook, VariantValue};

#[derive(Clone, Copy)]
pub struct CEntityIOOutput<'a>(host::EntityOutput<'a>);

impl<'a> From<host::EntityOutput<'a>> for CEntityIOOutput<'a> {
    fn from(value: host::EntityOutput<'a>) -> Self {
        Self(value)
    }
}

impl<'a> CEntityIOOutput<'a> {
    pub fn name(&self) -> Cow<'a, str> {
        self.0.name()
    }

    pub fn class_name(&self) -> Cow<'a, str> {
        self.0.class_name()
    }

    pub fn address(&self) -> usize {
        self.0.address()
    }

    pub fn delay(&self) -> f32 {
        self.0.delay()
    }

    pub fn activator(&self) -> Option<CEntityInstance> {
        entity(self.0.activator())
    }

    pub fn caller(&self) -> Option<CEntityInstance> {
        entity(self.0.caller())
    }
}

fn entity(handle: i32) -> Option<CEntityInstance> {
    (handle != -1).then(|| CEntityInstance::new(SchemaObject::from_entity(handle)))
}

/// A variant borrowed for the duration of an entity output callback.
/// Scalar access requires the matching field type; strings support FIELD_STRING and FIELD_CSTRING.
pub struct CVariant<'a>(host::Variant<'a>);

impl<'a> From<host::Variant<'a>> for CVariant<'a> {
    fn from(value: host::Variant<'a>) -> Self {
        Self(value)
    }
}

impl CVariant<'_> {
    #[track_caller]
    pub fn field_type(&self) -> fieldtype_t {
        fieldtype_t(expect_api(self.0.field_type(), "variant.field_type") as u8)
    }

    /// Supports i32, u32, f32, bool, and String.
    #[track_caller]
    pub fn get<T: VariantValue>(&self) -> T {
        expect_api(self.0.get(), "variant.get")
    }

    #[track_caller]
    pub fn set<T: VariantValue>(&mut self, value: T) {
        expect_api(self.0.set(value), "variant.set");
    }

    #[track_caller]
    pub fn set_string(&mut self, value: &str) {
        expect_api(self.0.set_string(value), "variant.set_string");
    }
}
