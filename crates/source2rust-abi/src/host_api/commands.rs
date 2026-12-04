use core::ffi::c_char;

pub const IFACE_COMMAND: &[u8] = b"RSCommandApi\0";
pub const IFACE_CONSOLE: &[u8] = b"RSConsoleApi\0";
pub const IFACE_LOG: &[u8] = b"RSLogApi\0";

/// Strings and argument pointers are borrowed for the duration of the callback.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RSCommandArgs {
    pub count: i32,
    pub values: *const *const c_char,
    pub command_line: *const c_char,
    pub args_string: *const c_char,
}

pub type RSCommandCallback = Option<unsafe extern "C" fn(slot: i32, context: i32, args: *const RSCommandArgs)>;

pub type RSCommandListenerCallback = Option<unsafe extern "C" fn(slot: i32, context: i32, args: *const RSCommandArgs) -> i32>;

/// Console and chat command registration, dispatch and listeners.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSCommandApi {
    pub register_command: Option<
        unsafe extern "C" fn(
            name: *const c_char,
            description: *const c_char,
            callback: RSCommandCallback,
            flags: u32,
            group: *const c_char,
        ) -> bool,
    >,
    pub add_command_listener:
        Option<unsafe extern "C" fn(name: *const c_char, hook_mode: i32, callback: RSCommandListenerCallback) -> bool>,
    pub remove_command_listener:
        Option<unsafe extern "C" fn(name: *const c_char, hook_mode: i32, callback: RSCommandListenerCallback) -> bool>,
    pub client_command: Option<unsafe extern "C" fn(slot: i32, command: *const c_char)>,
    pub fake_client_command: Option<unsafe extern "C" fn(slot: i32, command: *const c_char)>,
    pub clear_plugin_commands: Option<unsafe extern "C" fn(plugin_id: usize)>,
    /// Removes only a command owned by the active plugin. False means absent or not owned.
    pub remove_command: Option<unsafe extern "C" fn(name: *const c_char) -> bool>,
}

/// Server console output and messages displayed to clients.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSConsoleApi {
    pub print_to_server: Option<unsafe extern "C" fn(message: *const c_char)>,
    pub print_to_client: Option<unsafe extern "C" fn(slot: i32, destination: i32, message: *const c_char)>,
    pub print_to_all_clients: Option<unsafe extern "C" fn(destination: i32, message: *const c_char)>,
    pub print_center_html: Option<unsafe extern "C" fn(slot: i32, message: *const c_char, duration: i32)>,
    pub print_center_html_all: Option<unsafe extern "C" fn(message: *const c_char, duration: i32)>,
    /// Retired slot. Keep zero to preserve the console interface layout.
    pub reserved: usize,
}

/// File logging for plugins. Paths are relative to the active plugin's log directory.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RSLogApi {
    /// Appends a timestamped UTF-8 message on the game thread. Both strings are borrowed for this call.
    pub write_file: Option<unsafe extern "C" fn(path: *const c_char, message: *const c_char, tagged: bool) -> bool>,
    /// Dispatches an action on the game thread. The message is borrowed for this call.
    pub log_action: Option<unsafe extern "C" fn(client: i32, target: i32, message: *const c_char)>,
}
