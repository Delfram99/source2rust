use crate::exports::native_functions::*;
use source2rust_abi::S2RNativeType as Type;
use std::ffi::c_void;

unsafe extern "C" fn mixed(a: i32, b: f64, c: u64, d: f32, e: i8, f: u16, g: f64, h: i64) -> f64 {
    f64::from(a) + b + c as f64 + f64::from(d) + f64::from(e) + f64::from(f) + g + h as f64
}

#[test]
fn prepared_calls_preserve_register_and_stack_arguments() {
    let kinds = [
        Type::Int32,
        Type::Float64,
        Type::UInt64,
        Type::Float32,
        Type::Int8,
        Type::UInt16,
        Type::Float64,
        Type::Int64,
    ];
    let signature = unsafe { s2r_native_signature_create(kinds.as_ptr(), kinds.len(), Type::Float64) };
    assert!(!signature.is_null());
    let mut a = -11_i32;
    let mut b = 1.5_f64;
    let mut c = 44_u64;
    let mut d = 2.25_f32;
    let mut e = -7_i8;
    let mut f = 500_u16;
    let mut g = -20.5_f64;
    let mut h = -300_i64;
    let mut arguments = [
        (&raw mut a).cast(),
        (&raw mut b).cast(),
        (&raw mut c).cast(),
        (&raw mut d).cast(),
        (&raw mut e).cast(),
        (&raw mut f).cast(),
        (&raw mut g).cast(),
        (&raw mut h).cast(),
    ];
    let mut result = 0_f64;
    unsafe { s2r_native_signature_call(signature, mixed as *mut c_void, (&raw mut result).cast(), arguments.as_mut_ptr()) };
    assert_eq!(result, unsafe { mixed(a, b, c, d, e, f, g, h) });
    unsafe { s2r_native_signature_destroy(signature) };
}

unsafe extern "C" fn closure(context: *mut c_void, phase: u32, result: *mut c_void, arguments: *mut *mut c_void) {
    let increment = unsafe { *context.cast::<i32>() };
    let input = unsafe { *(*arguments).cast::<i32>() };
    unsafe { *result.cast::<i64>() = i64::from(input + increment + phase as i32) };
}

#[test]
fn prepared_closures_keep_stable_contexts() {
    let signature = unsafe { s2r_native_signature_create([Type::Int32].as_ptr(), 1, Type::Int32) };
    assert!(!signature.is_null());
    let mut increment = 10_i32;
    let code = unsafe { s2r_native_signature_closure(signature, (&raw mut increment).cast(), 2, closure) };
    assert!(!code.is_null());
    for phase in 0..8 {
        assert!(!unsafe { s2r_native_signature_closure(signature, (&raw mut increment).cast(), phase, closure) }.is_null());
    }
    let function: unsafe extern "C" fn(i32) -> i32 = unsafe { std::mem::transmute(code) };
    assert_eq!(unsafe { function(-50) }, -38);
    unsafe { s2r_native_signature_destroy(signature) };
}

#[test]
fn invalid_native_signatures_are_rejected_before_installation() {
    assert!(unsafe { s2r_native_signature_create([Type::Void].as_ptr(), 1, Type::Void) }.is_null());
    assert!(unsafe { s2r_native_signature_create(std::ptr::null(), 1, Type::Void) }.is_null());
    assert!(unsafe { s2r_native_signature_create([Type::Int32; 17].as_ptr(), 17, Type::Void) }.is_null());
    let empty = unsafe { s2r_native_signature_create(std::ptr::null(), 0, Type::Void) };
    assert!(!empty.is_null());
    unsafe { s2r_native_signature_destroy(empty) };
}
