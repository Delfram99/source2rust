use std::borrow::Cow;
use std::ffi::c_char;
use std::marker::PhantomData;
use std::rc::Rc;

use source2rust_abi::{S2RCommandArgs, S2RCommandCallback, S2RCommandListenerCallback};

use crate::ApiError;
use crate::host::{command_api, string_from_c_ptr, with_c_str};

/// Parsed command arguments borrowed from one invocation. Index zero excludes the command name.
#[derive(Debug)]
pub struct CommandArgs<'a> {
    values: Vec<Cow<'a, str>>,
    full: Cow<'a, str>,
    args: Cow<'a, str>,
}

impl CommandArgs<'_> {
    /// Returns the complete original command line, including its name.
    pub fn full(&self) -> &str {
        &self.full
    }

    /// Returns the command name, or an empty string for an empty command.
    pub fn command(&self) -> &str {
        self.values.first().map_or("", |value| value.as_ref())
    }

    /// Returns the original argument text without the command name.
    pub fn args_string(&self) -> &str {
        &self.args
    }

    /// Number of arguments, excluding the command name.
    pub fn count(&self) -> usize {
        self.values.len().saturating_sub(1)
    }

    /// Whether there are no arguments after the command name.
    pub fn is_empty(&self) -> bool {
        self.count() == 0
    }

    /// Index zero is the first argument after the command name.
    pub fn get(&self, index: usize) -> Option<&str> {
        self.values.get(1..)?.get(index).map(|value| value.as_ref())
    }

    /// Parses an argument using `FromStr`, returning `None` on absence or parse failure.
    pub fn get_parsed<T: std::str::FromStr>(&self, index: usize) -> Option<T> {
        self.get(index)?.parse().ok()
    }

    /// Returns an argument or the supplied fallback if absent.
    pub fn get_or<'a>(&'a self, index: usize, default: &'a str) -> &'a str {
        self.get(index).unwrap_or(default)
    }

    /// Parses an argument, returning the fallback if absent or invalid.
    pub fn get_parsed_or<T: std::str::FromStr>(&self, index: usize, default: T) -> T {
        self.get_parsed(index).unwrap_or(default)
    }

    /// Returns an argument or an English diagnostic for a missing argument.
    pub fn require(&self, index: usize) -> Result<&str, String> {
        self.get(index).ok_or_else(|| format!("Missing argument {}", index + 1))
    }

    /// Returns a parsed argument or an English diagnostic for missing/invalid input.
    pub fn require_parsed<T: std::str::FromStr>(&self, index: usize) -> Result<T, String> {
        let value = self.require(index)?;
        value.parse().map_err(|_| format!("Invalid argument {}: '{value}'", index + 1))
    }

    /// Iterates parsed arguments without the command name.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &str> {
        self.values.iter().skip(1).map(|value| value.as_ref())
    }

    /// Parses an argument as `i32`, returning `None` if absent or invalid.
    pub fn get_i32(&self, index: usize) -> Option<i32> {
        self.get_parsed(index)
    }

    /// Parses an argument as `i64`, returning `None` if absent or invalid.
    pub fn get_i64(&self, index: usize) -> Option<i64> {
        self.get_parsed(index)
    }

    /// Parses an argument as `u32`, returning `None` if absent or invalid.
    pub fn get_u32(&self, index: usize) -> Option<u32> {
        self.get_parsed(index)
    }

    /// Parses an argument as `u64`, returning `None` if absent or invalid.
    pub fn get_u64(&self, index: usize) -> Option<u64> {
        self.get_parsed(index)
    }

    /// Parses an argument as `f32`, returning `None` if absent or invalid.
    pub fn get_f32(&self, index: usize) -> Option<f32> {
        self.get_parsed(index)
    }

    /// Parses an argument as `f64`, returning `None` if absent or invalid.
    pub fn get_f64(&self, index: usize) -> Option<f64> {
        self.get_parsed(index)
    }

    /// Accepts true/false, 1/0 or yes/no, case-insensitively; otherwise returns `None`.
    pub fn get_bool(&self, index: usize) -> Option<bool> {
        match self.get(index)?.to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" => Some(false),
            _ => None,
        }
    }
}

/// # Safety
/// `raw` and its strings must remain valid throughout `call`.
pub unsafe fn with_arguments<T>(raw: *const S2RCommandArgs, call: impl FnOnce(CommandArgs<'_>) -> T) -> T {
    let raw = unsafe { &*raw };
    let values = if raw.count == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(raw.values, raw.count as usize) }
    };
    call(CommandArgs {
        values: values.iter().map(|value| unsafe { string_from_c_ptr(*value) }).collect(),
        full: unsafe { string_from_c_ptr(raw.command_line) },
        args: unsafe { string_from_c_ptr(raw.args_string) },
    })
}

