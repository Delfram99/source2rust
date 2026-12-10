use std::ffi::c_void;
use std::sync::LazyLock;

pub fn core_service(name: &[u8]) -> *const c_void {
    macro_rules! empty {
        ($ty:ident) => {{
            static TABLE: LazyLock<source2rust_abi::$ty> = LazyLock::new(source2rust_abi::$ty::default);
            std::ptr::from_ref(&*TABLE).cast()
        }};
    }

    match name {
        b"RSLogApi" => empty!(RSLogApi),
        b"RSAdminApi" => empty!(RSAdminApi),
        b"RSGameDataApi" => empty!(RSGameDataApi),
        b"RSInterfaceApi" => empty!(RSInterfaceApi),
        b"RSNativeFunctionApi" => empty!(RSNativeFunctionApi),
        b"RSTypedHookApi" => empty!(RSTypedHookApi),
        _ => std::ptr::null(),
    }
}
