use source2rust_host::schema::SchemaObject;
use std::{
    collections::hash_map::DefaultHasher,
    ffi::CString,
    hash::{Hash, Hasher},
};

fn hash(value: &SchemaObject) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}

#[test]
fn path_identity_uses_name_contents_and_survives_thread_transfer() {
    // Keep equal names at different addresses to catch pointer-based equality.
    let class = Box::leak(CString::new("Example").unwrap().into_boxed_c_str());
    let field = Box::leak(CString::new("children").unwrap().into_boxed_c_str());
    assert_ne!(class.as_ptr(), c"Example".as_ptr());
    let left = SchemaObject::from_entity(17).follow(class, field).element(3).unwrap();
    let right = SchemaObject::from_entity(17).follow(c"Example", c"children").element(3).unwrap();
    assert_eq!(left, right);
    assert_eq!(hash(&left), hash(&right));
    assert_eq!(format!("{left:?}"), format!("{right:?}"));
    assert_ne!(left, SchemaObject::from_entity(18).follow(class, field).element(3).unwrap());
    assert_ne!(left, SchemaObject::from_entity(17).follow(class, field).element(4).unwrap());
    assert_ne!(left, SchemaObject::from_entity(17).follow(class, c"other").element(3).unwrap());
    fn send_sync<T: Send + Sync>() {}
    send_sync::<SchemaObject>();
    assert_eq!(std::thread::spawn(move || left).join().unwrap(), right);
}

#[test]
fn cloned_inline_and_spilled_paths_keep_navigation_steps_distinct() {
    let root = SchemaObject::from_entity(17);
    assert_ne!(root.skeleton_instance(), root.v_data());
    assert_ne!(root.v_data(), root.element(0).unwrap());
    let parent = root.follow(c"Entity", c"body").follow(c"Body", c"scene");
    let short = parent.skeleton_instance().follow(c"Skeleton", c"state");
    let long = short.follow(c"State", c"items").element(7).unwrap();
    let other = long.follow(c"Item", c"color");
    assert_eq!(short, parent.skeleton_instance().follow(c"Skeleton", c"state"));
    assert_eq!(long, short.follow(c"State", c"items").element(7).unwrap());
    assert_ne!(long, other);
    assert_eq!(long.clone(), long);
    assert_eq!(hash(&long.clone()), hash(&long));
    assert!(root.element(usize::MAX).is_err());
}
