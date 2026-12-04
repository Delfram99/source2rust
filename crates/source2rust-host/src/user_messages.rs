use std::ffi::CStr;
use std::marker::PhantomData;
use std::rc::Rc;

pub use source2rust_abi::RSMessageRecipient as DirectRecipient;
pub use source2rust_abi::RSUserMessageValueType as ValueType;
use source2rust_abi::{RSUserMessageApi, RSUserMessageCallback};

use crate::host::{user_message_api, with_c_str};
use crate::{ApiError, expect_api};

pub struct UserMessage<'a> {
    handle: u64,
    _lifetime: PhantomData<&'a ()>,
    _local: PhantomData<Rc<()>>,
}

/// # Safety
/// The handle must stay valid for this callback and belong to the active plugin.
pub unsafe fn with_message<R>(handle: u64, call: impl for<'a> FnOnce(UserMessage<'a>) -> R) -> R {
    call(UserMessage {
        handle,
        _lifetime: PhantomData,
        _local: PhantomData,
    })
}

fn success(value: bool) -> Result<(), ApiError> {
    if value { Ok(()) } else { Err(ApiError::UserMessageOperationFailed) }
}

fn read_buffer(mut call: impl FnMut(*mut u8, u32, *mut u32) -> bool) -> Result<Vec<u8>, ApiError> {
    let mut stack = [0; 512];
    let mut length = u32::MAX;
    if call(stack.as_mut_ptr(), stack.len() as u32, &mut length) {
        return Ok(stack[..length as usize].to_vec());
    }

    if length == u32::MAX || length <= stack.len() as u32 {
        return Err(ApiError::UserMessageOperationFailed);
    }

    let mut buffer = vec![0; length as usize];
    success(call(buffer.as_mut_ptr(), length, &mut length))?;
    buffer.truncate(length as usize);
    Ok(buffer)
}

