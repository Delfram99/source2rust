use core::ffi::{c_char, c_void};

pub const IFACE_NATIVE_FUNCTION: &[u8] = b"RSNativeFunctionApi\0";
pub const IFACE_TYPED_HOOK: &[u8] = b"RSTypedHookApi\0";

/// Maximum number of scalar arguments in a prepared native signature.
pub const NATIVE_MAX_ARGUMENTS: usize = 16;

/// Scalar x64 C ABI types. References and C strings use Pointer; aggregates and varargs are unsupported.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RSNativeType {
    Void,
    Bool,
    Int8,
    UInt8,
    Int16,
    UInt16,
    Int32,
    UInt32,
    Int64,
    UInt64,
    Float32,
    Float64,
    Pointer,
}

/// Invocation-local scalar storage, with native bytes in the low-address portion.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSNativeValue {
    pub bits: u64,
}

/// Borrowed only during a native hook callback. Parameter writes are applied in Pre only.
#[repr(C)]
pub struct RSNativeCall {
    pub arguments: *mut RSNativeValue,
    pub result: RSNativeValue,
    pub post: bool,
    pub arguments_changed: bool,
    pub return_changed: bool,
}

pub type RSNativeHookCallback = unsafe extern "C" fn(data: *mut c_void, call: *mut RSNativeCall) -> i32;

pub type RSNativeHookDrop = unsafe extern "C" fn(data: *mut c_void);

/// Prepares native calls and manages their hook registrations.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSNativeFunctionApi {
    pub create:
        Option<unsafe extern "C" fn(address: *mut c_void, arguments: *const RSNativeType, count: usize, result: RSNativeType) -> u64>,
    pub create_virtual: Option<
        unsafe extern "C" fn(
            vtable: *mut *mut c_void,
            index: usize,
            instance: *mut c_void,
            arguments: *const RSNativeType,
            count: usize,
            result: RSNativeType,
        ) -> u64,
    >,
    pub close: Option<unsafe extern "C" fn(function: u64)>,
    pub invoke:
        Option<unsafe extern "C" fn(function: u64, arguments: *const RSNativeValue, result: *mut RSNativeValue, bypass: bool) -> bool>,
    pub hook: Option<
        unsafe extern "C" fn(
            function: u64,
            post: bool,
            data: *mut c_void,
            callback: RSNativeHookCallback,
            release: RSNativeHookDrop,
        ) -> u64,
    >,
    pub unhook: Option<unsafe extern "C" fn(hook: u64) -> bool>,
    pub clear_plugin: Option<unsafe extern "C" fn(owner: usize)>,
    pub find_vtable: Option<unsafe extern "C" fn(module: *const c_char, name: *const c_char) -> *mut c_void>,
}

/// Strings and the variant are borrowed for this callback only. Entity handles include serials.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSTypedHookCall {
    pub entity: i32,
    pub other: i32,
    pub activator: i32,
    pub caller: i32,
    pub input: *const c_char,
    pub value: *const c_void,
    pub post: bool,
    pub result: bool,
    pub result_changed: bool,
}

pub type RSTypedHookCallback = unsafe extern "C" fn(data: *mut c_void, call: *mut RSTypedHookCall) -> i32;

pub type RSTypedHookDrop = unsafe extern "C" fn(data: *mut c_void);

/// Registers callbacks for typed engine hook points.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSTypedHookApi {
    pub hook: Option<
        unsafe extern "C" fn(
            point: u32,
            target: u32,
            entity: i32,
            class_name: *const c_char,
            post: bool,
            data: *mut c_void,
            callback: RSTypedHookCallback,
            release: RSTypedHookDrop,
        ) -> u64,
    >,
    pub unhook: Option<unsafe extern "C" fn(hook: u64) -> bool>,
    pub clear_plugin: Option<unsafe extern "C" fn(owner: usize)>,
}
