//! Native function calls and hooks through Metamod's shared KHook service.
//!
//! # When to use this API
//!
//! Prefer an existing SDK method or listener when available. Use this module for
//! an engine function that needs a custom signature or vtable entry. It supports
//! scalar integer, floating-point, boolean and pointer arguments/results on
//! Windows x64 and Linux x64. C++ references and strings are passed as pointers.
//! Structs by value, variadic functions and non-default calling conventions are
//! not supported. A C++ method includes its adjusted `this` pointer first.
//!
//! # Ownership and cost
//!
//! Prepare a function once. The host checks and shares matching signatures for
//! the same address; calls reuse the prepared ABI and stack argument storage.
//! Plugins do not link libffi or install independent detours. Keep both function
//! and hook handles for as long as they are needed. Hooks retain their function;
//! dropping a hook disables its callback immediately. Removing the final subscription
//! removes our KHook subscription; a cached function alone does not dispatch Rust callbacks.
//! Plugin unload also clears forgotten handles.
//! Registration uses KHook's asynchronous queue; callbacks may start on a later frame.
//!
//! # Callback behavior
//!
//! Hooks run in registration order on the game thread only. `set_parameters`
//! propagates Pre edits to later hooks and the original. `set_return` overrides
//! the result independently of the returned action. In Pre, `Handled` skips the
//! original and Post; `Stop` additionally stops remaining Source2Rust callbacks.
//! In Post, the original has already run; `Stop` skips only the remaining Post callbacks. These
//! actions do not remove hooks owned by other Metamod plugins. When multiple
//! phases or Metamod consumers override a return value, KHook keeps the first
//! result at the strongest action priority: Supersede (Handled/Stop) is stronger
//! than Override (a return write). An equal-priority Post override does not
//! replace a Pre override. Within one Source2Rust phase, callbacks share the
//! pending argument/result buffer in registration order.
//! Worker-thread calls run without Rust plugin callbacks. Panics are caught and
//! that callback's edits are rolled back. Native crashes are not recoverable.
//!
//! # Example
//!
//! ```no_run
//! use std::ffi::c_void;
//! use source2rust_sdk::{gamedata::GameData, native_functions::{NativeFunction, HookMode, HookResult}};
//!
//! let data = GameData::load("my_plugin.gamedata.jsonc");
//! let address = data.resolve_signature("MyMethod");
//! // Verified native signature: int MyClass::Method(float amount).
//! let method = unsafe { NativeFunction::<(*mut c_void, f32), i32>::from_address(address)? };
//! let hook = unsafe {
//!     method.hook(HookMode::Pre, |call| {
//!         let (object, amount) = call.parameters();
//!         call.set_parameters((object, amount * 0.5));
//!         HookResult::Changed
//!     })?
//! };
//! // Store `hook` in plugin state. Dropping it unregisters the callback.
//! hook.unhook()?;
//! # Ok::<(), source2rust_sdk::ApiError>(())
//! ```
//!
//! # Safety
//!
//! Constructors, invocation and hook registration are explicitly unsafe: the
//! address, ABI, pointee lifetime and engine invariants must match. `from_virtual`
//! selects one instance or every instance sharing its vtable; `from_vtable` selects
//! the whole vtable slot. `from_address` detours the implementation itself.
//! Hook targets must remain mapped until Metamod shuts down: KHook retains its
//! shared detour infrastructure after individual subscriptions are removed.
//! For a call that must bypass installed KHook callbacks use `invoke_original`.

pub use source2rust_host::native_functions::{
    HookContext, HookMode, HookResult, NativeArguments, NativeFunction, NativeHook, NativeValue, VirtualScope, find_vtable,
};
