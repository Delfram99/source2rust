//! Prepared libffi calls and closures for the native KHook adapter.
//! Only the server module links libffi; plugin SDKs carry no detour implementation.

use std::ffi::c_void;
use std::ptr;

use libffi_sys as ffi;
use source2rust_abi::{NATIVE_MAX_ARGUMENTS, S2RNativeType};

type NativeSignatureCallback = unsafe extern "C" fn(*mut c_void, u32, *mut c_void, *mut *mut c_void);

struct Closure {
    allocation: *mut ffi::ffi_closure,
    callback: NativeSignatureCallback,
    context: *mut c_void,
    phase: u32,
}

impl Drop for Closure {
    fn drop(&mut self) {
        unsafe { ffi::ffi_closure_free(self.allocation.cast()) };
    }
}

struct Signature {
    cif: ffi::ffi_cif,
    // ffi_cif borrows this allocation for its entire lifetime.
    _arguments: Box<[*mut ffi::ffi_type]>,
    // Callback userdata must not move when another closure is added.
    #[allow(clippy::vec_box)]
    closures: Vec<Box<Closure>>,
}

fn native_type(kind: S2RNativeType) -> *mut ffi::ffi_type {
    match kind {
        S2RNativeType::Void => &raw mut ffi::ffi_type_void,
        S2RNativeType::Bool | S2RNativeType::UInt8 => &raw mut ffi::ffi_type_uint8,
        S2RNativeType::Int8 => &raw mut ffi::ffi_type_sint8,
        S2RNativeType::Int16 => &raw mut ffi::ffi_type_sint16,
        S2RNativeType::UInt16 => &raw mut ffi::ffi_type_uint16,
        S2RNativeType::Int32 => &raw mut ffi::ffi_type_sint32,
        S2RNativeType::UInt32 => &raw mut ffi::ffi_type_uint32,
        S2RNativeType::Int64 => &raw mut ffi::ffi_type_sint64,
        S2RNativeType::UInt64 => &raw mut ffi::ffi_type_uint64,
        S2RNativeType::Float32 => &raw mut ffi::ffi_type_float,
        S2RNativeType::Float64 => &raw mut ffi::ffi_type_double,
        S2RNativeType::Pointer => &raw mut ffi::ffi_type_pointer,
    }
}

#[unsafe(no_mangle)]
/// # Safety
/// `arguments` contains `count` valid scalar types. The returned signature must
/// be destroyed after all its calls and closures have finished.
pub unsafe extern "C" fn s2r_native_signature_create(arguments: *const S2RNativeType, count: usize, result: S2RNativeType) -> *mut c_void {
    if count > NATIVE_MAX_ARGUMENTS || (count != 0 && arguments.is_null()) {
        return ptr::null_mut();
    }
    let arguments = if count == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(arguments, count) }
    };
    if arguments.contains(&S2RNativeType::Void) {
        return ptr::null_mut();
    }
    let mut arguments: Box<[_]> = arguments.iter().copied().map(native_type).collect();
    let mut signature = Box::new(Signature {
        cif: ffi::ffi_cif::default(),
        _arguments: Box::default(),
        closures: Vec::new(),
    });
    let status = unsafe {
        ffi::ffi_prep_cif(
            &mut signature.cif,
            ffi::ffi_abi_FFI_DEFAULT_ABI,
            count as u32,
            native_type(result),
            arguments.as_mut_ptr(),
        )
    };
    if status != ffi::ffi_status_FFI_OK {
        return ptr::null_mut();
    }
    signature._arguments = arguments;
    Box::into_raw(signature).cast()
}

#[unsafe(no_mangle)]
/// # Safety
/// `signature` is a live signature; address and arguments match its ABI exactly.
/// `result` has at least eight writable bytes, including for small integer returns.
pub unsafe extern "C" fn s2r_native_signature_call(
    signature: *mut c_void,
    address: *mut c_void,
    result: *mut c_void,
    arguments: *mut *mut c_void,
) {
    let cif = unsafe { &raw mut (*signature.cast::<Signature>()).cif };
    let function = unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn()>(address) };
    unsafe { ffi::ffi_call(cif, Some(function), result, arguments) };
}

unsafe extern "C" fn dispatch(_: *mut ffi::ffi_cif, result: *mut c_void, arguments: *mut *mut c_void, context: *mut c_void) {
    let closure = unsafe { &*context.cast::<Closure>() };
    unsafe { (closure.callback)(closure.context, closure.phase, result, arguments) };
}

#[unsafe(no_mangle)]
/// # Safety
/// Signature and callback context remain live until the hook is synchronously
/// removed. Callback must initialize the result and may not throw or unwind.
pub unsafe extern "C" fn s2r_native_signature_closure(
    signature: *mut c_void,
    context: *mut c_void,
    phase: u32,
    callback: NativeSignatureCallback,
) -> *mut c_void {
    let signature = unsafe { &mut *signature.cast::<Signature>() };
    let mut code = ptr::null_mut();
    let allocation = unsafe { ffi::ffi_closure_alloc(std::mem::size_of::<ffi::ffi_closure>(), &mut code) }.cast::<ffi::ffi_closure>();
    if allocation.is_null() {
        return ptr::null_mut();
    }
    let mut closure = Box::new(Closure {
        allocation,
        callback,
        context,
        phase,
    });
    let userdata = (&raw mut *closure).cast();
    let status = unsafe { ffi::ffi_prep_closure_loc(allocation, &mut signature.cif, Some(dispatch), userdata, code) };
    if status != ffi::ffi_status_FFI_OK {
        return ptr::null_mut();
    }
    signature.closures.push(closure);
    code
}

#[unsafe(no_mangle)]
/// # Safety
/// No call or hook may still use this signature or any of its closures.
pub unsafe extern "C" fn s2r_native_signature_destroy(signature: *mut c_void) {
    if !signature.is_null() {
        unsafe { drop(Box::from_raw(signature.cast::<Signature>())) };
    }
}
