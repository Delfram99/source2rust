use source2rust_abi::S2RExtensionApi;

unsafe extern "C" {
    fn s2r_sdk_extension_api(version: u32) -> *const S2RExtensionApi;
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_extension_entry(version: u32) -> *const S2RExtensionApi {
    unsafe { s2r_sdk_extension_api(version) }
}
