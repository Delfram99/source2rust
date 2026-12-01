use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, RwLock};

use source2rust_abi::LISTENER_COUNT;

static LISTENER_COUNTS: [AtomicUsize; LISTENER_COUNT] = [const { AtomicUsize::new(0) }; LISTENER_COUNT];

struct ListenerEntry {
    callback: usize,
    priority: i32,
    plugin_id: usize,
}

pub(crate) struct ListenerDispatcher {
    listeners: [Vec<ListenerEntry>; LISTENER_COUNT],
}

fn listener_index(listener_id: i32) -> Option<usize> {
    usize::try_from(listener_id).ok().filter(|&index| index < LISTENER_COUNT)
}

impl ListenerDispatcher {
    fn new() -> Self {
        Self {
            listeners: std::array::from_fn(|_| Vec::new()),
        }
    }

    pub(crate) fn register(&mut self, listener_id: i32, callback: usize, priority: i32, plugin_id: usize) -> bool {
        let Some(index) = listener_index(listener_id) else {
            return false;
        };

        let listeners = &mut self.listeners[index];
        if !crate::plugins::can_register(plugin_id)
            || callback == 0
            || listeners
                .iter()
                .any(|entry| entry.callback == callback && entry.plugin_id == plugin_id)
        {
            return false;
        }

        let position = listeners.partition_point(|entry| entry.priority >= priority);
        listeners.insert(
            position,
            ListenerEntry {
                callback,
                priority,
                plugin_id,
            },
        );
        LISTENER_COUNTS[index].store(listeners.len(), Ordering::Relaxed);
        true
    }

    pub(crate) fn unregister(&mut self, listener_id: i32, callback: usize, plugin_id: usize) -> bool {
        let Some(index) = listener_index(listener_id) else {
            return false;
        };

        let listeners = &mut self.listeners[index];
        let Some(position) = listeners
            .iter()
            .position(|entry| entry.callback == callback && entry.plugin_id == plugin_id)
        else {
            return false;
        };

        listeners.remove(position);
        LISTENER_COUNTS[index].store(listeners.len(), Ordering::Relaxed);
        true
    }

    pub(crate) fn collect_into(
        &self,
        listener_id: i32,
        callbacks: &mut [MaybeUninit<*const c_void>],
        owners: &mut [MaybeUninit<usize>],
    ) -> usize {
        let Some(index) = listener_index(listener_id) else {
            return 0;
        };

        let listeners = &self.listeners[index];
        for ((callback, owner), entry) in callbacks.iter_mut().zip(owners).zip(listeners) {
            callback.write(entry.callback as *const c_void);
            owner.write(entry.plugin_id);
        }

        listeners.len()
    }

    fn clear_all(&mut self) {
        for (index, listeners) in self.listeners.iter_mut().enumerate() {
            *listeners = Vec::new();
            LISTENER_COUNTS[index].store(0, Ordering::Relaxed);
        }
    }

    fn clear_plugin(&mut self, plugin_id: usize) {
        for (index, listeners) in self.listeners.iter_mut().enumerate() {
            listeners.retain(|entry| entry.plugin_id != plugin_id);
            LISTENER_COUNTS[index].store(listeners.len(), Ordering::Relaxed);
        }
    }
}

pub(crate) static LISTENER_DISPATCHER: LazyLock<RwLock<ListenerDispatcher>> = LazyLock::new(|| RwLock::new(ListenerDispatcher::new()));

pub(crate) fn count(listener_id: i32) -> usize {
    listener_index(listener_id).map_or(0, |index| LISTENER_COUNTS[index].load(Ordering::Relaxed))
}

pub(crate) fn snapshot(listener_id: i32) -> Vec<(usize, usize)> {
    let dispatcher = LISTENER_DISPATCHER.read().unwrap_or_else(|error| error.into_inner());
    dispatcher.listeners[listener_id as usize]
        .iter()
        .map(|entry| (entry.callback, entry.plugin_id))
        .collect()
}

pub(crate) fn contains(listener_id: i32, callback: usize, owner: usize) -> bool {
    let dispatcher = LISTENER_DISPATCHER.read().unwrap_or_else(|error| error.into_inner());
    dispatcher.listeners[listener_id as usize]
        .iter()
        .any(|entry| entry.callback == callback && entry.plugin_id == owner)
}

pub(crate) fn clear_all() {
    LISTENER_DISPATCHER.write().unwrap_or_else(|error| error.into_inner()).clear_all();
}

pub(crate) fn clear_plugin(plugin_id: usize) {
    LISTENER_DISPATCHER
        .write()
        .unwrap_or_else(|error| error.into_inner())
        .clear_plugin(plugin_id);
}
