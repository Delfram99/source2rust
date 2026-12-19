mod common;

use std::cell::RefCell;
use std::ffi::{CStr, c_char, c_void};
use std::sync::LazyLock;

use source2rust_abi::*;
use source2rust_cs2::prelude::*;

thread_local! {
    static HOOKS: RefCell<Vec<(String, String, i32, RSEntityOutputCallback)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn hook(class: *const c_char, name: *const c_char, mode: i32, callback: RSEntityOutputCallback) -> bool {
    let class = unsafe { CStr::from_ptr(class) }.to_str().unwrap().to_owned();
    let name = unsafe { CStr::from_ptr(name) }.to_str().unwrap().to_owned();
    HOOKS.with_borrow_mut(|hooks| hooks.push((class, name, mode, callback)));
    true
}

unsafe extern "C" fn unhook(class: *const c_char, name: *const c_char, mode: i32, callback: RSEntityOutputCallback) -> bool {
    let class = unsafe { CStr::from_ptr(class) }.to_str().unwrap();
    let name = unsafe { CStr::from_ptr(name) }.to_str().unwrap();
    HOOKS.with_borrow_mut(|hooks| {
        let before = hooks.len();
        hooks.retain(|entry| !(entry.0 == class && entry.1 == name && entry.2 == mode && std::ptr::fn_addr_eq(entry.3, callback)));
        before != hooks.len()
    })
}

unsafe extern "C" fn read(value: *const c_void, kind: RSSchemaValueType, bytes: *mut u8, size: u32) -> bool {
    if kind != RSSchemaValueType::Int32 || size != 4 {
        return false;
    }
    unsafe { bytes.copy_from_nonoverlapping(value.cast(), 4) };
    true
}

unsafe extern "C" fn write(value: *mut c_void, kind: RSSchemaValueType, bytes: *const u8, size: u32) -> bool {
    if kind != RSSchemaValueType::Int32 || size != 4 {
        return false;
    }
    unsafe { value.cast::<u8>().copy_from_nonoverlapping(bytes, 4) };
    true
}

unsafe extern "C" fn read_string(value: *const c_void, output: *mut u8, capacity: usize, length: *mut usize) -> bool {
    let bytes = unsafe { &*value.cast::<Vec<u8>>() };
    unsafe { length.write(bytes.len()) };
    if capacity < bytes.len() {
        return false;
    }
    unsafe { output.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len()) };
    true
}

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    macro_rules! empty {
        ($type:ty) => {{
            static API: LazyLock<$type> = LazyLock::new(<$type>::default);
            std::ptr::from_ref(&*API).cast()
        }};
    }
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"RSPlayerApi" => empty!(RSPlayerApi),
        b"RSListenerApi" => {
            static API: RSListenerApi = RSListenerApi {
                unregister_listener: None,
                register_listener_with_priority: None,
            };
            (&raw const API).cast()
        }
        b"RSSchemaApi" => empty!(RSSchemaApi),
        b"RSEventApi" => empty!(RSEventApi),
        b"RSCommandApi" => empty!(RSCommandApi),
        b"RSConsoleApi" => empty!(RSConsoleApi),
        b"RSTimerApi" => empty!(RSTimerApi),
        b"RSConVarApi" => empty!(RSConVarApi),
        b"RSEntityApi" => {
            static API: LazyLock<RSEntityApi> = LazyLock::new(|| RSEntityApi {
                hook_entity_output: Some(hook),
                unhook_entity_output: Some(unhook),
                variant_read: Some(read),
                variant_write: Some(write),
                variant_get_string: Some(read_string),
                ..Default::default()
            });
            std::ptr::from_ref(&*API).cast()
        }
        b"RSTransmitApi" => empty!(RSTransmitApi),
        b"RSUserMessageApi" => empty!(RSUserMessageApi),
        b"RSEngineApi" => empty!(RSEngineApi),
        b"RSKeyValuesApi" => empty!(RSKeyValuesApi),
        b"RSTranslationApi" => {
            static API: std::sync::LazyLock<source2rust_abi::RSTranslationApi> =
                std::sync::LazyLock::new(source2rust_abi::RSTranslationApi::default);
            (&*API as *const source2rust_abi::RSTranslationApi).cast()
        }
        b"RSNavMeshApi" => {
            static API: std::sync::LazyLock<source2rust_abi::RSNavMeshApi> =
                std::sync::LazyLock::new(source2rust_abi::RSNavMeshApi::default);
            std::ptr::from_ref(&*API).cast()
        }
        b"RSTraceApi" => {
            static TRACE: std::sync::LazyLock<source2rust_abi::RSTraceApi> = std::sync::LazyLock::new(source2rust_abi::RSTraceApi::default);
            (&*TRACE as *const source2rust_abi::RSTraceApi).cast()
        }
        b"RSCustomHudApi" => empty!(RSCustomHudApi),
        name => common::core_service(name),
    }
}

