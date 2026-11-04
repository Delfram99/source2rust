use std::borrow::Cow;
use std::cell::Cell;
use std::ffi::{CStr, CString, c_char};
use std::sync::RwLock;

use source2rust_abi::{
    API_VERSION, IFACE_ADMIN, IFACE_COMMAND, IFACE_CONSOLE, IFACE_CONVAR, IFACE_CUSTOM_HUD, IFACE_ENGINE, IFACE_ENTITY, IFACE_EVENT,
    IFACE_GAMEDATA, IFACE_INTERFACE, IFACE_KEYVALUES, IFACE_LISTENER, IFACE_MENU, IFACE_NATIVE_FUNCTION, IFACE_NAV_MESH, IFACE_PLAYER,
    IFACE_SCHEMA, IFACE_TIMER, IFACE_TRACE, IFACE_TRANSLATION, IFACE_TRANSMIT, IFACE_TYPED_HOOK, IFACE_USER_MESSAGE, S2RAdminApi,
    S2RCommandApi, S2RConVarApi, S2RConsoleApi, S2RCustomHudApi, S2REngineApi, S2REntityApi, S2REventApi, S2RGameDataApi, S2RHostApi,
    S2RInterfaceApi, S2RKeyValuesApi, S2RListenerApi, S2RMenuApi, S2RNativeFunctionApi, S2RNavMeshApi, S2RPlayerApi, S2RSchemaApi,
    S2RTimerApi, S2RTraceApi, S2RTranslationApi, S2RTransmitApi, S2RTypedHookApi, S2RUserMessageApi,
};

use crate::ApiError;

#[derive(Clone, Copy)]
struct InterfaceTable {
    host: S2RHostApi,
    player: S2RPlayerApi,
    listener: S2RListenerApi,
    schema: S2RSchemaApi,
    event: S2REventApi,
    command: S2RCommandApi,
    admin: S2RAdminApi,
    console: S2RConsoleApi,
    timer: S2RTimerApi,
    convar: S2RConVarApi,
    entity: S2REntityApi,
    transmit: S2RTransmitApi,
    user_message: S2RUserMessageApi,
    engine: S2REngineApi,
    keyvalues: S2RKeyValuesApi,
    custom_hud: S2RCustomHudApi,
    trace: S2RTraceApi,
    nav_mesh: S2RNavMeshApi,
    translation: S2RTranslationApi,
    menu: S2RMenuApi,
    gamedata: S2RGameDataApi,
    interface: S2RInterfaceApi,
    native_function: S2RNativeFunctionApi,
    typed_hook: S2RTypedHookApi,
}

thread_local! {
    static INTERFACES: Cell<Option<InterfaceTable>> = const { Cell::new(None) };
    static HOST_EPOCH: Cell<u64> = const { Cell::new(0) };
}

// Only immutable schema metadata is shared. Entity access and all other host APIs
// retain their game-thread tables. The read guard covers each native call so
// clear_host cannot invalidate an in-flight background lookup.
static SCHEMA_METADATA: RwLock<Option<S2RSchemaApi>> = RwLock::new(None);

