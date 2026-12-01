use std::borrow::Cow;
use std::cell::Cell;
use std::ffi::{CStr, CString, c_char};
use std::sync::RwLock;

use source2rust_abi::{
    API_VERSION, IFACE_ADMIN, IFACE_COMMAND, IFACE_CONSOLE, IFACE_CONVAR, IFACE_CUSTOM_HUD, IFACE_ENGINE, IFACE_ENTITY, IFACE_EVENT,
    IFACE_GAMEDATA, IFACE_INTERFACE, IFACE_KEYVALUES, IFACE_LISTENER, IFACE_MENU, IFACE_NATIVE_FUNCTION, IFACE_NAV_MESH, IFACE_PLAYER,
    IFACE_SCHEMA, IFACE_TIMER, IFACE_TRACE, IFACE_TRANSLATION, IFACE_TRANSMIT, IFACE_TYPED_HOOK, IFACE_USER_MESSAGE, RSAdminApi,
    RSCommandApi, RSConVarApi, RSConsoleApi, RSCustomHudApi, RSEngineApi, RSEntityApi, RSEventApi, RSGameDataApi, RSHostApi,
    RSInterfaceApi, RSKeyValuesApi, RSListenerApi, RSMenuApi, RSNativeFunctionApi, RSNavMeshApi, RSPlayerApi, RSSchemaApi,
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

    let pointer = unsafe { (host.get_interface)(IFACE_PLAYER.as_ptr().cast(), API_VERSION as i32) };
    let Some(player) = (unsafe { pointer.cast::<RSPlayerApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_LISTENER.as_ptr().cast(), API_VERSION as i32) };
    let Some(listener) = (unsafe { pointer.cast::<RSListenerApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_SCHEMA.as_ptr().cast(), API_VERSION as i32) };
    let Some(schema) = (unsafe { pointer.cast::<RSSchemaApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_EVENT.as_ptr().cast(), API_VERSION as i32) };
    let Some(event) = (unsafe { pointer.cast::<RSEventApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_COMMAND.as_ptr().cast(), API_VERSION as i32) };
    let Some(command) = (unsafe { pointer.cast::<RSCommandApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_CONSOLE.as_ptr().cast(), API_VERSION as i32) };
    let Some(console) = (unsafe { pointer.cast::<RSConsoleApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_TIMER.as_ptr().cast(), API_VERSION as i32) };
    let Some(timer) = (unsafe { pointer.cast::<RSTimerApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_CONVAR.as_ptr().cast(), API_VERSION as i32) };
    let Some(convar) = (unsafe { pointer.cast::<RSConVarApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_ENTITY.as_ptr().cast(), API_VERSION as i32) };
    let Some(entity) = (unsafe { pointer.cast::<RSEntityApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_TRANSMIT.as_ptr().cast(), API_VERSION as i32) };
    let Some(transmit) = (unsafe { pointer.cast::<RSTransmitApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_USER_MESSAGE.as_ptr().cast(), API_VERSION as i32) };
    let Some(user_message) = (unsafe { pointer.cast::<RSUserMessageApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_ENGINE.as_ptr().cast(), API_VERSION as i32) };
    let Some(engine) = (unsafe { pointer.cast::<RSEngineApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_KEYVALUES.as_ptr().cast(), API_VERSION as i32) };
    let Some(keyvalues) = (unsafe { pointer.cast::<RSKeyValuesApi>().as_ref() }).copied() else {
        return false;
    };

    // Game-specific extensions are optional. Missing functions report FunctionNotAvailable on use.
    let pointer = unsafe { (host.get_interface)(IFACE_CUSTOM_HUD.as_ptr().cast(), API_VERSION as i32) };
    let custom_hud = unsafe { pointer.cast::<RSCustomHudApi>().as_ref() }.copied().unwrap_or_default();

    let pointer = unsafe { (host.get_interface)(IFACE_TRACE.as_ptr().cast(), API_VERSION as i32) };
    let trace = unsafe { pointer.cast::<RSTraceApi>().as_ref() }.copied().unwrap_or_default();

    let pointer = unsafe { (host.get_interface)(IFACE_NAV_MESH.as_ptr().cast(), API_VERSION as i32) };
    let nav_mesh = unsafe { pointer.cast::<RSNavMeshApi>().as_ref() }.copied().unwrap_or_default();
    let pointer = unsafe { (host.get_interface)(IFACE_TRANSLATION.as_ptr().cast(), API_VERSION as i32) };
    let Some(translation) = (unsafe { pointer.cast::<RSTranslationApi>().as_ref() }).copied() else {
        return false;
    };
    INTERFACES.with(|interfaces| {
        let pointer = unsafe { (host.get_interface)(IFACE_MENU.as_ptr().cast(), API_VERSION as i32) };
        let menu = unsafe { pointer.cast::<RSMenuApi>().as_ref() }.copied().unwrap_or_default();
        let pointer = unsafe { (host.get_interface)(IFACE_GAMEDATA.as_ptr().cast(), API_VERSION as i32) };
        let gamedata = unsafe { pointer.cast::<RSGameDataApi>().as_ref() }.copied().unwrap_or_default();
        let pointer = unsafe { (host.get_interface)(IFACE_INTERFACE.as_ptr().cast(), API_VERSION as i32) };
        let interface = unsafe { pointer.cast::<RSInterfaceApi>().as_ref() }.copied().unwrap_or_default();
        let pointer = unsafe { (host.get_interface)(IFACE_ADMIN.as_ptr().cast(), API_VERSION as i32) };
        let admin = unsafe { pointer.cast::<RSAdminApi>().as_ref() }.copied().unwrap_or_default();
        let pointer = unsafe { (host.get_interface)(IFACE_NATIVE_FUNCTION.as_ptr().cast(), API_VERSION as i32) };
        let native_function = unsafe { pointer.cast::<RSNativeFunctionApi>().as_ref() }
            .copied()
            .unwrap_or_default();
        let pointer = unsafe { (host.get_interface)(IFACE_TYPED_HOOK.as_ptr().cast(), API_VERSION as i32) };
        let typed_hook = unsafe { pointer.cast::<RSTypedHookApi>().as_ref() }.copied().unwrap_or_default();
        interfaces.set(Some(InterfaceTable {
            host: *host,
            player,
            listener,
            schema,
            event,
            command,
            admin,
            console,
            timer,
            convar,
            entity,
            transmit,
            user_message,
            engine,
            keyvalues,
            custom_hud,
            trace,
            nav_mesh,
            translation,
            menu,
            gamedata,
            interface,
            native_function,
            typed_hook,
        }))
    });
    *SCHEMA_METADATA.write().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(schema);
    true
}

