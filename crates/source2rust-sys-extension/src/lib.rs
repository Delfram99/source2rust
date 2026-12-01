use source2rust_abi::RSExtensionApi;

unsafe extern "C" {
    fn rs_sdk_extension_api(version: u32) -> *const RSExtensionApi;
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_extension_entry(version: u32) -> *const RSExtensionApi {
    // SAFETY: The linked provider accepts any version and returns its static table or null.
    unsafe { rs_sdk_extension_api(version) }
}
