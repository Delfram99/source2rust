use source2rust_runtime::panic_guard;

/// # Safety
/// `close` must remain callable until release or plugin unload and must not unwind.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn s2r_menu_acquire(slot: i32, controller: i32, close: unsafe extern "C" fn(i32, i32)) -> bool {
    panic_guard::catch_or_default("menu_acquire", || crate::menus::acquire(slot, controller, close))
}

#[unsafe(no_mangle)]
pub extern "C" fn s2r_menu_release(slot: i32, controller: i32) {
    panic_guard::catch_or_ignore("menu_release", || crate::menus::release(slot, controller));
}
