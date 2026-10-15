use source2rust_abi::{S2RInterfaceCall, S2RInterfaceDrop};
use source2rust_runtime::panic_guard;
use std::ffi::{CStr, c_char, c_void};

/// # Safety
/// Strings must be valid C strings. Callbacks must follow the named contract,
/// return without unwinding, and remain valid until release. Data is transferred
/// only when this returns true. Use the game thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_interface_register(
    name: *const c_char,
    version: u32,
    contract: *const c_char,
    data: *mut c_void,
    call: S2RInterfaceCall,
    release: S2RInterfaceDrop,
) -> bool {
    panic_guard::catch_or_default("interface.register", || {
        let (Ok(name), Ok(contract)) = (
            unsafe { CStr::from_ptr(name) }.to_str(),
            unsafe { CStr::from_ptr(contract) }.to_str(),
        ) else {
            return false;
        };
        crate::interfaces::register(name, version, contract, data, call, release)
    })
}

/// # Safety
/// Both pointers must be valid C strings. Use the game thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_interface_find(name: *const c_char, version: u32, contract: *const c_char) -> usize {
    panic_guard::catch_or_default("interface.find", || {
        let (Ok(name), Ok(contract)) = (
            unsafe { CStr::from_ptr(name) }.to_str(),
            unsafe { CStr::from_ptr(contract) }.to_str(),
        ) else {
            return 0;
        };
        crate::interfaces::find(name, version, contract)
    })
}

/// # Safety
/// Arguments and output must match the contract used to obtain handle and be
/// valid for the entire synchronous call. Use the game thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_interface_invoke(handle: usize, method: u32, arguments: *const c_void, output: *mut c_void) -> bool {
    panic_guard::catch_or_default("interface.invoke", || unsafe {
        crate::interfaces::invoke(handle, method, arguments, output)
    })
}
