//! Typed game hooks with entity and class targets.
//!
//! Use existing [`crate::listeners`] for damage, touch start/end, PostThink and user commands.
//! This catalog covers additional functions: entity inputs, weapon eligibility and weapon equip.
//! [`crate::native_functions::NativeFunction`] remains available for custom native signatures.
//!
//! [`HookTarget::Class`] names a schema class and includes its subclasses. [`HookTarget::Classname`]
//! matches an exact designer classname. Class/all subscriptions also cover future entities and
//! persist across maps. Entity subscriptions use full serial handles and are removed on deletion
//! and map end; a respawned pawn needs a new subscription. Weapon targets refer to the **pawn**,
//! not the controller or the weapon-services component.
//!
//! Callbacks run in registration order on the game thread. Keep the returned [`TypedHook`];
//! dropping it immediately disables dispatch, including during another callback. Captures remain
//! alive until in-flight dispatch finishes. Plugin unload removes even forgotten handles.
//! Native installation is asynchronous and can take a frame. No allocations or Rust calls are
//! needed to reject a target during native dispatch.
//!
//! In Pre, `Handled` blocks the original and Post; `Stop` also stops subsequent handlers.
//! A blocked boolean function returns false unless [`AcceptInputContext::set_return`] or
//! [`WeaponCanUseContext::set_return`] supplies another value. Setting a return value alone
//! overrides the result while allowing the original. Post can override a boolean result, but
//! cannot undo work already performed. `Stop` in Post only stops subsequent Source2Rust handlers.
//! KHook keeps the first return override at the strongest priority across Metamod consumers;
//! an equal-priority Post override does not replace a Pre override. Panics discard that callback's
//! return edit; side effects through other APIs cannot be rolled back. Input names, arguments and
//! entity handles are read-only. Use NativeFunction for unsafe argument rewriting.
//! Post callbacks are skipped if the target or weapon has been deleted by the original.
//!
//! ```no_run
//! use source2rust_cs2::{hooks::{HookPoint, HookTarget, HookMode, HookResult}, ApiError};
//! let hook = HookPoint::ACCEPT_INPUT.hook(HookTarget::Classname("logic_relay"), HookMode::Pre, |ctx| {
//!     if ctx.input().eq_ignore_ascii_case("Trigger") {
//!         ctx.set_return(false);
//!         return HookResult::Handled;
//!     }
//!     HookResult::Continue
//! })?;
//! // Keep `hook` in plugin state for as long as this rule should apply.
//! # Ok::<(), ApiError>(())
//! ```
//!
//! Contexts cannot be mixed between hook points:
//! ```compile_fail
//! use source2rust_cs2::hooks::*;
//! HookPoint::WEAPON_EQUIP.hook(HookTarget::All, HookMode::Pre,
//!     |_: &mut AcceptInputContext<'_>| HookResult::Continue);
//! ```

use std::{borrow::Cow, marker::PhantomData};

use source2rust_host::typed_hooks as host;

use crate::{
    ApiError,
    schema::{
        SchemaObject,
        enums::fieldtype_t,
        wrappers::{CBasePlayerWeapon, CCSPlayerPawn, CEntityInstance},
    },
};

pub use source2rust_host::events::entity_outputs::VariantValue;
pub use source2rust_host::{
    native_functions::{HookMode, HookResult},
    typed_hooks::{HookTarget, TypedHook},
};

/// A predefined game function. Its marker fixes the callback context at compile time.
#[derive(Clone, Copy)]
pub struct HookPoint<P> {
    _marker: PhantomData<fn() -> P>,
}

/// Type marker for the engine's entity input dispatcher.
#[derive(Clone, Copy, Debug)]
pub struct AcceptInput;

/// Type marker for weapon eligibility.
#[derive(Clone, Copy, Debug)]
pub struct WeaponCanUse;

/// Type marker for equipping a weapon.
#[derive(Clone, Copy, Debug)]
pub struct WeaponEquip;