impl UserMessage<'_> {
    pub fn direct_recipient(&self) -> Result<Option<DirectRecipient>, ApiError> {
        let function = user_message_api()?
            .umsg_get_direct_recipient
            .ok_or(ApiError::FunctionNotAvailable)?;
        let mut recipient = DirectRecipient::default();
        // SAFETY: The host validates the callback handle and writes only during the call.
        Ok(unsafe { function(self.handle, &mut recipient) }.then_some(recipient))
    }

    pub fn sender_slot(&self) -> Result<Option<i32>, ApiError> {
        let function = user_message_api()?.umsg_get_sender.ok_or(ApiError::FunctionNotAvailable)?;
        let slot = unsafe { function(self.handle) };
        Ok((slot >= 0).then_some(slot))
    }

    pub fn type_name(&self) -> Result<String, ApiError> {
        let function = user_message_api()?.umsg_get_type_name.ok_or(ApiError::FunctionNotAvailable)?;
        let pointer = unsafe { function(self.handle) };

        if pointer.is_null() {
            return Err(ApiError::UserMessageOperationFailed);
        }

        Ok(unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned())
    }

    pub fn name(&self) -> Result<String, ApiError> {
        let function = user_message_api()?.umsg_get_name.ok_or(ApiError::FunctionNotAvailable)?;
        let pointer = unsafe { function(self.handle) };

        if pointer.is_null() {
            return Err(ApiError::UserMessageOperationFailed);
        }

        Ok(unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned())
    }

    pub fn id(&self) -> Result<i32, ApiError> {
        let function = user_message_api()?.umsg_get_id.ok_or(ApiError::FunctionNotAvailable)?;
        let id = unsafe { function(self.handle) };
        if id < 0 {
            Err(ApiError::UserMessageOperationFailed)
        } else {
            Ok(id)
        }
    }

    pub fn recipients(&self) -> Result<u64, ApiError> {
        let function = user_message_api()?.umsg_get_recipients.ok_or(ApiError::FunctionNotAvailable)?;
        let mut value = 0;
        success(unsafe { function(self.handle, &mut value) })?;
        Ok(value)
    }

    pub fn set_recipients(&self, mask: u64) -> Result<(), ApiError> {
        let function = user_message_api()?.umsg_set_recipients.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.handle, mask) })
    }

    pub fn reliable(&self) -> Result<bool, ApiError> {
        let function = user_message_api()?.umsg_get_reliable.ok_or(ApiError::FunctionNotAvailable)?;
        let mut value = 0;
        success(unsafe { function(self.handle, &mut value) })?;
        Ok(value != 0)
    }

    pub fn set_reliable(&self, value: bool) -> Result<(), ApiError> {
        let function = user_message_api()?.umsg_set_reliable.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.handle, value) })
    }

    pub fn read<const N: usize>(&self, field: &str, index: i32, kind: ValueType) -> Result<[u8; N], ApiError> {
        let function = user_message_api()?.umsg_read.ok_or(ApiError::FunctionNotAvailable)?;
        let mut output = [0; N];
        with_c_str(field, |field| {
            success(unsafe { function(self.handle, field.as_ptr(), index, kind, output.as_mut_ptr(), N as u32) })
        })?;
        Ok(output)
    }

    pub fn write(&self, field: &str, index: i32, kind: ValueType, bytes: &[u8]) -> Result<(), ApiError> {
        let function = user_message_api()?.umsg_write.ok_or(ApiError::FunctionNotAvailable)?;
        let size = u32::try_from(bytes.len()).map_err(|_| ApiError::UserMessageOperationFailed)?;
        with_c_str(field, |field| {
            success(unsafe { function(self.handle, field.as_ptr(), index, kind, bytes.as_ptr(), size) })
        })
    }

    pub fn read_bytes(&self, field: &str, index: i32) -> Result<Vec<u8>, ApiError> {
        let function = user_message_api()?.umsg_read_string.ok_or(ApiError::FunctionNotAvailable)?;

        with_c_str(field, |field| {
            read_buffer(|output, capacity, length| unsafe { function(self.handle, field.as_ptr(), index, output, capacity, length) })
        })
    }

    pub fn write_bytes(&self, field: &str, index: i32, bytes: &[u8]) -> Result<(), ApiError> {
        let function = user_message_api()?.umsg_write_string.ok_or(ApiError::FunctionNotAvailable)?;
        let length = u32::try_from(bytes.len()).map_err(|_| ApiError::UserMessageOperationFailed)?;
        with_c_str(field, |field| {
            success(unsafe { function(self.handle, field.as_ptr(), index, bytes.as_ptr(), length) })
        })
    }

    pub fn read_string(&self, field: &str, index: i32) -> Result<String, ApiError> {
        Ok(decode_text(self.read_bytes(field, index)?))
    }

    pub fn has_field(&self, field: &str) -> Result<bool, ApiError> {
        let function = user_message_api()?.umsg_has_field.ok_or(ApiError::FunctionNotAvailable)?;
        let mut value = 0;
        with_c_str(field, |field| success(unsafe { function(self.handle, field.as_ptr(), &mut value) }))?;
        Ok(value != 0)
    }

    pub fn repeated_count(&self, field: &str) -> Result<i32, ApiError> {
        let function = user_message_api()?.umsg_repeated_count.ok_or(ApiError::FunctionNotAvailable)?;
        let mut count = 0;
        with_c_str(field, |field| success(unsafe { function(self.handle, field.as_ptr(), &mut count) }))?;
        Ok(count)
    }

    pub fn remove_repeated(&self, field: &str, index: i32) -> Result<(), ApiError> {
        let function = user_message_api()?.umsg_remove_repeated.ok_or(ApiError::FunctionNotAvailable)?;
        with_c_str(field, |field| success(unsafe { function(self.handle, field.as_ptr(), index) }))
    }

    pub fn add_message(&self, field: &str) -> Result<i32, ApiError> {
        let function = user_message_api()?.umsg_add_message.ok_or(ApiError::FunctionNotAvailable)?;
        let mut index = 0;
        with_c_str(field, |field| success(unsafe { function(self.handle, field.as_ptr(), &mut index) }))?;
        Ok(index)
    }

    pub fn clear_field(&self, field: &str) -> Result<(), ApiError> {
        let function = user_message_api()?.umsg_clear_field.ok_or(ApiError::FunctionNotAvailable)?;
        with_c_str(field, |field| success(unsafe { function(self.handle, field.as_ptr()) }))
    }

    pub fn debug_string(&self) -> Result<String, ApiError> {
        let function = user_message_api()?.umsg_debug_string.ok_or(ApiError::FunctionNotAvailable)?;
        let bytes = read_buffer(|output, capacity, length| unsafe { function(self.handle, output, capacity, length) })?;
        Ok(decode_text(bytes))
    }
}

