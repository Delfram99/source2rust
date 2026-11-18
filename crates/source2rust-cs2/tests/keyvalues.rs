use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_void};
use std::sync::LazyLock;

use source2rust_abi::*;
use source2rust_cs2::keyvalues::KeyValues;

thread_local! {
    static TREES: RefCell<HashMap<u64, Vec<u64>>> = RefCell::new(HashMap::new());
    static NEXT: Cell<u64> = const { Cell::new(1) };
    static FREED: Cell<usize> = const { Cell::new(0) };
    static ENTITY_REFS: Cell<usize> = const { Cell::new(0) };
    static SPAWNED_WITH_KEYS: Cell<bool> = const { Cell::new(false) };
}

unsafe extern "C" fn create(_: *const c_char) -> u64 {
    let handle = NEXT.replace(NEXT.get() + 1);
    TREES.with_borrow_mut(|trees| trees.insert(handle, Vec::new()));
    handle
}

unsafe extern "C" fn destroy(handle: u64) {
    let children = TREES.with_borrow_mut(|trees| trees.remove(&handle).expect("destroyed twice or borrowed child destroyed"));
    for child in children {
        unsafe { destroy(child) };
    }
    FREED.set(FREED.get() + 1);
}

unsafe extern "C" fn clear(handle: u64) {
    let children = TREES.with_borrow_mut(|trees| std::mem::take(trees.get_mut(&handle).unwrap()));
    for child in children {
        unsafe { destroy(child) };
    }
}

unsafe extern "C" fn add(parent: u64, child: u64) {
    TREES.with_borrow_mut(|trees| trees.get_mut(&parent).unwrap().push(child));
}

unsafe extern "C" fn first(handle: u64) -> u64 {
    TREES.with_borrow(|trees| trees[&handle].first().copied().unwrap_or(0))
}

unsafe extern "C" fn copy(handle: u64) -> u64 {
    let children = TREES.with_borrow(|trees| trees[&handle].clone());
    let root = unsafe { create(c"copy".as_ptr()) };
    for child in children {
        unsafe { add(root, copy(child)) };
    }
    root
}

unsafe extern "C" fn get_string(_: u64, _: *const c_char, default: *const c_char) -> *const c_char {
    default
}

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    macro_rules! table {
        ($ty:ty) => {{
            static TABLE: LazyLock<$ty> = LazyLock::new(<$ty>::default);
            std::ptr::from_ref(&*TABLE).cast()
        }};
    }
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"S2RPlayerApi" => table!(S2RPlayerApi),
        b"S2RListenerApi" => {
            static TABLE: S2RListenerApi = S2RListenerApi {
                unregister_listener: None,
                register_listener_with_priority: None,
            };
            std::ptr::from_ref(&TABLE).cast()
        }
        b"S2RSchemaApi" => table!(S2RSchemaApi),
        b"S2REventApi" => table!(S2REventApi),
        b"S2RCommandApi" => table!(S2RCommandApi),
        b"S2RConsoleApi" => table!(S2RConsoleApi),
        b"S2RTimerApi" => table!(S2RTimerApi),
        b"S2RConVarApi" => table!(S2RConVarApi),
        b"S2REntityApi" => {
            static API: LazyLock<S2REntityApi> = LazyLock::new(|| S2REntityApi {
                create_entity_by_name: Some(create_entity),
                spawn_entity_by_classname: Some(spawn_by_classname),
                dispatch_spawn: Some(spawn),
                ..Default::default()
            });
            std::ptr::from_ref(&*API).cast()
        }
        b"S2RTransmitApi" => table!(S2RTransmitApi),
        b"S2RUserMessageApi" => table!(S2RUserMessageApi),
        b"S2REngineApi" => table!(S2REngineApi),
        b"S2RKeyValuesApi" => {
            static API: LazyLock<S2RKeyValuesApi> = LazyLock::new(|| S2RKeyValuesApi {
                kv_create: Some(create),
                kv_destroy: Some(destroy),
                kv_clear: Some(clear),
                kv_make_copy: Some(copy),
                kv_add_sub_key: Some(add),
                kv_get_first_sub_key: Some(first),
                kv_get_string: Some(get_string),
                entity_kv_create: Some(create_entity_keys),
                entity_kv_release: Some(release_entity_keys),
                entity_kv_set_value: Some(set_entity_value),
                ..Default::default()
            });
            std::ptr::from_ref(&*API).cast()
        }
        b"S2RTranslationApi" => {
            static API: std::sync::LazyLock<source2rust_abi::S2RTranslationApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RTranslationApi::default);
            (&*API as *const source2rust_abi::S2RTranslationApi).cast()
        }
        b"S2RNavMeshApi" => {
            static API: std::sync::LazyLock<source2rust_abi::S2RNavMeshApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RNavMeshApi::default);
            std::ptr::from_ref(&*API).cast()
        }
        b"S2RTraceApi" => {
            static TRACE: std::sync::LazyLock<source2rust_abi::S2RTraceApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RTraceApi::default);
            (&*TRACE as *const source2rust_abi::S2RTraceApi).cast()
        }
        b"S2RCustomHudApi" => {
            static CUSTOM_HUD: std::sync::LazyLock<source2rust_abi::S2RCustomHudApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RCustomHudApi::default);
            std::ptr::from_ref(&*CUSTOM_HUD).cast()
        }
        _ => std::ptr::null(),
    }
}

