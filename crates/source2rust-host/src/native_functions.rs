//! Typed calls and KHook subscriptions for scalar native x64 functions.
//!
//! Function addresses, vtables, signatures and pointee lifetimes are unsafe
//! contracts. Registration and calls run on the game thread. Engine-worker calls
//! bypass plugin callbacks. No additional detour library is loaded by a plugin.

use std::ffi::c_void;
use std::marker::PhantomData;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use source2rust_abi::{LOG_ERROR, NATIVE_MAX_ARGUMENTS, S2RNativeCall, S2RNativeType, S2RNativeValue};

use crate::{ApiError, host};

/// Which part of a native call to observe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookMode {
    /// Before the original; parameters and return value can be changed.
    Pre,
    /// After the original; the result can be changed. Skipped when the original was blocked.
    Post,
}

/// Scope of a virtual slot subscription. The vtable is shared even for an instance filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualScope {
    Instance,
    Vtable,
}

/// Controls the Source2Rust callback chain for this function.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookResult {
    /// Continue the chain and original call. Explicit parameter/result writes still apply.
    Continue = source2rust_abi::HOOK_CONTINUE,
    /// Continue after editing parameters or the result.
    Changed = source2rust_abi::HOOK_CHANGED,
    /// In Pre, block the original and Post callbacks; remaining Pre callbacks still run.
    Handled = source2rust_abi::HOOK_HANDLED,
    /// Also stop remaining Source2Rust callbacks in this phase.
    Stop = source2rust_abi::HOOK_STOP,
}

/// Prepared native function signature, shared by clones. Game-thread-only.
/// Hooks keep the function alive. The final handle release removes its subscriptions.
pub struct NativeFunction<A, R> {
    handle: Rc<FunctionHandle>,
    _types: PhantomData<(A, R)>,
}

impl<A, R> Clone for NativeFunction<A, R> {
    fn clone(&self) -> Self {
        Self {
            handle: self.handle.clone(),
            _types: PhantomData,
        }
    }
}

impl<A: NativeArguments, R: NativeValue> NativeFunction<A, R> {
    /// Prepares an address once. Conflicting signatures for an existing address are rejected.
    ///
    /// # Safety
    /// Address must identify a live non-variadic function with exactly this x64 C ABI.
    /// C++ instance methods take their adjusted `this` pointer as the first parameter.
    /// Only scalars/pointers are supported, not structs by value or C++ exceptions.
    pub unsafe fn from_address(address: *mut c_void) -> Result<Self, ApiError> {
        let create = host::native_function_api()?.create.ok_or(ApiError::FunctionNotAvailable)?;
        let handle = unsafe { create(address, A::TYPES.as_ptr(), A::TYPES.len(), R::TYPE) };
        if handle == 0 {
            return Err(ApiError::NativeFunctionFailed);
        }
        Ok(Self {
            handle: Rc::new(FunctionHandle(handle)),
            _types: PhantomData,
        })
    }

    /// Prepares a virtual slot shared by every instance using this vtable.
    ///
    /// # Safety
    /// Vtable must contain `index + 1` entries. The selected method must satisfy
    /// `from_address`'s signature contract; use the correct subobject for multiple inheritance.
    /// The vtable and native module must remain mapped until Metamod shuts down.
    pub unsafe fn from_vtable(vtable: *const *mut c_void, index: usize) -> Result<Self, ApiError> {
        unsafe { Self::prepare_virtual(vtable.cast_mut(), index, std::ptr::null_mut()) }
    }

    /// Uses `KHook::SetupVirtualHook` to intercept the vtable slot. Include `this` first in `A`.
    /// `Instance` filters callbacks and explicit calls by the supplied subobject address.
    ///
    /// # Safety
    /// The object must expose the selected vtable slot with exactly this scalar/pointer ABI.
    /// Use the adjusted subobject for multiple inheritance. Keep the vtable and native module
    /// mapped until Metamod shuts down, and the instance alive while its subscription is active.
    /// Address reuse is not tracked; remove an instance subscription before destroying its object.
    pub unsafe fn from_virtual(object: *mut c_void, index: usize, scope: VirtualScope) -> Result<Self, ApiError> {
        if object.is_null() {
            return Err(ApiError::NativeFunctionFailed);
        }
        let vtable = unsafe { *object.cast::<*mut *mut c_void>() };
        let instance = if scope == VirtualScope::Instance {
            object
        } else {
            std::ptr::null_mut()
        };
        unsafe { Self::prepare_virtual(vtable, index, instance) }
    }

