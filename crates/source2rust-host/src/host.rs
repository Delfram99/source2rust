use std::borrow::Cow;
use std::cell::Cell;
use std::ffi::{CStr, CString, c_char};
use std::sync::RwLock;

use source2rust_abi::{
    API_VERSION, IFACE_ADMIN, IFACE_COMMAND, IFACE_CONSOLE, IFACE_CONVAR, IFACE_CUSTOM_HUD, IFACE_ENGINE, IFACE_ENTITY, IFACE_EVENT,
    IFACE_GAMEDATA, IFACE_INTERFACE, IFACE_KEYVALUES, IFACE_LISTENER, IFACE_LOG, IFACE_MENU, IFACE_NATIVE_FUNCTION, IFACE_NAV_MESH,
    IFACE_PLAYER, IFACE_SCHEMA, IFACE_TIMER, IFACE_TRACE, IFACE_TRANSLATION, IFACE_TRANSMIT, IFACE_TYPED_HOOK, IFACE_USER_MESSAGE,
    RSAdminApi, RSCommandApi, RSConVarApi, RSConsoleApi, RSCustomHudApi, RSEngineApi, RSEntityApi, RSEventApi, RSGameDataApi, RSHostApi,
    RSInterfaceApi, RSKeyValuesApi, RSListenerApi, RSLogApi, RSMenuApi, RSNativeFunctionApi, RSNavMeshApi, RSPlayerApi, RSSchemaApi,
    RSTimerApi, RSTraceApi, RSTranslationApi, RSTransmitApi, RSTypedHookApi, RSUserMessageApi,
};

use crate::ApiError;

#[derive(Clone, Copy)]
struct InterfaceTable {
    host: RSHostApi,
    player: RSPlayerApi,
    listener: RSListenerApi,
    schema: RSSchemaApi,
    event: RSEventApi,
    command: RSCommandApi,
    admin: RSAdminApi,
    console: RSConsoleApi,
    log: RSLogApi,
    timer: RSTimerApi,
    convar: RSConVarApi,
    entity: RSEntityApi,
    transmit: RSTransmitApi,
    user_message: RSUserMessageApi,
    engine: RSEngineApi,
    keyvalues: RSKeyValuesApi,
    custom_hud: RSCustomHudApi,
    trace: RSTraceApi,
    nav_mesh: RSNavMeshApi,
    translation: RSTranslationApi,
    menu: RSMenuApi,
    gamedata: RSGameDataApi,
    interface: RSInterfaceApi,
    native_function: RSNativeFunctionApi,
    typed_hook: RSTypedHookApi,
}

impl InterfaceTable {
    unsafe fn load(host: &RSHostApi) -> Option<Self> {
        // SAFETY: Each ABI name below is paired with its corresponding table type.
        // init_host requires the provider to keep those tables and callbacks valid.
        unsafe {
            Some(Self {
                host: *host,
                player: read_interface(host, IFACE_PLAYER)?,
                listener: read_interface(host, IFACE_LISTENER)?,
                schema: read_interface(host, IFACE_SCHEMA)?,
                event: read_interface(host, IFACE_EVENT)?,
                command: read_interface(host, IFACE_COMMAND)?,
                console: read_interface(host, IFACE_CONSOLE)?,
                log: read_interface(host, IFACE_LOG).unwrap_or_default(),
                timer: read_interface(host, IFACE_TIMER)?,
                convar: read_interface(host, IFACE_CONVAR)?,
                entity: read_interface(host, IFACE_ENTITY)?,
                transmit: read_interface(host, IFACE_TRANSMIT)?,
                user_message: read_interface(host, IFACE_USER_MESSAGE)?,
                engine: read_interface(host, IFACE_ENGINE)?,
                keyvalues: read_interface(host, IFACE_KEYVALUES)?,

                custom_hud: read_interface(host, IFACE_CUSTOM_HUD).unwrap_or_default(),
                trace: read_interface(host, IFACE_TRACE).unwrap_or_default(),
                nav_mesh: read_interface(host, IFACE_NAV_MESH).unwrap_or_default(),

                translation: read_interface(host, IFACE_TRANSLATION)?,
                menu: read_interface(host, IFACE_MENU).unwrap_or_default(),
                gamedata: read_interface(host, IFACE_GAMEDATA).unwrap_or_default(),
                interface: read_interface(host, IFACE_INTERFACE).unwrap_or_default(),
                admin: read_interface(host, IFACE_ADMIN).unwrap_or_default(),
                native_function: read_interface(host, IFACE_NATIVE_FUNCTION).unwrap_or_default(),
                typed_hook: read_interface(host, IFACE_TYPED_HOOK).unwrap_or_default(),
            })
        }
    }
}