unsafe extern "C" fn log(_: u32, _: *const c_char) {}

unsafe extern "C" fn create_entity_keys() -> u64 {
    assert_eq!(ENTITY_REFS.replace(1), 0);
    7
}

unsafe extern "C" fn release_entity_keys(handle: u64) {
    assert_eq!(handle, 7);
    assert!(ENTITY_REFS.get() > 0);
    ENTITY_REFS.set(ENTITY_REFS.get() - 1);
}

unsafe extern "C" fn create_entity(_: *const c_char) -> i32 {
    17
}

unsafe extern "C" fn spawn_by_classname(classname: *const c_char, keys: u64) -> i32 {
    if unsafe { CStr::from_ptr(classname) } != c"info_target" {
        return INVALID_ENTITY_HANDLE;
    }
    if keys != 0 {
        assert_eq!(keys, 7);
        assert_eq!(ENTITY_REFS.replace(2), 1);
    }
    -2
}

unsafe extern "C" fn spawn(object: *const S2RSchemaObject, keys: u64) -> bool {
    assert_eq!(unsafe { (*object).entity_handle }, 17);
    if keys != 0 {
        assert_eq!(keys, 7);
        assert_eq!(ENTITY_REFS.get(), 1);
        ENTITY_REFS.set(2); // Simulate the spawn queue retaining its own reference.
        SPAWNED_WITH_KEYS.set(true);
    }
    true
}

unsafe extern "C" fn set_entity_value(handle: u64, key: *const c_char, kind: S2REntityKeyValueType, value: *const c_void) -> bool {
    assert_eq!(handle, 7);
    assert_eq!(unsafe { CStr::from_ptr(key) }, c"origin");
    assert_eq!(kind, S2REntityKeyValueType::Vector);
    assert_eq!(unsafe { *value.cast::<[f32; 3]>() }, [1.0, 2.0, 3.0]);
    true
}

#[test]
fn spawn_by_classname_releases_the_callers_reference_on_success_and_failure() {
    use source2rust_cs2::{entities, entity_keyvalues::EntityKeyValues};

    let host = S2RHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&host) });
    assert!(entities::spawn_entity_by_classname("info_target", None).is_some());
    assert!(entities::spawn_entity_by_classname("info_target", Some(EntityKeyValues::new())).is_some());
    assert_eq!(ENTITY_REFS.get(), 1);
    unsafe { release_entity_keys(7) };
    assert!(entities::spawn_entity_by_classname("no_such_class", Some(EntityKeyValues::new())).is_none());
    assert_eq!(ENTITY_REFS.get(), 0);
    source2rust_host::clear_host();
}

#[test]
fn spawn_parameters_keep_separate_caller_and_engine_references() {
    use source2rust_cs2::{entities, entity_keyvalues::EntityKeyValues, schema::Vector};

    let host = S2RHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&host) });
    let entity = entities::create_entity_by_name("func_button").unwrap();
    entity.dispatch_spawn(None);
    assert!(!SPAWNED_WITH_KEYS.get());

    {
        let mut keys = EntityKeyValues::new();
        keys.set_vector("origin", Vector { x: 1.0, y: 2.0, z: 3.0 });
        entity.dispatch_spawn(Some(&keys));
        assert!(SPAWNED_WITH_KEYS.get());
        assert_eq!(ENTITY_REFS.get(), 2);
    }
    assert_eq!(ENTITY_REFS.get(), 1);
    unsafe { release_entity_keys(7) }; // Spawn queue releases its reference later.
    assert_eq!(ENTITY_REFS.get(), 0);

    let failure = std::panic::catch_unwind(|| {
        let mut keys = EntityKeyValues::new();
        keys.set_vector("invalid\0key", Vector::default());
    });
    assert!(failure.is_err());
    assert_eq!(ENTITY_REFS.get(), 0);
    source2rust_host::clear_host();
}

#[test]
fn trees_transfer_ownership_and_release_once_including_on_unwind() {
    let host = S2RHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&host) });

    {
        let mut root = KeyValues::new("root");
        root.add_sub_key(KeyValues::new("child"));
        assert_eq!(FREED.get(), 0);
        assert!(root.first_sub_key().is_some());
        assert_eq!(FREED.get(), 0);

        let copy = root.make_copy();
        assert_eq!(TREES.with_borrow(HashMap::len), 4);
        drop(copy);
        assert_eq!(FREED.get(), 2);

        root.clear();
        assert_eq!(FREED.get(), 3);
        assert!(root.first_sub_key().is_none());
        assert_eq!(root.get_string("missing", "fallback"), "fallback");
    }
    assert_eq!(FREED.get(), 4);
    assert!(TREES.with_borrow(HashMap::is_empty));

    let failure = std::panic::catch_unwind(|| {
        let mut root = KeyValues::new("root");
        root.add_sub_key(KeyValues::new("child"));
        let _ = KeyValues::new("invalid\0name");
    });
    assert!(failure.is_err());
    assert_eq!(FREED.get(), 6);
    assert!(TREES.with_borrow(HashMap::is_empty));

    let mut root = KeyValues::new("remaining");
    root.add_sub_key(KeyValues::new("child"));
    let copy = root.first_sub_key().unwrap().make_copy();
    source2rust_host::clear_host();
    drop(root);
    drop(copy);
    assert_eq!(FREED.get(), 9);
    assert!(TREES.with_borrow(HashMap::is_empty));
}