/// # Safety
///
/// `host` must provide valid ABI tables and callbacks until `clear_host`.
/// Initialize and clear on the game thread. A custom plugin entry point must call
/// `clear_host` during finalization, before native providers unload. The five
/// schema layout callbacks must support concurrent calls from background threads.
pub unsafe fn init_host(host: &S2RHostApi) -> bool {
    if host.version != API_VERSION as i32 || is_initialized() || host_epoch() == u64::MAX {
        return false;
    }

    let pointer = unsafe { (host.get_interface)(IFACE_PLAYER.as_ptr().cast(), API_VERSION as i32) };
    let Some(player) = (unsafe { pointer.cast::<S2RPlayerApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_LISTENER.as_ptr().cast(), API_VERSION as i32) };
    let Some(listener) = (unsafe { pointer.cast::<S2RListenerApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_SCHEMA.as_ptr().cast(), API_VERSION as i32) };
    let Some(schema) = (unsafe { pointer.cast::<S2RSchemaApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_EVENT.as_ptr().cast(), API_VERSION as i32) };
    let Some(event) = (unsafe { pointer.cast::<S2REventApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_COMMAND.as_ptr().cast(), API_VERSION as i32) };
    let Some(command) = (unsafe { pointer.cast::<S2RCommandApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_CONSOLE.as_ptr().cast(), API_VERSION as i32) };
    let Some(console) = (unsafe { pointer.cast::<S2RConsoleApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_TIMER.as_ptr().cast(), API_VERSION as i32) };
    let Some(timer) = (unsafe { pointer.cast::<S2RTimerApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_CONVAR.as_ptr().cast(), API_VERSION as i32) };
    let Some(convar) = (unsafe { pointer.cast::<S2RConVarApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_ENTITY.as_ptr().cast(), API_VERSION as i32) };
    let Some(entity) = (unsafe { pointer.cast::<S2REntityApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_TRANSMIT.as_ptr().cast(), API_VERSION as i32) };
    let Some(transmit) = (unsafe { pointer.cast::<S2RTransmitApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_USER_MESSAGE.as_ptr().cast(), API_VERSION as i32) };
    let Some(user_message) = (unsafe { pointer.cast::<S2RUserMessageApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_ENGINE.as_ptr().cast(), API_VERSION as i32) };
    let Some(engine) = (unsafe { pointer.cast::<S2REngineApi>().as_ref() }).copied() else {
        return false;
    };

    let pointer = unsafe { (host.get_interface)(IFACE_KEYVALUES.as_ptr().cast(), API_VERSION as i32) };
    let Some(keyvalues) = (unsafe { pointer.cast::<S2RKeyValuesApi>().as_ref() }).copied() else {
        return false;
    };

    // Game-specific extensions are optional. Missing functions report FunctionNotAvailable on use.
    let pointer = unsafe { (host.get_interface)(IFACE_CUSTOM_HUD.as_ptr().cast(), API_VERSION as i32) };
    let custom_hud = unsafe { pointer.cast::<S2RCustomHudApi>().as_ref() }.copied().unwrap_or_default();

    let pointer = unsafe { (host.get_interface)(IFACE_TRACE.as_ptr().cast(), API_VERSION as i32) };
    let trace = unsafe { pointer.cast::<S2RTraceApi>().as_ref() }.copied().unwrap_or_default();

    let pointer = unsafe { (host.get_interface)(IFACE_NAV_MESH.as_ptr().cast(), API_VERSION as i32) };
    let nav_mesh = unsafe { pointer.cast::<S2RNavMeshApi>().as_ref() }.copied().unwrap_or_default();
    let pointer = unsafe { (host.get_interface)(IFACE_TRANSLATION.as_ptr().cast(), API_VERSION as i32) };
    let Some(translation) = (unsafe { pointer.cast::<S2RTranslationApi>().as_ref() }).copied() else {
        return false;
    };
    INTERFACES.with(|interfaces| {
        let pointer = unsafe { (host.get_interface)(IFACE_MENU.as_ptr().cast(), API_VERSION as i32) };
        let menu = unsafe { pointer.cast::<S2RMenuApi>().as_ref() }.copied().unwrap_or_default();
        let pointer = unsafe { (host.get_interface)(IFACE_GAMEDATA.as_ptr().cast(), API_VERSION as i32) };
        let gamedata = unsafe { pointer.cast::<S2RGameDataApi>().as_ref() }.copied().unwrap_or_default();
        let pointer = unsafe { (host.get_interface)(IFACE_INTERFACE.as_ptr().cast(), API_VERSION as i32) };
        let interface = unsafe { pointer.cast::<S2RInterfaceApi>().as_ref() }.copied().unwrap_or_default();
        let pointer = unsafe { (host.get_interface)(IFACE_ADMIN.as_ptr().cast(), API_VERSION as i32) };
        let admin = unsafe { pointer.cast::<S2RAdminApi>().as_ref() }.copied().unwrap_or_default();
        let pointer = unsafe { (host.get_interface)(IFACE_NATIVE_FUNCTION.as_ptr().cast(), API_VERSION as i32) };
        let native_function = unsafe { pointer.cast::<S2RNativeFunctionApi>().as_ref() }
            .copied()
            .unwrap_or_default();
        let pointer = unsafe { (host.get_interface)(IFACE_TYPED_HOOK.as_ptr().cast(), API_VERSION as i32) };
        let typed_hook = unsafe { pointer.cast::<S2RTypedHookApi>().as_ref() }.copied().unwrap_or_default();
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

pub(crate) fn player_api() -> Result<S2RPlayerApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.player).ok_or(ApiError::NotInitialized))
}