unsafe extern "C" fn log(_: u32, _: *const c_char) {}

#[test]
fn variant_strings_preserve_unicode_and_replace_invalid_utf8() {
    let api = RSHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&api) });
    for text in [String::new(), "Hello \u{1f30d}".to_owned(), "Hello \u{1f30d}".repeat(100)] {
        let mut bytes = text.as_bytes().to_vec();
        for invalid in [false, true] {
            if invalid {
                bytes.extend_from_slice(&[0xf0, 0x90, 0x80]);
            }
            let output = RSEntityOutput {
                output: std::ptr::null_mut(),
                class_name: c"info_target".as_ptr(),
                name: c"OnUser1".as_ptr(),
                activator: INVALID_ENTITY_HANDLE,
                caller: INVALID_ENTITY_HANDLE,
                value: (&raw mut bytes).cast(),
                delay: 0.0,
            };
            unsafe {
                source2rust_host::events::entity_outputs::with_output(&output, |_, value| {
                    let expected = if invalid { format!("{text}\u{fffd}") } else { text.clone() };
                    assert_eq!(value.get::<String>().unwrap(), expected);
                });
            }
        }
    }
    source2rust_host::clear_host();
}

#[entity_output_hook("*", "OnPressed")]
fn output(
    output: CEntityIOOutput<'_>,
    name: &str,
    activator: Option<wrappers::CEntityInstance>,
    caller: Option<wrappers::CEntityInstance>,
    mut value: CVariant<'_>,
    delay: f32,
) -> Action {
    assert_eq!(name, "OnPressed");
    assert_eq!(output.class_name(), "func_button");
    assert!(activator.is_none());
    assert!(caller.is_some());
    assert_eq!(delay, 0.5);
    assert_eq!(value.get::<i32>(), 0);
    value.set(42_i32);
    Action::Handled
}

#[entity_output_hook("func_button", "*", PoSt)]
fn post<'a>(
    _: CEntityIOOutput<'a>,
    _: &str,
    _: Option<wrappers::CEntityInstance>,
    _: Option<wrappers::CEntityInstance>,
    value: CVariant<'a>,
    _: f32,
) {
    assert_eq!(value.get::<i32>(), 42);
}

#[test]
fn macros_register_correct_filters_and_pass_borrowed_variant() {
    let api = RSHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&api) });
    source2rust_host::events::entity_outputs::register_all().unwrap();
    let hooks = HOOKS.with_borrow(Clone::clone);
    assert_eq!(hooks.len(), 2);
    let pre = hooks.iter().find(|hook| hook.2 == EVENT_HOOK_PRE).unwrap();
    let post_hook = hooks.iter().find(|hook| hook.2 == EVENT_HOOK_POST).unwrap();
    assert_eq!((&*pre.0, &*pre.1), ("*", "OnPressed"));
    assert_eq!((&*post_hook.0, &*post_hook.1), ("func_button", "*"));
    let mut value = 0_i32;
    let output = RSEntityOutput {
        output: std::ptr::null_mut(),
        class_name: c"func_button".as_ptr(),
        name: c"OnPressed".as_ptr(),
        activator: -1,
        caller: 0x8123_4567_u32 as i32,
        value: (&raw mut value).cast(),
        delay: 0.5,
    };
    assert_eq!(unsafe { (pre.3)(&output) }, HOOK_HANDLED);
    assert_eq!(value, 42);
    assert_eq!(unsafe { (post_hook.3)(&output) }, HOOK_CONTINUE);

    HOOKS.with_borrow_mut(Vec::clear);
    let handle = register_entity_output!("func_button", "*", POST, post);
    assert_eq!(HOOKS.with_borrow(|hooks| hooks[0].2), EVENT_HOOK_POST);
    handle.unregister();
    assert!(HOOKS.with_borrow(Vec::is_empty));
}
