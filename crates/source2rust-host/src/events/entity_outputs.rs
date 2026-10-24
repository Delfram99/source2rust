use std::borrow::Cow;
use std::ffi::{CString, c_void};
use std::marker::PhantomData;
use std::rc::Rc;

use source2rust_abi::{S2REntityOutput, S2REntityOutputCallback, S2RSchemaValueType};

use crate::host::{entity_api, with_c_str};
use crate::{ApiError, expect_api, string_from_c_ptr};

#[derive(Clone, Copy)]
pub struct EntityOutput<'a> {
    raw: &'a S2REntityOutput,
    _local: PhantomData<Rc<()>>,
}

pub struct Variant<'a> {
    pointer: *mut c_void,
    _lifetime: PhantomData<&'a Rc<()>>,
}

/// # Safety
/// The output, variant, and strings must remain valid until `call` returns.
/// The variant must permit writes, including replacement of its owned string.
pub unsafe fn with_output<R>(pointer: *const S2REntityOutput, call: impl for<'a> FnOnce(EntityOutput<'a>, Variant<'a>) -> R) -> R {
    let raw = unsafe { pointer.as_ref() }.expect("entity output callback received null");
    call(
        EntityOutput { raw, _local: PhantomData },
        Variant {
            pointer: raw.value,
            _lifetime: PhantomData,
        },
    )
}

impl<'a> EntityOutput<'a> {
    pub fn name(&self) -> Cow<'a, str> {
        unsafe { string_from_c_ptr(self.raw.name) }
    }

    pub fn class_name(&self) -> Cow<'a, str> {
        unsafe { string_from_c_ptr(self.raw.class_name) }
    }

    pub fn address(&self) -> usize {
        self.raw.output as usize
    }

    pub fn activator(&self) -> i32 {
        self.raw.activator
    }

    pub fn caller(&self) -> i32 {
        self.raw.caller
    }

    pub fn delay(&self) -> f32 {
        self.raw.delay
    }
}

fn success(value: bool) -> Result<(), ApiError> {
    if value { Ok(()) } else { Err(ApiError::EntityOperationFailed) }
}

impl Variant<'_> {
    /// # Safety
    /// The pointer is a live engine variant borrowed for the returned lifetime.
    pub(crate) unsafe fn borrowed(pointer: *mut c_void) -> Self {
        Self {
            pointer,
            _lifetime: PhantomData,
        }
    }

    pub fn field_type(&self) -> Result<i32, ApiError> {
        let function = entity_api()?.variant_get_type.ok_or(ApiError::FunctionNotAvailable)?;
        Ok(unsafe { function(self.pointer) })
    }

    pub fn get<T: VariantValue>(&self) -> Result<T, ApiError> {
        T::read(self)
    }

    pub fn set<T: VariantValue>(&mut self, value: T) -> Result<(), ApiError> {
        value.write(self)
    }

    pub fn set_string(&mut self, value: &str) -> Result<(), ApiError> {
        let function = entity_api()?.variant_set_string.ok_or(ApiError::FunctionNotAvailable)?;
        with_c_str(value, |text| success(unsafe { function(self.pointer, text.as_ptr()) }))
    }

    fn read(&self, kind: S2RSchemaValueType, bytes: &mut [u8]) -> Result<(), ApiError> {
        let function = entity_api()?.variant_read.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.pointer, kind, bytes.as_mut_ptr(), bytes.len() as u32) })
    }

    fn write(&mut self, kind: S2RSchemaValueType, bytes: &[u8]) -> Result<(), ApiError> {
        let function = entity_api()?.variant_write.ok_or(ApiError::FunctionNotAvailable)?;
        success(unsafe { function(self.pointer, kind, bytes.as_ptr(), bytes.len() as u32) })
    }
}

mod sealed {
    pub trait Sealed {}
}