pub fn clear_host() {
    if INTERFACES.with(|interfaces| interfaces.replace(None).is_some()) {
        HOST_EPOCH.set(host_epoch() + 1);
        *SCHEMA_METADATA.write().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    }
}

/// Changes when this plugin's host tables are cleared. Compare only on the same thread.
pub fn host_epoch() -> u64 {
    HOST_EPOCH.get()
}

pub fn is_initialized() -> bool {
    INTERFACES.with(|interfaces| interfaces.get().is_some())
}

/// Resolves an optional host extension on the game thread.
/// The returned pointer is borrowed and becomes invalid when the host unloads.
pub fn query_host_interface(name: &CStr) -> Result<Option<std::ptr::NonNull<core::ffi::c_void>>, ApiError> {
    let host = INTERFACES.with(|interfaces| interfaces.get().map(|table| table.host).ok_or(ApiError::NotInitialized))?;
    let pointer = unsafe { (host.get_interface)(name.as_ptr(), API_VERSION as i32) };
    Ok(std::ptr::NonNull::new(pointer.cast_mut()))
}

pub(crate) fn player_api() -> Result<RSPlayerApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.player).ok_or(ApiError::NotInitialized))
}

pub(crate) fn listener_api() -> Result<RSListenerApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.listener).ok_or(ApiError::NotInitialized))
}

pub(crate) fn schema_api() -> Result<RSSchemaApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.schema).ok_or(ApiError::NotInitialized))
}

pub(crate) fn with_schema_metadata<T>(call: impl FnOnce(&RSSchemaApi) -> Result<T, ApiError>) -> Result<T, ApiError> {
    if let Ok(api) = schema_api() {
        return call(&api);
    }
    let metadata = SCHEMA_METADATA.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    call(metadata.as_ref().ok_or(ApiError::NotInitialized)?)
}

pub(crate) fn event_api() -> Result<RSEventApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.event).ok_or(ApiError::NotInitialized))
}

pub(crate) fn command_api() -> Result<RSCommandApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.command).ok_or(ApiError::NotInitialized))
}

pub(crate) fn admin_api() -> Result<RSAdminApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.admin).ok_or(ApiError::NotInitialized))
}

pub(crate) fn console_api() -> Result<RSConsoleApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.console).ok_or(ApiError::NotInitialized))
}

pub(crate) fn timer_api() -> Result<RSTimerApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.timer).ok_or(ApiError::NotInitialized))
}

pub(crate) fn convar_api() -> Result<RSConVarApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.convar).ok_or(ApiError::NotInitialized))
}

pub(crate) fn entity_api() -> Result<RSEntityApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.entity).ok_or(ApiError::NotInitialized))
}

pub(crate) fn transmit_api() -> Result<RSTransmitApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.transmit).ok_or(ApiError::NotInitialized))
}

pub(crate) fn user_message_api() -> Result<RSUserMessageApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.user_message).ok_or(ApiError::NotInitialized))
}

pub fn log(level: u32, message: &str) -> Result<(), ApiError> {
    let api = INTERFACES.with(|interfaces| interfaces.get().map(|table| table.host).ok_or(ApiError::NotInitialized))?;
    with_c_str(message, |message| {
        unsafe { (api.log)(level, message.as_ptr()) };
        Ok(())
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

pub(crate) fn engine_api() -> Result<RSEngineApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.engine).ok_or(ApiError::NotInitialized))
}

pub(crate) fn keyvalues_api() -> Result<RSKeyValuesApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.keyvalues).ok_or(ApiError::NotInitialized))
}

pub(crate) fn custom_hud_api() -> Result<RSCustomHudApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.custom_hud).ok_or(ApiError::NotInitialized))
}

pub(crate) fn trace_api() -> Result<RSTraceApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.trace).ok_or(ApiError::NotInitialized))
}

pub(crate) fn nav_mesh_api() -> Result<RSNavMeshApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.nav_mesh).ok_or(ApiError::NotInitialized))
}

pub(crate) fn translation_api() -> Result<RSTranslationApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.translation).ok_or(ApiError::NotInitialized))
}

pub(crate) fn menu_api() -> Result<RSMenuApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.menu).ok_or(ApiError::NotInitialized))
}

pub(crate) fn gamedata_api() -> Result<RSGameDataApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.gamedata).ok_or(ApiError::NotInitialized))
}

pub(crate) fn interface_api() -> Result<RSInterfaceApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.interface).ok_or(ApiError::NotInitialized))
}

pub(crate) fn native_function_api() -> Result<RSNativeFunctionApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.native_function).ok_or(ApiError::NotInitialized))
}

pub(crate) fn typed_hook_api() -> Result<RSTypedHookApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.typed_hook).ok_or(ApiError::NotInitialized))
}
