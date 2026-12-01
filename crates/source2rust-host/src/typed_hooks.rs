//! Checked, game-thread-only subscriptions to the optional typed game hook interface.

use std::{
    borrow::Cow,
    ffi::c_void,
    marker::PhantomData,
    panic::{AssertUnwindSafe, catch_unwind},
    rc::Rc,
};

use crate::{
    ApiError,
    events::entity_outputs::{Variant, VariantValue},
    host,
    native_functions::{HookMode, HookResult},
};
use source2rust_abi::*;

/// Scope of a game hook. Entity values are full handles, including the serial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookTarget<'a> {
    /// All compatible entities.
    All,
    /// One currently live entity; automatically removed on deletion or map end.
    Entity(i32),
    /// A schema class, including derived classes, for example `CCSPlayerPawn`.
    Class(&'a str),
    /// An exact engine designer classname, for example `logic_relay`. No wildcard matching.
    Classname(&'a str),
}

/// An owned subscription. Drop disables the callback immediately; native removal is deferred outside dispatch.
#[must_use = "dropping the handle removes the hook"]
pub struct TypedHook {
    id: u64,
    _local: PhantomData<Rc<()>>,
}

impl TypedHook {
    /// Removes the subscription. False means it was already removed, for example with its entity.
    pub fn unhook(mut self) -> Result<bool, ApiError> {
        let remove = host::typed_hook_api()?.unhook.ok_or(ApiError::FunctionNotAvailable)?;
        let id = std::mem::take(&mut self.id);
        Ok(unsafe { remove(id) })
    }
}

impl Drop for TypedHook {
    fn drop(&mut self) {
        if self.id != 0
            && let Ok(api) = host::typed_hook_api()
            && let Some(remove) = api.unhook
        {
            unsafe { remove(self.id) };
        }
    }
}

/// Borrowed, validated native callback data. Prefer the game facade's distinct context types.
pub struct HookCall<'a> {
    raw: &'a mut RSTypedHookCall,
    _local: PhantomData<Rc<()>>,
}

impl HookCall<'_> {
    pub fn entity(&self) -> i32 {
        self.raw.entity
    }

    pub fn other(&self) -> i32 {
        self.raw.other
    }

    pub fn activator(&self) -> i32 {
        self.raw.activator
    }

    pub fn caller(&self) -> i32 {
        self.raw.caller
    }

    pub fn input(&self) -> Cow<'_, str> {
        unsafe { crate::string_from_c_ptr(self.raw.input) }
    }

    pub fn mode(&self) -> HookMode {
        if self.raw.post { HookMode::Post } else { HookMode::Pre }
    }

    pub fn return_value(&self) -> Option<bool> {
        (self.raw.post || self.raw.result_changed).then_some(self.raw.result)
    }

    pub fn set_return(&mut self, value: bool) {
        self.raw.result = value;
        self.raw.result_changed = true;
    }

    pub fn value<T: VariantValue>(&self) -> Result<T, ApiError> {
        if self.raw.value.is_null() {
            return Err(ApiError::EntityOperationFailed);
        }

        unsafe { Variant::borrowed(self.raw.value.cast_mut()) }.get()
    }

    pub fn value_type(&self) -> Result<i32, ApiError> {
        if self.raw.value.is_null() {
            return Err(ApiError::EntityOperationFailed);
        }

        unsafe { Variant::borrowed(self.raw.value.cast_mut()) }.field_type()
    }
}

#[doc(hidden)]
pub fn hook<F>(point: u32, target: HookTarget<'_>, mode: HookMode, callback: F) -> Result<TypedHook, ApiError>
where
    F: Fn(HookCall<'_>) -> HookResult + 'static,
{
    let register = host::typed_hook_api()?.hook.ok_or(ApiError::FunctionNotAvailable)?;

    let (target, entity, class) = match target {
        HookTarget::All => (HOOK_TARGET_ALL, -1, ""),
        HookTarget::Entity(handle) => (HOOK_TARGET_ENTITY, handle, ""),
        HookTarget::Class(name) => (HOOK_TARGET_CLASS, -1, name),
        HookTarget::Classname(name) => (HOOK_TARGET_CLASSNAME, -1, name),
    };

    host::with_c_str(class, |name| {
        let data = Box::into_raw(Box::new(callback)).cast();
        let id = unsafe {
            register(
                point,
                target,
                entity,
                name.as_ptr(),
                mode == HookMode::Post,
                data,
                dispatch::<F>,
                release::<F>,
            )
        };

        if id == 0 {
            unsafe { release::<F>(data) };
            return Err(ApiError::NativeFunctionFailed);
        }

        Ok(TypedHook { id, _local: PhantomData })
    })
}

unsafe extern "C" fn dispatch<F>(data: *mut c_void, raw: *mut RSTypedHookCall) -> i32
where
    F: Fn(HookCall<'_>) -> HookResult,
{
    let callback = unsafe { &*data.cast::<F>() };
    let raw = unsafe { &mut *raw };
    let before = *raw;

    match catch_unwind(AssertUnwindSafe(|| callback(HookCall { raw, _local: PhantomData }))) {
        Ok(action) => action as i32,
        Err(error) => {
            *raw = before;

            let _ = host::log(LOG_ERROR, &format!("Typed hook panicked: {}", crate::panic_message(error.as_ref())));

            HOOK_CONTINUE
        }
    }
}

unsafe extern "C" fn release<F>(data: *mut c_void) {
    if let Err(error) = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(data.cast::<F>())) })) {
        let _ = host::log(
            LOG_ERROR,
            &format!("Typed hook cleanup panicked: {}", crate::panic_message(error.as_ref())),
        );
    }
}

#[doc(hidden)]
pub fn clear_plugin(owner: usize) {
    if let Ok(api) = host::typed_hook_api()
        && let Some(clear) = api.clear_plugin
    {
        unsafe { clear(owner) };
    }
}