/// Low-level ABI callback token; normally constructed by `on_command!`.
#[derive(Clone, Copy)]
pub struct CommandCallback(S2RCommandCallback);

impl CommandCallback {
    /// # Safety
    /// The callback must follow the command ABI and remain valid until plugin unload.
    pub const unsafe fn new(callback: unsafe extern "C" fn(i32, i32, *const S2RCommandArgs)) -> Self {
        Self(Some(callback))
    }
}

/// Low-level listener callback token; normally constructed by `on_command_listener!`.
#[derive(Clone, Copy)]
pub struct CommandListenerCallback(S2RCommandListenerCallback);

impl CommandListenerCallback {
    /// # Safety
    /// The callback must follow the command ABI and remain valid until unregistered or plugin unload.
    pub const unsafe fn new(callback: unsafe extern "C" fn(i32, i32, *const S2RCommandArgs) -> i32) -> Self {
        Self(Some(callback))
    }
}

fn success(result: bool) -> Result<(), ApiError> {
    if result { Ok(()) } else { Err(ApiError::CommandOperationFailed) }
}

pub fn register_command(name: &str, description: &str, callback: CommandCallback) -> Result<(), ApiError> {
    register_admin_command(name, description, callback, 0, "")
}

pub fn register_admin_command(name: &str, description: &str, callback: CommandCallback, flags: u32, group: &str) -> Result<(), ApiError> {
    let function = command_api()?.register_command.ok_or(ApiError::FunctionNotAvailable)?;
    with_c_str(name, |name| {
        with_c_str(description, |description| {
            with_c_str(group, |group| {
                success(unsafe { function(name.as_ptr(), description.as_ptr(), callback.0, flags, group.as_ptr()) })
            })
        })
    })
}

pub fn remove_command(name: &str) -> Result<bool, ApiError> {
    let function = command_api()?.remove_command.ok_or(ApiError::FunctionNotAvailable)?;
    with_c_str(name, |name| Ok(unsafe { function(name.as_ptr()) }))
}

/// Explicit removal handle for a command listener. Dropping it does not unregister.
pub struct CommandHook {
    name: String,
    mode: i32,
    callback: CommandListenerCallback,
    _local: PhantomData<Rc<()>>,
}

impl CommandHook {
    /// Removes this listener now; plugin unload also removes its listeners.
    #[track_caller]
    pub fn unregister(self) {
        crate::expect_api(remove_listener(&self.name, self.mode, self.callback), "command_listener.unregister")
    }
}

pub fn add_listener(name: &str, mode: i32, callback: CommandListenerCallback) -> Result<CommandHook, ApiError> {
    let function = command_api()?.add_command_listener.ok_or(ApiError::FunctionNotAvailable)?;
    with_c_str(name, |name| success(unsafe { function(name.as_ptr(), mode, callback.0) }))?;
    Ok(CommandHook {
        name: name.to_owned(),
        mode,
        callback,
        _local: PhantomData,
    })
}

pub fn remove_listener(name: &str, mode: i32, callback: CommandListenerCallback) -> Result<(), ApiError> {
    let function = command_api()?.remove_command_listener.ok_or(ApiError::FunctionNotAvailable)?;
    with_c_str(name, |name| success(unsafe { function(name.as_ptr(), mode, callback.0) }))
}

fn send(slot: i32, text: &str, function: Option<unsafe extern "C" fn(i32, *const c_char)>) -> Result<(), ApiError> {
    let function = function.ok_or(ApiError::FunctionNotAvailable)?;
    with_c_str(text, |text| {
        unsafe { function(slot, text.as_ptr()) };
        Ok(())
    })
}

pub fn client_command(slot: i32, command: &str) -> Result<(), ApiError> {
    send(slot, command, command_api()?.client_command)
}

pub fn fake_client_command(slot: i32, command: &str) -> Result<(), ApiError> {
    send(slot, command, command_api()?.fake_client_command)
}

/// # Safety
/// The plugin must have stopped using its command callbacks.
pub unsafe fn clear_plugin(plugin_id: usize) {
    if let Ok(api) = command_api()
        && let Some(clear) = api.clear_plugin_commands
    {
        unsafe { clear(plugin_id) };
    }
}

pub struct CommandRegistration {
    pub register: fn() -> Result<(), ApiError>,
}

inventory::collect!(CommandRegistration);

pub fn register_all() -> Result<(), ApiError> {
    for registration in inventory::iter::<CommandRegistration> {
        (registration.register)()?;
    }
    Ok(())
}
