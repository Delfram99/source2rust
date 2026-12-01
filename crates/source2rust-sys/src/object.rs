use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
use core::ops::Deref;
use core::pin::Pin;
use core::ptr::NonNull;

use crate::{CallError, Sdk};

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

impl<T> sealed::Sealed for Object<'_, T> {}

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

/// A const native view. Only const C++ operations are available on this view.
pub struct ConstObject<'sdk, T> {
    pub(crate) sdk: &'sdk Sdk,
    pub(crate) pointer: NonNull<T>,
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

impl<T> sealed::Sealed for ConstObject<'_, T> {}

impl<T> AsNative<T> for ConstObject<'_, T> {
    fn as_ptr(&self) -> *const T {
        self.pointer.as_ptr()
    }
}

/// An explicitly selected, trivially copyable native value stored without a heap allocation.
/// Native code must not retain its address across moves or after it is dropped.
pub struct Value<'sdk, T> {
    pub(crate) sdk: &'sdk Sdk,
    storage: UnsafeCell<MaybeUninit<T>>,
}

impl<'sdk, T> Value<'sdk, T> {
    /// # Safety
    /// A successful initializer must write a trivially copyable value and must not retain its address.
    pub(crate) unsafe fn construct(sdk: &'sdk Sdk, initialize: impl FnOnce(*mut T) -> Result<(), CallError>) -> Result<Self, CallError> {
        let mut storage = MaybeUninit::<T>::uninit();
        initialize(storage.as_mut_ptr())?;

        Ok(Self {
            sdk,
            storage: UnsafeCell::new(storage),
        })
    }

    /// The pointer is invalidated when this value moves or is dropped.
    pub fn as_ptr(&self) -> *mut T {
        self.storage.get().cast()
    }

    pub fn as_const(&self) -> ConstObject<'_, T> {
        ConstObject {
            sdk: self.sdk,
            pointer: NonNull::new(self.as_ptr()).expect("inline storage is nonnull"),
        }
    }
}

impl<T> sealed::Sealed for Value<'_, T> {}

impl<T> AsNative<T> for Value<'_, T> {
    fn as_ptr(&self) -> *const T {
        self.as_ptr()
    }
}

impl<T> AsNativeMut<T> for Value<'_, T> {
    fn as_mut_ptr(&self) -> *mut T {
        self.as_ptr()
    }
}

/// A C++ value constructed in pinned Rust storage, destroyed before that storage is freed.
/// Its creation is unsafe: the host and any resources retained by C++ must outlive this value,
/// including its destructor. Never pass its pointer to an operation that deletes the object.
pub struct Owned<'sdk, T> {
    object: Object<'sdk, T>,
    _storage: Pin<Box<MaybeUninit<T>>>,
    destroy: Option<unsafe extern "C" fn(*mut T) -> bool>,
}

impl<'sdk, T> Owned<'sdk, T> {
    /// Returns the pinned storage pointer. It must not be freed by a native allocator.
    pub fn as_ptr(&self) -> *mut T {
        self.object.pointer.as_ptr()
    }

    /// # Safety
    /// On success the initializer must leave a live native value at the supplied address.
    /// Its resources and the provider of its optional destructor must outlive the owner.
    pub(crate) unsafe fn construct(
        sdk: &'sdk Sdk,
        destroy: Option<unsafe extern "C" fn(*mut T) -> bool>,
        initialize: impl FnOnce(*mut T) -> Result<(), CallError>,
    ) -> Result<Self, CallError> {
        let mut storage = Box::pin(MaybeUninit::<T>::uninit());
        // SAFETY: Only the address is taken; the pinned allocation stays in the owner.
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
            // SAFETY: Construction paired this destructor with the live value in pinned storage.
            unsafe { destroy(self.object.pointer.as_ptr()) };
        }
    }
}

impl<T> sealed::Sealed for Owned<'_, T> {}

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