    unsafe fn prepare_virtual(vtable: *mut *mut c_void, index: usize, instance: *mut c_void) -> Result<Self, ApiError> {
        let create = host::native_function_api()?.create_virtual.ok_or(ApiError::FunctionNotAvailable)?;
        let handle = unsafe { create(vtable, index, instance, A::TYPES.as_ptr(), A::TYPES.len(), R::TYPE) };
        if handle == 0 {
            return Err(ApiError::NativeFunctionFailed);
        }
        Ok(Self {
            handle: Rc::new(FunctionHandle(handle)),
            _types: PhantomData,
        })
    }

    /// Invokes the function through its installed hooks.
    ///
    /// # Safety
    /// The function must remain loaded and every argument must satisfy its native
    /// contract. In particular pointers, ownership, entity validity and reentrancy are unchecked.
    pub unsafe fn invoke(&self, arguments: A) -> Result<R, ApiError> {
        unsafe { self.call(arguments, false) }
    }

    /// Invokes the original implementation, bypassing KHook hooks.
    ///
    /// # Safety
    /// Same requirements as `invoke`. Bypassing hooks must not violate engine invariants.
    pub unsafe fn invoke_original(&self, arguments: A) -> Result<R, ApiError> {
        unsafe { self.call(arguments, true) }
    }

    /// Registers a callback in insertion order. Keep its handle; dropping it unhooks.
    /// Panics are caught and edits from the panicking callback are discarded.
    /// Installation uses KHook's asynchronous queue and may complete after this returns.
    ///
    /// # Safety
    /// The function must remain loaded until Metamod shuts down: KHook retains
    /// shared detour infrastructure after subscriptions are removed. Callback edits,
    /// pointer lifetimes, blocking and recursive calls must obey the target's engine contract.
    /// Blocking a non-void function without setting a result returns its zero value.
    pub unsafe fn hook<F>(&self, mode: HookMode, callback: F) -> Result<NativeHook, ApiError>
    where
        F: Fn(&mut HookContext<'_, A, R>) -> HookResult + 'static,
    {
        let register = host::native_function_api()?.hook.ok_or(ApiError::FunctionNotAvailable)?;
        let data = Box::into_raw(Box::new(callback)).cast();
        let id = unsafe { register(self.handle.0, mode == HookMode::Post, data, dispatch::<A, R, F>, release::<F>) };
        if id == 0 {
            unsafe { release::<F>(data) };
            return Err(ApiError::NativeFunctionFailed);
        }
        Ok(NativeHook {
            id,
            _function: self.handle.clone(),
        })
    }

    unsafe fn call(&self, arguments: A, bypass: bool) -> Result<R, ApiError> {
        let invoke = host::native_function_api()?.invoke.ok_or(ApiError::FunctionNotAvailable)?;
        let values = arguments.encode();
        let mut result = S2RNativeValue::default();
        if unsafe { invoke(self.handle.0, values.as_ptr(), &mut result, bypass) } {
            Ok(R::decode(result))
        } else {
            Err(ApiError::NativeFunctionFailed)
        }
    }
}

/// RAII native subscription. Dropping it disables dispatch immediately, including
/// within another callback. Closure cleanup waits for an in-flight callback to finish.
pub struct NativeHook {
    id: u64,
    _function: Rc<FunctionHandle>,
}

impl NativeHook {
    /// Removes this subscription. Other subscriptions are unaffected.
    pub fn unhook(mut self) -> Result<bool, ApiError> {
        let remove = host::native_function_api()?.unhook.ok_or(ApiError::FunctionNotAvailable)?;
        let id = std::mem::take(&mut self.id);
        Ok(unsafe { remove(id) })
    }
}

impl Drop for NativeHook {
    fn drop(&mut self) {
        if self.id != 0
            && let Ok(api) = host::native_function_api()
            && let Some(remove) = api.unhook
        {
            unsafe { remove(self.id) };
        }
    }
}

/// A borrowed invocation; it cannot escape the callback or be sent to another thread.
pub struct HookContext<'a, A, R> {
    frame: &'a mut S2RNativeCall,
    _types: PhantomData<(A, R, Rc<()>)>,
}

