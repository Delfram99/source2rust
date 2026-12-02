use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CString, c_char};
use std::sync::{Condvar, Mutex, OnceLock};

use log::{Level, LevelFilter, Log, Metadata, Record};
use source2rust_abi::{LOG_ERROR, LOG_INFO, LOG_WARN, RSHostApi};

static LOGGER: CoreLogger = CoreLogger;
static LOGGER_READY: OnceLock<bool> = OnceLock::new();
static HOST: Mutex<HostState> = Mutex::new(HostState {
    api: None,
    active_calls: 0,
});
static HOST_IDLE: Condvar = Condvar::new();

// Load and unload callbacks can log while the plugin manager is mutably borrowed.
thread_local! {
    static PLUGIN_TAGS: RefCell<HashMap<usize, CString>> = RefCell::default();
}

pub(crate) fn register_plugin(id: usize, label: String) {
    #[cfg(windows)]
    let label = label.replace('\\', "/");

    let tag = CString::new(label).expect("sanitized plugin paths contain no NUL bytes");
    PLUGIN_TAGS.with_borrow_mut(|tags| tags.insert(id, tag));
}

pub(crate) fn remove_plugin(id: usize) {
    PLUGIN_TAGS.with_borrow_mut(|tags| tags.remove(&id));
}

pub(crate) fn active_tag() -> *const c_char {
    let id = crate::plugins::active_plugin();
    if id == 0 {
        return std::ptr::null();
    }

    PLUGIN_TAGS.with_borrow(|tags| tags.get(&id).map_or(std::ptr::null(), |tag| tag.as_ptr()))
}

struct HostState {
    api: Option<RSHostApi>,
    active_calls: usize,
}

struct HostCall {
    api: RSHostApi,
}

impl HostCall {
    fn begin() -> Option<Self> {
        let mut state = HOST.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let api = state.api?;

        state.active_calls += 1;
        Some(Self { api })
    }
}

impl Drop for HostCall {
    fn drop(&mut self) {
        let mut state = HOST.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        state.active_calls -= 1;

        if state.active_calls == 0 {
            HOST_IDLE.notify_all();
        }
    }
}

struct CoreLogger;

impl Log for CoreLogger {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() <= Level::Info
    }

    fn log(&self, record: &Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }

        let Some(host) = HostCall::begin() else {
            return;
        };

        let level = match record.level() {
            Level::Error => LOG_ERROR,
            Level::Warn => LOG_WARN,
            _ => LOG_INFO,
        };

        let message = match record.args().as_str() {
            Some(message) => Cow::Borrowed(message),
            None => Cow::Owned(record.args().to_string()),
        };
        let _ = source2rust_host::with_c_str(&message, |message| {
            // SAFETY: HostCall keeps the callback available and the message is borrowed for this call.
            unsafe { (host.api.log)(level, message.as_ptr()) };
            Ok(())
        });
    }

    fn flush(&self) {}
}

pub(crate) fn initialize(host: RSHostApi) -> bool {
    if !*LOGGER_READY.get_or_init(|| log::set_logger(&LOGGER).is_ok()) {
        return false;
    }

    let mut state = HOST.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if state.api.is_some() || state.active_calls != 0 {
        return false;
    }

    state.api = Some(host);
    drop(state);

    log::set_max_level(LevelFilter::Info);

    true
}

pub(crate) fn shutdown() {
    let mut state = HOST.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    state.api = None;

    while state.active_calls != 0 {
        state = HOST_IDLE.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner());
    }
}