pub(crate) fn listener_api() -> Result<S2RListenerApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.listener).ok_or(ApiError::NotInitialized))
}

pub(crate) fn schema_api() -> Result<S2RSchemaApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.schema).ok_or(ApiError::NotInitialized))
}

pub(crate) fn with_schema_metadata<T>(call: impl FnOnce(&S2RSchemaApi) -> Result<T, ApiError>) -> Result<T, ApiError> {
    if let Ok(api) = schema_api() {
        return call(&api);
    }
    let metadata = SCHEMA_METADATA.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    call(metadata.as_ref().ok_or(ApiError::NotInitialized)?)
}

pub(crate) fn event_api() -> Result<S2REventApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.event).ok_or(ApiError::NotInitialized))
}

pub(crate) fn command_api() -> Result<S2RCommandApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.command).ok_or(ApiError::NotInitialized))
}

pub(crate) fn admin_api() -> Result<S2RAdminApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.admin).ok_or(ApiError::NotInitialized))
}

pub(crate) fn console_api() -> Result<S2RConsoleApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.console).ok_or(ApiError::NotInitialized))
}

pub(crate) fn timer_api() -> Result<S2RTimerApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.timer).ok_or(ApiError::NotInitialized))
}

pub(crate) fn convar_api() -> Result<S2RConVarApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.convar).ok_or(ApiError::NotInitialized))
}

pub(crate) fn entity_api() -> Result<S2REntityApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.entity).ok_or(ApiError::NotInitialized))
}

pub(crate) fn transmit_api() -> Result<S2RTransmitApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.transmit).ok_or(ApiError::NotInitialized))
}

pub(crate) fn user_message_api() -> Result<S2RUserMessageApi, ApiError> {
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

pub(crate) fn engine_api() -> Result<S2REngineApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.engine).ok_or(ApiError::NotInitialized))
}

pub(crate) fn keyvalues_api() -> Result<S2RKeyValuesApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.keyvalues).ok_or(ApiError::NotInitialized))
}

pub(crate) fn custom_hud_api() -> Result<S2RCustomHudApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.custom_hud).ok_or(ApiError::NotInitialized))
}

pub(crate) fn trace_api() -> Result<S2RTraceApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.trace).ok_or(ApiError::NotInitialized))
}

pub(crate) fn nav_mesh_api() -> Result<S2RNavMeshApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.nav_mesh).ok_or(ApiError::NotInitialized))
}

pub(crate) fn translation_api() -> Result<S2RTranslationApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.translation).ok_or(ApiError::NotInitialized))
}

pub(crate) fn menu_api() -> Result<S2RMenuApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.menu).ok_or(ApiError::NotInitialized))
}

pub(crate) fn gamedata_api() -> Result<S2RGameDataApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.gamedata).ok_or(ApiError::NotInitialized))
}

pub(crate) fn interface_api() -> Result<S2RInterfaceApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.interface).ok_or(ApiError::NotInitialized))
}

pub(crate) fn native_function_api() -> Result<S2RNativeFunctionApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.native_function).ok_or(ApiError::NotInitialized))
}

pub(crate) fn typed_hook_api() -> Result<S2RTypedHookApi, ApiError> {
    INTERFACES.with(|interfaces| interfaces.get().map(|table| table.typed_hook).ok_or(ApiError::NotInitialized))
}