impl<A: NativeArguments, R: NativeValue> HookContext<'_, A, R> {
    /// Copies the current argument tuple. Pointer values remain borrowed engine addresses.
    pub fn parameters(&self) -> A {
        A::decode(unsafe { std::slice::from_raw_parts(self.frame.arguments, A::TYPES.len()) })
    }

    /// Replaces parameters in Pre, making them visible to subsequent hooks and the original.
    /// Returns false in Post, where changing already-consumed arguments has no effect.
    pub fn set_parameters(&mut self, arguments: A) -> bool {
        if self.frame.post {
            return false;
        }
        let values = arguments.encode();
        unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), self.frame.arguments, A::TYPES.len()) };
        self.frame.arguments_changed = true;
        true
    }

    /// Current result in Post, or a result explicitly written by a preceding Pre callback.
    pub fn return_value(&self) -> Option<R> {
        (self.frame.post || self.frame.return_changed).then(|| R::decode(self.frame.result))
    }

    /// Requests a result override. In Pre the original still runs unless Handled or Stop is returned.
    /// KHook keeps the first result at the strongest action priority across phases and consumers;
    /// a Post override at equal priority does not replace an earlier Pre override.
    pub fn set_return(&mut self, result: R) {
        self.frame.result = result.encode();
        self.frame.return_changed = true;
    }

    /// Current hook phase.
    pub fn mode(&self) -> HookMode {
        if self.frame.post { HookMode::Post } else { HookMode::Pre }
    }
}

/// Looks up a named vtable in an already-loaded platform module (for example `libserver.so`).
/// Resolve once during setup; this lookup scans module metadata.
pub fn find_vtable(module: &str, name: &str) -> Result<*mut c_void, ApiError> {
    let find = host::native_function_api()?.find_vtable.ok_or(ApiError::FunctionNotAvailable)?;
    host::with_c_str(module, |module| {
        host::with_c_str(name, |name| {
            let table = unsafe { find(module.as_ptr(), name.as_ptr()) };
            if table.is_null() {
                Err(ApiError::NativeFunctionFailed)
            } else {
                Ok(table)
            }
        })
    })
}

/// Supported scalar C ABI value; sealed to prevent incorrect layouts.
pub trait NativeValue: sealed::Value + Copy + 'static {
    /// Native ABI type.
    const TYPE: S2RNativeType;
    #[doc(hidden)]
    fn encode(self) -> S2RNativeValue;
    #[doc(hidden)]
    fn decode(value: S2RNativeValue) -> Self;
}

/// A tuple of zero to sixteen scalar parameters. Include `this` first for methods.
pub trait NativeArguments: sealed::Arguments + Copy + 'static {
    /// Parameter types in declaration order.
    const TYPES: &'static [S2RNativeType];
    #[doc(hidden)]
    fn encode(self) -> [S2RNativeValue; NATIVE_MAX_ARGUMENTS];
    #[doc(hidden)]
    fn decode(values: &[S2RNativeValue]) -> Self;
}

mod sealed {
    pub trait Value {}
    pub trait Arguments {}
}

struct FunctionHandle(u64);
impl Drop for FunctionHandle {
    fn drop(&mut self) {
        if let Ok(api) = host::native_function_api()
            && let Some(close) = api.close
        {
            unsafe { close(self.0) };
        }
    }
}

macro_rules! integer {
    ($($ty:ty => $kind:ident),* $(,)?) => {$(
        impl sealed::Value for $ty {}
        impl NativeValue for $ty {
            const TYPE: S2RNativeType = S2RNativeType::$kind;
            fn encode(self) -> S2RNativeValue { S2RNativeValue { bits: self as u64 } }
            fn decode(value: S2RNativeValue) -> Self { value.bits as Self }
        }
    )*};
}

integer!(i8 => Int8, u8 => UInt8, i16 => Int16, u16 => UInt16, i32 => Int32, u32 => UInt32,
         i64 => Int64, u64 => UInt64, isize => Int64, usize => UInt64);

impl sealed::Value for bool {}
impl NativeValue for bool {
    const TYPE: S2RNativeType = S2RNativeType::Bool;
    fn encode(self) -> S2RNativeValue {
        S2RNativeValue { bits: u64::from(self) }
    }

    fn decode(value: S2RNativeValue) -> Self {
        value.bits as u8 != 0
    }
}

impl sealed::Value for () {}
impl NativeValue for () {
    const TYPE: S2RNativeType = S2RNativeType::Void;
    fn encode(self) -> S2RNativeValue {
        S2RNativeValue::default()
    }

    fn decode(_: S2RNativeValue) -> Self {}
}