fn decode_text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(std::string::FromUtf8Error::into_utf8_lossy)
}

pub struct OwnedUserMessage {
    handle: Option<u64>,
    _local: PhantomData<Rc<()>>,
}

impl OwnedUserMessage {
    pub fn create(name: &str) -> Result<Self, ApiError> {
        let function = user_message_api()?.umsg_create.ok_or(ApiError::FunctionNotAvailable)?;
        let handle = with_c_str(name, |name| Ok(unsafe { function(name.as_ptr()) }))?;
        Self::from_handle(handle)
    }

    pub fn create_by_id(message_id: impl TryInto<i32>) -> Result<Self, ApiError> {
        let message_id = message_id.try_into().map_err(|_| ApiError::UserMessageOperationFailed)?;
        let function = user_message_api()?.umsg_create_by_id.ok_or(ApiError::FunctionNotAvailable)?;
        Self::from_handle(unsafe { function(message_id) })
    }

    fn from_handle(handle: u64) -> Result<Self, ApiError> {
        if handle == 0 {
            return Err(ApiError::UserMessageOperationFailed);
        }

        Ok(Self {
            handle: Some(handle),
            _local: PhantomData,
        })
    }

    pub fn message(&self) -> UserMessage<'_> {
        UserMessage {
            handle: self.handle.expect("owned message"),
            _lifetime: PhantomData,
            _local: PhantomData,
        }
    }

    /// Consumes the message, including when a hook blocks it.
    pub fn send(mut self) -> Result<(), ApiError> {
        let function = user_message_api()?.umsg_send.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.handle.take().expect("owned message")) })
    }
}

impl Drop for OwnedUserMessage {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take()
            && let Ok(api) = user_message_api()
            && let Some(destroy) = api.umsg_destroy
        {
            unsafe { destroy(handle) };
        }
    }
}

/// Explicit removal handle for a user-message hook; dropping it does not unregister.
pub struct UserMessageHook {
    message_id: i32,
    mode: i32,
    incoming: bool,
    callback: RSUserMessageCallback,
    _local: PhantomData<Rc<()>>,
}

impl UserMessageHook {
    /// Removes this user-message hook before plugin unload.
    #[track_caller]
    pub fn unregister(self) {
        let result = user_message_api().and_then(|api| {
            let function = api.umsg_unhook.ok_or(ApiError::FunctionNotAvailable)?;
            success(unsafe { function(self.message_id, self.mode, self.incoming, self.callback) })
        });
        expect_api(result, "user_message.unregister");
    }
}

/// # Safety
/// The callback must obey the UserMessage ABI and remain valid until removed or plugin unload.
pub unsafe fn register(
    message_id: impl TryInto<i32>,
    mode: i32,
    incoming: bool,
    callback: RSUserMessageCallback,
) -> Result<UserMessageHook, ApiError> {
    let message_id = message_id.try_into().map_err(|_| ApiError::UserMessageOperationFailed)?;
    let function = user_message_api()?.umsg_hook.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(message_id, mode, incoming, callback) })?;
    Ok(UserMessageHook {
        message_id,
        mode,
        incoming,
        callback,
        _local: PhantomData,
    })
}

pub struct UserMessageRegistration {
    pub register: fn() -> Result<UserMessageHook, ApiError>,
}

inventory::collect!(UserMessageRegistration);

pub fn register_all() -> Result<(), ApiError> {
    for registration in inventory::iter::<UserMessageRegistration> {
        (registration.register)()?;
    }

    Ok(())
}

/// # Safety
/// The plugin must have stopped executing its callbacks before cleanup.
pub unsafe fn clear_plugin(plugin_id: usize) {
    if let Ok(RSUserMessageApi {
        clear_plugin: Some(clear), ..
    }) = user_message_api()
    {
        unsafe { clear(plugin_id) };
    }
}