macro_rules! point {
    ($marker:ident, $constant:ident, $id:ident, $context:ident, $doc:literal) => {
        impl HookPoint<$marker> {
            #[doc = $doc]
            pub const $constant: Self = Self { _marker: PhantomData };

            /// Registers a checked callback. Invalid entities/classes or unavailable functions return an error.
            pub fn hook<F>(self, target: HookTarget<'_>, mode: HookMode, callback: F) -> Result<TypedHook, ApiError>
            where
                F: Fn(&mut $context<'_>) -> HookResult + 'static,
            {
                host::hook(source2rust_abi::$id, target, mode, move |call| callback(&mut $context(call)))
            }
        }
    };
}

point!(
    AcceptInput,
    ACCEPT_INPUT,
    TYPED_HOOK_ACCEPT_INPUT,
    AcceptInputContext,
    "Entity input dispatch, including engine-queued map I/O."
);
point!(
    WeaponCanUse,
    WEAPON_CAN_USE,
    TYPED_HOOK_WEAPON_CAN_USE,
    WeaponCanUseContext,
    "Whether a pawn can use a weapon. Distinct from item acquisition listeners."
);
point!(
    WeaponEquip,
    WEAPON_EQUIP,
    TYPED_HOOK_WEAPON_EQUIP,
    WeaponEquipContext,
    "Equipping a weapon on a pawn; Pre can block the operation."
);

/// Borrowed entity input context. Values cannot outlive the callback.
pub struct AcceptInputContext<'a>(host::HookCall<'a>);

impl AcceptInputContext<'_> {
    /// The target entity as a checked, serial-handle-backed wrapper.
    pub fn entity(&self) -> CEntityInstance {
        CEntityInstance::new(SchemaObject::from_entity(self.0.entity()))
    }

    /// Input name, borrowing engine text when it is UTF-8.
    pub fn input(&self) -> Cow<'_, str> {
        self.0.input()
    }

    /// Activator, if supplied and valid when input dispatch began.
    /// It can become invalid if another operation removes it.
    pub fn activator(&self) -> Option<CEntityInstance> {
        entity(self.0.activator())
    }

    /// Caller, if supplied and valid when input dispatch began.
    pub fn caller(&self) -> Option<CEntityInstance> {
        entity(self.0.caller())
    }

    /// Reads the input value with the same checked conversions as entity-output variants.
    pub fn value<T: VariantValue>(&self) -> Result<T, ApiError> {
        self.0.value()
    }

    /// Native type of the input variant.
    pub fn value_type(&self) -> Result<fieldtype_t, ApiError> {
        self.0.value_type().map(|kind| fieldtype_t(kind as u8))
    }

    /// Whether this runs before or after engine processing.
    pub fn mode(&self) -> HookMode {
        self.0.mode()
    }

    /// Result in Post, or a result explicitly written by an earlier Pre callback.
    pub fn return_value(&self) -> Option<bool> {
        self.0.return_value()
    }

    /// Overrides the result. Return Handled/Stop in Pre to also block processing.
    pub fn set_return(&mut self, result: bool) {
        self.0.set_return(result);
    }
}

fn entity(handle: i32) -> Option<CEntityInstance> {
    (handle != -1).then(|| CEntityInstance::new(SchemaObject::from_entity(handle)))
}

/// Borrowed weapon eligibility context.
pub struct WeaponCanUseContext<'a>(host::HookCall<'a>);

/// Borrowed weapon equip context.
pub struct WeaponEquipContext<'a>(host::HookCall<'a>);

macro_rules! weapon_context {
    ($context:ident) => {
        impl $context<'_> {
            /// Pawn whose weapon-services method is being called.
            pub fn pawn(&self) -> CCSPlayerPawn {
                CCSPlayerPawn::new(SchemaObject::from_entity(self.0.entity()))
            }

            /// Weapon being considered or equipped.
            pub fn weapon(&self) -> CBasePlayerWeapon {
                CBasePlayerWeapon::new(SchemaObject::from_entity(self.0.other()))
            }

            /// Whether this runs before or after engine processing.
            pub fn mode(&self) -> HookMode {
                self.0.mode()
            }
        }
    };
}

weapon_context!(WeaponCanUseContext);
weapon_context!(WeaponEquipContext);

impl WeaponCanUseContext<'_> {
    /// Result in Post, or a result explicitly written by an earlier Pre callback.
    pub fn return_value(&self) -> Option<bool> {
        self.0.return_value()
    }

    /// Overrides eligibility. Return Handled/Stop in Pre to skip the engine check.
    pub fn set_return(&mut self, result: bool) {
        self.0.set_return(result);
    }
}