/// Sealed conversion for output variants; supported types are i32, u32, f32, bool and String.
pub trait VariantValue: sealed::Sealed + Sized {
    #[doc(hidden)]
    fn read(value: &Variant<'_>) -> Result<Self, ApiError>;
    #[doc(hidden)]
    fn write(self, value: &mut Variant<'_>) -> Result<(), ApiError>;
}

macro_rules! variant_number {
    ($type:ty, $kind:ident) => {
        impl sealed::Sealed for $type {}
        impl VariantValue for $type {
            fn read(value: &Variant<'_>) -> Result<Self, ApiError> {
                let mut bytes = [0; size_of::<Self>()];
                value.read(S2RSchemaValueType::$kind, &mut bytes)?;
                Ok(Self::from_ne_bytes(bytes))
            }

            fn write(self, value: &mut Variant<'_>) -> Result<(), ApiError> {
                value.write(S2RSchemaValueType::$kind, &self.to_ne_bytes())
            }
        }
    };
}

variant_number!(i32, Int32);
variant_number!(u32, UInt32);
variant_number!(f32, Float32);

impl sealed::Sealed for bool {}
impl VariantValue for bool {
    fn read(value: &Variant<'_>) -> Result<Self, ApiError> {
        let mut bytes = [0];
        value.read(S2RSchemaValueType::Bool, &mut bytes)?;
        Ok(bytes[0] != 0)
    }

    fn write(self, value: &mut Variant<'_>) -> Result<(), ApiError> {
        value.write(S2RSchemaValueType::Bool, &[u8::from(self)])
    }
}

impl sealed::Sealed for String {}
impl VariantValue for String {
    fn read(value: &Variant<'_>) -> Result<Self, ApiError> {
        let function = entity_api()?.variant_get_string.ok_or(ApiError::FunctionNotAvailable)?;
        let mut stack = [0u8; 512];
        let mut length = 0;
        if unsafe { function(value.pointer, stack.as_mut_ptr(), stack.len(), &mut length) } {
            return Ok(String::from_utf8_lossy(&stack[..length]).into_owned());
        }
        if length <= stack.len() {
            return Err(ApiError::EntityOperationFailed);
        }
        let mut bytes = vec![0; length];
        success(unsafe { function(value.pointer, bytes.as_mut_ptr(), bytes.len(), &mut length) })?;
        bytes.truncate(length);
        Ok(String::from_utf8_lossy_owned(bytes))
    }

    fn write(self, value: &mut Variant<'_>) -> Result<(), ApiError> {
        value.set_string(&self)
    }
}

/// Explicit removal handle for an entity output hook; dropping it does not unregister.
pub struct EntityOutputHook {
    classname: CString,
    output: CString,
    mode: i32,
    callback: S2REntityOutputCallback,
    _local: PhantomData<Rc<()>>,
}

impl EntityOutputHook {
    /// Removes this output hook before plugin unload.
    #[track_caller]
    pub fn unregister(self) {
        let result = entity_api().and_then(|api| {
            let function = api.unhook_entity_output.ok_or(ApiError::FunctionNotAvailable)?;
            success(unsafe { function(self.classname.as_ptr(), self.output.as_ptr(), self.mode, self.callback) })
        });
        expect_api(result, "entity_output.unregister");
    }
}

/// # Safety
/// The callback must obey the entity output ABI and remain valid until removed or plugin unload.
pub unsafe fn register(classname: &str, output: &str, mode: i32, callback: S2REntityOutputCallback) -> Result<EntityOutputHook, ApiError> {
    let classname = CString::new(classname).map_err(|_| ApiError::InvalidString)?;
    let output = CString::new(output).map_err(|_| ApiError::InvalidString)?;
    let function = entity_api()?.hook_entity_output.ok_or(ApiError::FunctionNotAvailable)?;
    success(unsafe { function(classname.as_ptr(), output.as_ptr(), mode, callback) })?;
    Ok(EntityOutputHook {
        classname,
        output,
        mode,
        callback,
        _local: PhantomData,
    })
}

pub struct EntityOutputRegistration {
    pub register: fn() -> Result<EntityOutputHook, ApiError>,
}

inventory::collect!(EntityOutputRegistration);

pub fn register_all() -> Result<(), ApiError> {
    for registration in inventory::iter::<EntityOutputRegistration> {
        (registration.register)()?;
    }
    Ok(())
}

/// # Safety
/// The plugin must have stopped executing its callbacks before cleanup.
pub unsafe fn clear_plugin(plugin_id: usize) {
    if let Ok(api) = entity_api()
        && let Some(clear) = api.clear_plugin_entity_outputs
    {
        unsafe { clear(plugin_id) };
    }
}
