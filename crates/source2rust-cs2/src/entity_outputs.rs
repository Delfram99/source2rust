//! Entity outputs support exact class/output names and `"*"` in either position.
//! Hooks default to Pre. Handled blocks the output; Stop also skips remaining Pre handlers.
//! Post runs after the original output and ignores the returned Action.
//! The wildcard is a whole name: `"*"` matches every name, but `"prop_*"` is not
//! a prefix pattern here. Names are matched as stored by the engine.
//!
//! # Example
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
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
//!
//! # Modify a variant
//!
//! The callback's [`CVariant`] borrows the engine value. Choose its accessor from
//! [`CVariant::field_type`]; a wrong type panics rather than performing an arbitrary
//! conversion. Changing a Pre variant affects the pending output immediately.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//! use schema::enums::fieldtype_t;
//!
//! #[entity_output_hook("math_counter", "OutValue")]
//! fn clamp_value(
//!     _output: CEntityIOOutput<'_>, _name: &str,
//!     _activator: Option<wrappers::CEntityInstance>,
//!     _caller: Option<wrappers::CEntityInstance>,
//!     mut value: CVariant<'_>, _delay: f32,
//! ) -> Action {
//!     if value.field_type() == fieldtype_t::FIELD_FLOAT32 {
//!         let original = value.get::<f32>();
//!         if original < 0.0 {
//!             value.set(0.0_f32);
//!             return Action::Changed;
//!         }
//!     }
//!     Action::Continue
//! }
//! ```
//!
//! # Registration and lifetime
//!
//! To register `clamp_value` in [`on_load`](crate#register-handlers-in-on_load), remove
//! `#[entity_output_hook(...)]` from the example above and call
//! `register_entity_output!("math_counter", "OutValue", clamp_value)`.
//! The hook stays active until plugin unload or [`EntityOutputHook::unregister`].
//!
//! Output and variant values are callback-scoped. Post means the engine output
//! method ran, not that delayed target inputs already executed. A blocked output
//! does not produce a Post notification. Engine access requires the game thread.

use std::borrow::Cow;

use source2rust_host::events::entity_outputs as host;
use source2rust_host::schema::SchemaObject;

use crate::expect_api;
use crate::schema::{enums::fieldtype_t, wrappers::CEntityInstance};

pub use host::{EntityOutputHook, VariantValue};

/// An entity I/O output borrowed for one hook callback.
#[derive(Clone, Copy)]
pub struct CEntityIOOutput<'a>(host::EntityOutput<'a>);

impl<'a> From<host::EntityOutput<'a>> for CEntityIOOutput<'a> {
    fn from(value: host::EntityOutput<'a>) -> Self {
        Self(value)
    }
}

impl<'a> CEntityIOOutput<'a> {
    /// Returns the output name, borrowing engine text where possible.
    pub fn name(&self) -> Cow<'a, str> {
        self.0.name()
    }

    /// Returns the caller's engine class name.
    pub fn class_name(&self) -> Cow<'a, str> {
        self.0.class_name()
    }

    /// Returns the opaque native output address for diagnostics, not a persistent identifier.
    pub fn address(&self) -> usize {
        self.0.address()
    }

    /// Returns the output delay in seconds.
    pub fn delay(&self) -> f32 {
        self.0.delay()
    }

    /// Returns a checked path for the activator handle, if present.
    pub fn activator(&self) -> Option<CEntityInstance> {
        entity(self.0.activator())
    }

    /// Returns a checked path for the caller handle, if present.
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
    /// Returns the engine variant type used to choose an appropriate getter.
    #[track_caller]
    pub fn field_type(&self) -> fieldtype_t {
        fieldtype_t(expect_api(self.0.field_type(), "variant.field_type") as u8)
    }

    /// Supports i32, u32, f32, bool, and String.
    #[track_caller]
    pub fn get<T: VariantValue>(&self) -> T {
        expect_api(self.0.get(), "variant.get")
    }

    /// Writes a supported variant value; use a Pre hook to affect the pending output.
    #[track_caller]
    pub fn set<T: VariantValue>(&mut self, value: T) {
        expect_api(self.0.set(value), "variant.set");
    }

    /// Copies a string into this borrowed variant; use a Pre hook to affect the output.
    #[track_caller]
    pub fn set_string(&mut self, value: &str) {
        expect_api(self.0.set_string(value), "variant.set_string");
    }
}
