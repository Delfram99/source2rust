//! Linux plugin TLS. The game thread outlives the plugin, but plugin-owned
//! workers must have exited before the manager closes the library.

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_int, c_void};
use std::mem::{self, ManuallyDrop};
use std::ptr;
use std::sync::Mutex;

pub type Key = libc::pthread_key_t;
pub type Destructor = unsafe extern "C" fn(*mut c_void);

// Only emit these local bindings in the plugin cdylib. The host crate also
// links into the server and must not change its or other plugins' TLS.
#[doc(hidden)]
#[macro_export]
macro_rules! __plugin_tls {
    () => {
        #[allow(unsafe_code)]
        mod __source2rust_plugin_tls {
            use ::core::ffi::{c_int, c_void};
            use $crate::plugin_tls::{self, Destructor, Key};

            // SAFETY: ELF hidden visibility binds only references inside this
            // library. The three functions use the corresponding glibc ABI.
            ::core::arch::global_asm!(
                ".hidden __cxa_thread_atexit_impl",
                ".hidden pthread_key_create",
                ".hidden pthread_key_delete"
            );

            #[unsafe(no_mangle)]
            unsafe extern "C" fn __cxa_thread_atexit_impl(drop: Destructor, data: *mut c_void, dso: *mut c_void) -> c_int {
                // SAFETY: Forward the original TLS registration unchanged.
                unsafe { plugin_tls::register(drop, data, dso) }
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn pthread_key_create(key: *mut Key, drop: Option<Destructor>) -> c_int {
                // SAFETY: Forward the caller's output pointer and optional destructor.
                unsafe { plugin_tls::create_key(key, drop) }
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn pthread_key_delete(key: Key) -> c_int {
                // SAFETY: The caller owns the key.
                unsafe { plugin_tls::delete_key(key) }
            }
        }
    };
}

thread_local! {
    // Neither field may register its own destructor.
    static LOCAL: RefCell<ManuallyDrop<Vec<(Destructor, *mut c_void)>>> = RefCell::default();
    static CLEANING: Cell<bool> = const { Cell::new(false) };
}

static KEYS: Mutex<Vec<(Key, Option<Destructor>)>> = Mutex::new(Vec::new());

// PTHREAD_DESTRUCTOR_ITERATIONS on glibc. A destructor can set a new value.
const DESTRUCTOR_PASSES: usize = 4;

fn next(name: &CStr) -> *mut c_void {
    // SAFETY: A static NUL-terminated glibc symbol name. RTLD_NEXT skips our local definition.
    let address = unsafe { libc::dlsym(libc::RTLD_NEXT, name.as_ptr()) };
    assert!(!address.is_null(), "Missing glibc symbol {name:?}");
    address
}

/// # Safety
/// The caller supplies a valid __cxa_thread_atexit_impl registration.
pub unsafe fn register(drop: Destructor, data: *mut c_void, dso: *mut c_void) -> c_int {
    if crate::is_initialized() || CLEANING.get() {
        // glibc would pin the entire DSO until the game thread exits.
        LOCAL.with_borrow_mut(|entries| entries.push((drop, data)));
        return 0;
    }

    // SAFETY: Workers keep glibc's normal thread-exit semantics and DSO lifetime.
    unsafe {
        let register: unsafe extern "C" fn(Destructor, *mut c_void, *mut c_void) -> c_int =
            mem::transmute(next(c"__cxa_thread_atexit_impl"));
        register(drop, data, dso)
    }
}

/// # Safety
/// The caller supplies a writable key and a valid optional pthread destructor.
pub unsafe fn create_key(key: *mut Key, drop: Option<Destructor>) -> c_int {
    // SAFETY: Use the glibc ABI and read the output only on success.
    unsafe {
        let create: unsafe extern "C" fn(*mut Key, Option<Destructor>) -> c_int = mem::transmute(next(c"pthread_key_create"));
        let result = create(key, drop);
        if result == 0 {
            KEYS.lock().unwrap().push((*key, drop));
        }
        result
    }
}

/// # Safety
/// The key must be live and owned by this plugin.
pub unsafe fn delete_key(key: Key) -> c_int {
    KEYS.lock().unwrap().retain(|&(id, _)| id != key);
    // SAFETY: The caller owns the key, which is no longer tracked.
    unsafe { delete_native_key(key) }
}

unsafe fn delete_native_key(key: Key) -> c_int {
    // SAFETY: Call the real pthread_key_delete exactly once for this key.
    unsafe {
        let delete: unsafe extern "C" fn(Key) -> c_int = mem::transmute(next(c"pthread_key_delete"));
        delete(key)
    }
}

fn drain_locals() {
    while let Some((drop, data)) = LOCAL.with_borrow_mut(|entries| entries.pop()) {
        // SAFETY: Only this thread can access its registered destructors. Pop
        // each entry before calling it so nested registrations are safe.
        unsafe { drop(data) };
    }
}

/// # Safety
/// Call once on the game thread after all workers have joined, before dlclose.
pub unsafe fn cleanup() {
    CLEANING.set(true);
    drain_locals();

    // Keep keys live across passes. A destructor may reset its own value,
    // populate another key, or delete a key that is then reused elsewhere.
    let mut pending = Vec::new();
    for _ in 0..DESTRUCTOR_PASSES {
        pending.extend(KEYS.lock().unwrap().iter().map(|&(key, _)| key));
        let mut ran = false;
        while let Some(key) = pending.pop() {
            let current = KEYS.lock().unwrap().iter().find(|&&(id, _)| id == key).copied();
            let Some((_, Some(destructor))) = current else { continue };

            // SAFETY: The key is still ours and all workers have joined.
            // Clear the value before calling user code without the lock.
            unsafe {
                let data = libc::pthread_getspecific(key);
                if data.is_null() {
                    continue;
                }
                libc::pthread_setspecific(key, ptr::null_mut());
                destructor(data);
            }
            drain_locals();
            ran = true;
        }
        if !ran {
            break;
        }
    }

    let remaining = mem::take(&mut *KEYS.lock().unwrap());
    for (key, _) in remaining {
        // SAFETY: The registry excludes keys deleted by a destructor.
        unsafe { delete_native_key(key) };
    }
    drop(ManuallyDrop::into_inner(LOCAL.take()));
    CLEANING.set(false);
}

#[test]
fn destructor_can_rearm_then_release_its_key_to_another_library() {
    struct Probe {
        owned: Key,
        foreign: Option<Key>,
        calls: usize,
    }

    unsafe extern "C" fn replace(data: *mut c_void) {
        // SAFETY: The test keeps the probe alive through cleanup. Calling libc
        // directly simulates another library allocating outside our registry.
        unsafe {
            let probe = &mut *data.cast::<Probe>();
            probe.calls += 1;
            if probe.calls == 1 {
                libc::pthread_setspecific(probe.owned, data);
                return;
            }

            let mut key = 0;
            if delete_key(probe.owned) == 0 && libc::pthread_key_create(&mut key, None) == 0 {
                probe.foreign = Some(key);
            }
        }
    }

    let mut probe = Probe {
        owned: 0,
        foreign: None,
        calls: 0,
    };
    // SAFETY: All operations run on the owning test thread. The two foreign
    // keys must both remain allocated until we explicitly release them.
    unsafe {
        assert_eq!(create_key(&mut probe.owned, Some(replace)), 0);
        assert_eq!(libc::pthread_setspecific(probe.owned, ptr::from_mut(&mut probe).cast()), 0);
        cleanup();

        assert_eq!(probe.calls, 2);
        let foreign = probe.foreign.expect("destructor did not replace its key");
        let mut next = 0;
        assert_eq!(libc::pthread_key_create(&mut next, None), 0);
        assert_ne!(next, foreign, "cleanup deleted another library's key");
        assert_eq!(libc::pthread_key_delete(next), 0);
        assert_eq!(libc::pthread_key_delete(foreign), 0);
    }
}
