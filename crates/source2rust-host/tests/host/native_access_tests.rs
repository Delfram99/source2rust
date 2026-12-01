use std::cell::Cell;
use std::ffi::{CStr, c_char, c_void};
use std::sync::LazyLock;

use source2rust_abi::{RSCreateInterfaceFn, RSEngineApi, RSHostApi, RSNativeFunctionApi, RSNativeType};
use source2rust_host::{
    ApiError, clear_host,
    engine::{Factory, InterfaceMatch},
    init_host,
    native_functions::{NativeFunction, VirtualScope},
};

use super::fixture::{HOST_TEST, get_interface, host};

thread_local! {
    static MINIMUM: Cell<i32> = const { Cell::new(0) };
    static TARGET: Cell<(usize, usize, usize)> = const { Cell::new((0, 0, 0)) };
    static CLOSED: Cell<usize> = const { Cell::new(0) };
}

unsafe extern "C" fn create_interface(name: *const c_char, status: *mut i32) -> *mut c_void {
    assert_eq!(unsafe { CStr::from_ptr(name) }, c"Example007");
    if !status.is_null() {
        unsafe { *status = 0 };
    }
    std::ptr::NonNull::<u8>::dangling().as_ptr().cast()
}

unsafe extern "C" fn factory(module: *const c_char, synthetic: bool) -> Option<RSCreateInterfaceFn> {
    assert_eq!(unsafe { CStr::from_ptr(module) }, c"engine");
    assert!(synthetic);
    Some(create_interface)
}

unsafe extern "C" fn matching(factory: RSCreateInterfaceFn, name: *const c_char, minimum: i32) -> *mut c_void {
    MINIMUM.set(minimum);
    unsafe { factory(name, std::ptr::null_mut()) }
}

unsafe extern "C" fn virtual_function(
    vtable: *mut *mut c_void,
    index: usize,
    instance: *mut c_void,
    arguments: *const RSNativeType,
    count: usize,
    result: RSNativeType,
) -> u64 {
    assert_eq!(
        unsafe { std::slice::from_raw_parts(arguments, count) },
        &[RSNativeType::Pointer, RSNativeType::Float32]
    );
    assert_eq!(result, RSNativeType::Int32);
    TARGET.set((vtable as usize, index, instance as usize));
    42
}

unsafe extern "C" fn close(handle: u64) {
    assert_eq!(handle, 42);
    CLOSED.set(CLOSED.get() + 1);
}

unsafe extern "C" fn interfaces(name: *const c_char, version: i32) -> *const c_void {
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"RSEngineApi" => {
            static API: LazyLock<RSEngineApi> = LazyLock::new(|| RSEngineApi {
                get_factory: Some(factory),
                match_interface: Some(matching),
                ..Default::default()
            });
            std::ptr::from_ref(&*API).cast()
        }
        b"RSNativeFunctionApi" => {
            static API: LazyLock<RSNativeFunctionApi> = LazyLock::new(|| RSNativeFunctionApi {
                create_virtual: Some(virtual_function),
                close: Some(close),
                ..Default::default()
            });
            std::ptr::from_ref(&*API).cast()
        }
        _ => unsafe { get_interface(name, version) },
    }
}

#[test]
fn factories_preserve_match_modes_and_host_lifetime() {
    let _host = HOST_TEST.lock().unwrap();
    clear_host();
    assert!(unsafe {
        init_host(&RSHostApi {
            get_interface: interfaces,
            ..host()
        })
    });

    let factory = Factory::engine().unwrap();
    for (mode, minimum) in [
        (InterfaceMatch::Current, -1),
        (InterfaceMatch::Any, 0),
        (InterfaceMatch::AtLeast(7), 7),
    ] {
        assert!(unsafe { factory.query(c"Example007", mode) }.unwrap().is_some());
        assert_eq!(MINIMUM.get(), minimum);
    }

    MINIMUM.set(123);
    assert!(unsafe { factory.query(c"Example007", InterfaceMatch::Exact) }.unwrap().is_some());
    assert_eq!(MINIMUM.get(), 123);
    assert!(unsafe { factory.query(c"Example007", InterfaceMatch::AtLeast(1000)) }.is_err());
    assert!(unsafe { factory.query(c"", InterfaceMatch::Any) }.is_err());

    std::thread::spawn(|| assert!(matches!(Factory::engine(), Err(ApiError::NotInitialized))))
        .join()
        .unwrap();
    clear_host();
    assert!(matches!(
        unsafe { factory.query(c"Example007", InterfaceMatch::Exact) },
        Err(ApiError::NotInitialized)
    ));
}

#[test]
fn virtual_targets_preserve_scope_and_shared_handle_lifetime() {
    let _host = HOST_TEST.lock().unwrap();
    clear_host();
    assert!(unsafe {
        init_host(&RSHostApi {
            get_interface: interfaces,
            ..host()
        })
    });
    type Method = NativeFunction<(*mut c_void, f32), i32>;
    let mut table = [std::ptr::null_mut::<c_void>(); 3];
    let mut object = table.as_mut_ptr();
    let pointer = (&raw mut object).cast();
    let function = unsafe { Method::from_virtual(pointer, 2, VirtualScope::Instance) }.unwrap();
    assert_eq!(TARGET.get(), (table.as_ptr() as usize, 2, pointer as usize));

    let copy = function.clone();
    drop(function);
    assert_eq!(CLOSED.get(), 0);

    drop(copy);
    assert_eq!(CLOSED.get(), 1);

    drop(unsafe { Method::from_virtual(pointer, 2, VirtualScope::Vtable) }.unwrap());
    assert_eq!(TARGET.get(), (table.as_ptr() as usize, 2, 0));

    drop(unsafe { Method::from_vtable(table.as_ptr(), 2) }.unwrap());
    assert_eq!(TARGET.get(), (table.as_ptr() as usize, 2, 0));
    assert_eq!(CLOSED.get(), 3);
    assert!(unsafe { Method::from_virtual(std::ptr::null_mut(), 0, VirtualScope::Instance) }.is_err());

    clear_host();
}
