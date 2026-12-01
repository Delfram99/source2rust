use core::marker::PhantomData;
use std::rc::Rc;

use crate::{CallError, Sdk};

/// The action returned by a generated virtual-hook callback.
#[repr(i32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookAction {
    Ignore = 0,
    Override = 1,
    Supersede = 2,
}

/// An owned native registration. It can be stored alongside or independently of the SDK.
/// Cancel live registrations in the owning plugin's game-thread context. The native owner must
/// remain alive until removal, including across map changes. A forgotten registration
/// is removed before its plugin unloads. Registrations explicitly allowing worker callbacks
/// require synchronized userdata; those callbacks must not call game-thread APIs.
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
        if self.token == 0 || self.epoch != source2rust_host::host_epoch() {
            self.token = 0;
            return Ok(false);
        }

        let mut removed = false;
        // SAFETY: The registration belongs to the current host epoch and the output lives through the call.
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