macro_rules! float {
    ($ty:ty, $bits:ty, $kind:ident) => {
        impl sealed::Value for $ty {}
        impl NativeValue for $ty {
            const TYPE: S2RNativeType = S2RNativeType::$kind;
            fn encode(self) -> S2RNativeValue {
                S2RNativeValue {
                    bits: self.to_bits() as u64,
                }
            }
            fn decode(value: S2RNativeValue) -> Self {
                Self::from_bits(value.bits as $bits)
            }
        }
    };
}

float!(f32, u32, Float32);
float!(f64, u64, Float64);
macro_rules! pointer {
    ($qualifier:ident) => {
        impl<T: 'static> sealed::Value for *$qualifier T {}
        impl<T: 'static> NativeValue for *$qualifier T {
            const TYPE: S2RNativeType = S2RNativeType::Pointer;
            fn encode(self) -> S2RNativeValue { S2RNativeValue { bits: self as u64 } }
            fn decode(value: S2RNativeValue) -> Self { value.bits as Self }
        }
    };
}

pointer!(const);
pointer!(mut);

impl sealed::Arguments for () {}
impl NativeArguments for () {
    const TYPES: &'static [S2RNativeType] = &[];
    fn encode(self) -> [S2RNativeValue; NATIVE_MAX_ARGUMENTS] {
        [S2RNativeValue::default(); NATIVE_MAX_ARGUMENTS]
    }

    fn decode(_: &[S2RNativeValue]) -> Self {}
}

macro_rules! arguments {
    ($($ty:ident:$index:tt),+) => {
        impl<$($ty: NativeValue),+> sealed::Arguments for ($($ty,)+) {}
        impl<$($ty: NativeValue),+> NativeArguments for ($($ty,)+) {
            const TYPES: &'static [S2RNativeType] = &[$($ty::TYPE,)+];
            fn encode(self) -> [S2RNativeValue; NATIVE_MAX_ARGUMENTS] {
                let mut values = [S2RNativeValue::default(); NATIVE_MAX_ARGUMENTS];
                $(values[$index] = self.$index.encode();)+
                values
            }
            fn decode(values: &[S2RNativeValue]) -> Self { ($($ty::decode(values[$index]),)+) }
        }
    };
}

arguments!(A:0);
arguments!(A:0,B:1);
arguments!(A:0,B:1,C:2);
arguments!(A:0,B:1,C:2,D:3);
arguments!(A:0,B:1,C:2,D:3,E:4);
arguments!(A:0,B:1,C:2,D:3,E:4,F:5);
arguments!(A:0,B:1,C:2,D:3,E:4,F:5,G:6);
arguments!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7);
arguments!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8);
arguments!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9);
arguments!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9,K:10);
arguments!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9,K:10,L:11);
arguments!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9,K:10,L:11,M:12);
arguments!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9,K:10,L:11,M:12,N:13);
arguments!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9,K:10,L:11,M:12,N:13,O:14);
arguments!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9,K:10,L:11,M:12,N:13,O:14,P:15);

unsafe extern "C" fn dispatch<A, R, F>(data: *mut c_void, frame: *mut S2RNativeCall) -> i32
where
    A: NativeArguments,
    R: NativeValue,
    F: Fn(&mut HookContext<'_, A, R>) -> HookResult,
{
    let frame = unsafe { &mut *frame };
    let before = (
        A::decode(unsafe { std::slice::from_raw_parts(frame.arguments, A::TYPES.len()) }),
        frame.result,
        frame.arguments_changed,
        frame.return_changed,
    );
    let callback = unsafe { &*data.cast::<F>() };
    match catch_unwind(AssertUnwindSafe(|| {
        callback(&mut HookContext {
            frame,
            _types: PhantomData,
        })
    })) {
        Ok(result) => result as i32,
        Err(error) => {
            let values = before.0.encode();
            unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), frame.arguments, A::TYPES.len()) };
            (frame.result, frame.arguments_changed, frame.return_changed) = (before.1, before.2, before.3);
            let _ = host::log(
                LOG_ERROR,
                &format!("Native hook panicked: {}", crate::panic_message(error.as_ref())),
            );
            source2rust_abi::HOOK_CONTINUE
        }
    }
}

unsafe extern "C" fn release<F>(data: *mut c_void) {
    if let Err(error) = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(data.cast::<F>())) })) {
        let _ = host::log(
            LOG_ERROR,
            &format!("Native hook cleanup panicked: {}", crate::panic_message(error.as_ref())),
        );
    }
}

#[doc(hidden)]
pub fn clear_plugin(owner: usize) {
    if let Ok(api) = host::native_function_api()
        && let Some(clear) = api.clear_plugin
    {
        unsafe { clear(owner) };
    }
}