/// # Safety
/// `name` must be NUL-terminated and identify a table of type `T` for this ABI version.
/// The host must return a valid, aligned table or a null pointer.
unsafe fn read_interface<T: Copy>(host: &RSHostApi, name: &'static [u8]) -> Option<T> {
    let pointer = unsafe { (host.get_interface)(name.as_ptr().cast(), API_VERSION as i32) };

    // SAFETY: The provider and the name/type pair satisfy the contract above.
    unsafe { pointer.cast::<T>().as_ref() }.copied()
}

thread_local! {
    static INTERFACES: Cell<Option<InterfaceTable>> = const { Cell::new(None) };
    static HOST_EPOCH: Cell<u64> = const { Cell::new(0) };
}

// Only immutable schema metadata is shared. Entity access and all other host APIs
// retain their game-thread tables. The read guard covers each native call so
// clear_host cannot invalidate an in-flight background lookup.
static SCHEMA_METADATA: RwLock<Option<RSSchemaApi>> = RwLock::new(None);

/// # Safety
///
/// `host` must provide valid ABI tables and callbacks until `clear_host`.
/// Initialize and clear on the game thread. A custom plugin entry point must call
/// `clear_host` during finalization, before native providers unload. The five
/// schema layout callbacks must support concurrent calls from background threads.
pub unsafe fn init_host(host: &RSHostApi) -> bool {
    if host.version != API_VERSION as i32 || is_initialized() || host_epoch() == u64::MAX {
        return false;
    }

    // SAFETY: The caller guarantees the host tables and callbacks remain valid until clear_host.
    let Some(table) = (unsafe { InterfaceTable::load(host) }) else {
        return false;
    };

    INTERFACES.set(Some(table));
    *SCHEMA_METADATA.write().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(table.schema);
    true
}

pub fn clear_host() {
    if INTERFACES.replace(None).is_some() {
        HOST_EPOCH.set(host_epoch() + 1);
        *SCHEMA_METADATA.write().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    }
}

/// Changes when this plugin's host tables are cleared. Compare only on the same thread.
pub fn host_epoch() -> u64 {
    HOST_EPOCH.get()
}

pub fn is_initialized() -> bool {
    INTERFACES.get().is_some()
}

/// Resolves an optional host extension on the game thread.
/// The returned pointer is borrowed and becomes invalid when the host unloads.
pub fn query_host_interface(name: &CStr) -> Result<Option<std::ptr::NonNull<core::ffi::c_void>>, ApiError> {
    let host = interface(|table| table.host)?;

    let pointer = unsafe { (host.get_interface)(name.as_ptr(), API_VERSION as i32) };
    Ok(std::ptr::NonNull::new(pointer.cast_mut()))
}

pub fn log(level: u32, message: &str) -> Result<(), ApiError> {
    let api = interface(|table| table.host)?;

    with_c_str(message, |message| {
        unsafe { (api.log)(level, message.as_ptr()) };
        Ok(())
    })
}

/// Sends an action to the game-thread listeners and the configured journal.
pub fn log_action(client: i32, target: i32, message: &str) -> Result<(), ApiError> {
    let write = interface(|table| table.log.log_action)?.ok_or(ApiError::FunctionNotAvailable)?;
    with_c_str(message, |message| {
        // SAFETY: The host borrows the message only for this call on the game thread.
        unsafe { write(client, target, message.as_ptr()) };
        Ok(())
    })
}

/// Appends a message to a named file in the active plugin's log directory.
pub fn write_log_file(path: &str, message: &str, tagged: bool) -> Result<(), ApiError> {
    let write = interface(|table| table.log.write_file)?.ok_or(ApiError::FunctionNotAvailable)?;

    with_c_str(path, |path| {
        with_c_str(message, |message| {
            // SAFETY: Both strings are live for the call through the current game-thread host.
            if unsafe { write(path.as_ptr(), message.as_ptr(), tagged) } {
                Ok(())
            } else {
                Err(ApiError::LogFileFailed)
            }
        })
    })
}

