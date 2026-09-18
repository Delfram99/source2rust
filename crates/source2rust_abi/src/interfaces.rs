use core::ffi::{c_char, c_void};

/// Arguments and output follow the registered interface contract. Pointers are
/// borrowed for this synchronous call only. False means output was not produced.
pub type S2RInterfaceCall = unsafe extern "C" fn(data: *mut c_void, method: u32, arguments: *const c_void, output: *mut c_void) -> bool;
pub type S2RInterfaceDrop = unsafe extern "C" fn(data: *mut c_void);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct S2RInterfaceApi {
    /// On success, the host owns data and calls release before unloading its DLL.
    pub register_interface: Option<
        unsafe extern "C" fn(
            name: *const c_char,
            version: u32,
            contract: *const c_char,
            data: *mut c_void,
            call: S2RInterfaceCall,
            release: S2RInterfaceDrop,
        ) -> bool,
    >,
    /// Matches both version and wire contract exactly. Zero means unavailable.
    pub find: Option<unsafe extern "C" fn(name: *const c_char, version: u32, contract: *const c_char) -> usize>,
    pub invoke: Option<unsafe extern "C" fn(handle: usize, method: u32, arguments: *const c_void, output: *mut c_void) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct S2RInterfaceBytes {
    pub data: *const u8,
    pub length: usize,
}

/// The receiving DLL copies bytes into its own allocation before this returns.
#[repr(C)]
pub struct S2RInterfaceBuffer {
    pub context: *mut c_void,
    pub write: unsafe extern "C" fn(context: *mut c_void, data: *const u8, length: usize),
}
