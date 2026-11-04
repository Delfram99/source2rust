use core::marker::PhantomData;
use core::mem::MaybeUninit;
use core::ops::Deref;
use core::pin::Pin;
use core::ptr::NonNull;
use std::rc::Rc;

use crate::{CallError, Sdk};

/// An owned native registration. It can be stored alongside or independently of the SDK.
/// Cancel live registrations in the owning plugin's game-thread context. The native owner must
/// remain alive until removal, including across map changes. A forgotten registration
/// is removed before its plugin unloads. Callbacks run on the game thread.
#[must_use = "keep the subscription alive to retain the registration"]
pub struct Subscription {
    epoch: u64,
    token: u64,
    cancel: unsafe extern "C" fn(u64, *mut bool) -> bool,
    _thread: PhantomData<Rc<()>>,
}

impl Subscription {
    pub(crate) fn new(sdk: &Sdk, token: u64, cancel: unsafe extern "C" fn(u64, *mut bool) -> bool) -> Option<Self> {
        if token == 0 {
            return None;
        }
        Some(Self {
            epoch: sdk.epoch,
            token,
            cancel,
            _thread: PhantomData,
        })
    }

    /// Cancels this registration in its owning plugin's game-thread context.
    /// An exception leaves the token available for retry. Returns `false` if the
    /// registration was already absent or its host session has ended.
    pub fn unsubscribe(&mut self) -> Result<bool, CallError> {
        if self.token == 0 || self.epoch != crate::host_epoch() {
            self.token = 0;
            return Ok(false);
        }
        let mut removed = false;
        if !unsafe { (self.cancel)(self.token, &mut removed) } {
            return Err(CallError::NativeException);
        }
        self.token = 0;
        Ok(removed)
    }

    /// Identifies the registration for native diagnostics; it is not an owned handle.
    pub fn token(&self) -> u64 {
        self.token
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        let _ = self.unsubscribe();
    }
}

mod sealed {
    pub trait Sealed {}
}

/// A typed native object; this trait does not assert that its pointee is still alive.
pub trait AsNative<T>: sealed::Sealed {
    fn as_ptr(&self) -> *const T;
}

/// A native object whose C++ type is not const. Aliasing rules still apply.
pub trait AsNativeMut<T>: AsNative<T> {
    fn as_mut_ptr(&self) -> *mut T;
}

/// A borrowed native object tied to the SDK connection. It does not own the pointee.
/// Game events and native calls can invalidate it; using its methods remains unsafe.
pub struct Object<'sdk, T> {
    pub(crate) sdk: &'sdk Sdk,
    pub(crate) pointer: NonNull<T>,
}

/// A const native view. Only const C++ operations are available on this view.
pub struct ConstObject<'sdk, T> {
    pub(crate) sdk: &'sdk Sdk,
    pub(crate) pointer: NonNull<T>,
}

/// A C++ value constructed in pinned Rust storage, destroyed before that storage is freed.
/// Its creation is unsafe: the host and any resources retained by C++ must outlive this value,
/// including its destructor. Never pass its pointer to an operation that deletes the object.
pub struct Owned<'sdk, T> {
    object: Object<'sdk, T>,
    _storage: Pin<Box<MaybeUninit<T>>>,
    destroy: Option<unsafe extern "C" fn(*mut T) -> bool>,
}

impl<'sdk, T> Object<'sdk, T> {
    /// Wraps a borrowed pointer without taking ownership. A null pointer returns `None`.
    ///
    /// # Safety
    /// The pointer must refer to a correctly aligned, initialized native `T` on the game thread.
    /// Keep the host and pointee alive whenever the view or its descendants are used.
    pub unsafe fn from_raw(sdk: &'sdk Sdk, pointer: *mut T) -> Option<Self> {
        NonNull::new(pointer).map(|pointer| Self { sdk, pointer })
    }

    pub fn as_ptr(&self) -> *mut T {
        self.pointer.as_ptr()
    }

    pub fn as_const(&self) -> ConstObject<'_, T> {
        ConstObject {
            sdk: self.sdk,
            pointer: self.pointer,
        }
    }
}

impl<'sdk, T> ConstObject<'sdk, T> {
    /// Wraps a borrowed const pointer without taking ownership. A null pointer returns `None`.
    ///
    /// # Safety
    /// The pointer must refer to a correctly aligned, initialized native `T` on the game thread.
    /// Keep the host and pointee alive whenever the view or its descendants are used.
    pub unsafe fn from_raw(sdk: &'sdk Sdk, pointer: *const T) -> Option<Self> {
        NonNull::new(pointer.cast_mut()).map(|pointer| Self { sdk, pointer })
    }

    pub fn as_ptr(&self) -> *const T {
        self.pointer.as_ptr()
    }
}

impl<'sdk, T> Owned<'sdk, T> {
    /// Returns the pinned storage pointer. It must not be freed by a native allocator.
    pub fn as_ptr(&self) -> *mut T {
        self.object.pointer.as_ptr()
    }

    pub(crate) unsafe fn construct(
        sdk: &'sdk Sdk,
        destroy: Option<unsafe extern "C" fn(*mut T) -> bool>,
        initialize: impl FnOnce(*mut T) -> Result<(), CallError>,
    ) -> Result<Self, CallError> {
        let mut storage = Box::pin(MaybeUninit::<T>::uninit());
        let pointer = unsafe { storage.as_mut().get_unchecked_mut().as_mut_ptr() };
        initialize(pointer)?;
        Ok(Self {
            object: Object {
                sdk,
                pointer: NonNull::new(pointer).expect("Box allocation is nonnull"),
            },
            _storage: storage,
            destroy,
        })
    }
}

impl<'sdk, T> Deref for Owned<'sdk, T> {
    type Target = Object<'sdk, T>;

    fn deref(&self) -> &Self::Target {
        &self.object
    }
}

impl<T> Drop for Owned<'_, T> {
    fn drop(&mut self) {
        if let Some(destroy) = self.destroy {
            unsafe { destroy(self.object.pointer.as_ptr()) };
        }
    }
}

impl<T> sealed::Sealed for Object<'_, T> {}
impl<T> sealed::Sealed for ConstObject<'_, T> {}
impl<T> sealed::Sealed for Owned<'_, T> {}

impl<T> AsNative<T> for Object<'_, T> {
    fn as_ptr(&self) -> *const T {
        self.pointer.as_ptr()
    }
}
impl<T> AsNativeMut<T> for Object<'_, T> {
    fn as_mut_ptr(&self) -> *mut T {
        self.pointer.as_ptr()
    }
}
impl<T> AsNative<T> for ConstObject<'_, T> {
    fn as_ptr(&self) -> *const T {
        self.pointer.as_ptr()
    }
}
impl<T> AsNative<T> for Owned<'_, T> {
    fn as_ptr(&self) -> *const T {
        self.object.pointer.as_ptr()
    }
}
impl<T> AsNativeMut<T> for Owned<'_, T> {
    fn as_mut_ptr(&self) -> *mut T {
        self.object.pointer.as_ptr()
    }
}