pub fn with_c_str<T>(text: &str, call: impl FnOnce(&CStr) -> Result<T, ApiError>) -> Result<T, ApiError> {
    let mut buffer = [0; 512];

    if text.len() < buffer.len() {
        buffer[..text.len()].copy_from_slice(text.as_bytes());
        let text = CStr::from_bytes_with_nul(&buffer[..=text.len()]).map_err(|_| ApiError::InvalidString)?;
        call(text)
    } else {
        let text = CString::new(text).map_err(|_| ApiError::InvalidString)?;
        call(&text)
    }
}

/// # Safety
/// A non-null `pointer` must reference a C string valid for `'a`.
pub unsafe fn string_from_c_ptr<'a>(pointer: *const c_char) -> Cow<'a, str> {
    if pointer.is_null() {
        Cow::Borrowed("")
    } else {
        unsafe { CStr::from_ptr(pointer) }.to_string_lossy()
    }
}

fn interface<T>(select: impl FnOnce(InterfaceTable) -> T) -> Result<T, ApiError> {
    INTERFACES.get().map(select).ok_or(ApiError::NotInitialized)
}

pub(crate) fn player_api() -> Result<RSPlayerApi, ApiError> {
    interface(|table| table.player)
}

pub(crate) fn listener_api() -> Result<RSListenerApi, ApiError> {
    interface(|table| table.listener)
}

pub(crate) fn schema_api() -> Result<RSSchemaApi, ApiError> {
    interface(|table| table.schema)
}

pub(crate) fn with_schema_metadata<T>(call: impl FnOnce(&RSSchemaApi) -> Result<T, ApiError>) -> Result<T, ApiError> {
    if let Ok(api) = schema_api() {
        return call(&api);
    }

    let metadata = SCHEMA_METADATA.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    call(metadata.as_ref().ok_or(ApiError::NotInitialized)?)
}

pub(crate) fn event_api() -> Result<RSEventApi, ApiError> {
    interface(|table| table.event)
}

pub(crate) fn command_api() -> Result<RSCommandApi, ApiError> {
    interface(|table| table.command)
}

pub(crate) fn admin_api() -> Result<RSAdminApi, ApiError> {
    interface(|table| table.admin)
}

pub(crate) fn console_api() -> Result<RSConsoleApi, ApiError> {
    interface(|table| table.console)
}

pub(crate) fn timer_api() -> Result<RSTimerApi, ApiError> {
    interface(|table| table.timer)
}

pub(crate) fn convar_api() -> Result<RSConVarApi, ApiError> {
    interface(|table| table.convar)
}

pub(crate) fn entity_api() -> Result<RSEntityApi, ApiError> {
    interface(|table| table.entity)
}

pub(crate) fn transmit_api() -> Result<RSTransmitApi, ApiError> {
    interface(|table| table.transmit)
}

pub(crate) fn user_message_api() -> Result<RSUserMessageApi, ApiError> {
    interface(|table| table.user_message)
}

pub(crate) fn engine_api() -> Result<RSEngineApi, ApiError> {
    interface(|table| table.engine)
}

pub(crate) fn keyvalues_api() -> Result<RSKeyValuesApi, ApiError> {
    interface(|table| table.keyvalues)
}

pub(crate) fn custom_hud_api() -> Result<RSCustomHudApi, ApiError> {
    interface(|table| table.custom_hud)
}

pub(crate) fn trace_api() -> Result<RSTraceApi, ApiError> {
    interface(|table| table.trace)
}

pub(crate) fn nav_mesh_api() -> Result<RSNavMeshApi, ApiError> {
    interface(|table| table.nav_mesh)
}

pub(crate) fn translation_api() -> Result<RSTranslationApi, ApiError> {
    interface(|table| table.translation)
}

pub(crate) fn menu_api() -> Result<RSMenuApi, ApiError> {
    interface(|table| table.menu)
}

pub(crate) fn gamedata_api() -> Result<RSGameDataApi, ApiError> {
    interface(|table| table.gamedata)
}

pub(crate) fn interface_api() -> Result<RSInterfaceApi, ApiError> {
    interface(|table| table.interface)
}

pub(crate) fn native_function_api() -> Result<RSNativeFunctionApi, ApiError> {
    interface(|table| table.native_function)
}

pub(crate) fn typed_hook_api() -> Result<RSTypedHookApi, ApiError> {
    interface(|table| table.typed_hook)
}
