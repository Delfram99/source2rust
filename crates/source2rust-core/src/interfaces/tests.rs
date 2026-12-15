use std::cell::Cell;
use std::ffi::{CStr, c_char, c_void};
use std::rc::Rc;
use std::sync::LazyLock;

use source2rust_abi::*;
use source2rust_sdk::plugin_interface;

use super::*;

#[plugin_interface(name = "test:counter", version = 1)]
pub trait Counter {
    fn add(&self, amount: i32) -> i32;
    fn echo(&self, text: &str) -> String;
    fn bytes(&self, value: &[u8]) -> Vec<u8>;
    fn fail(&self);
}

#[plugin_interface(name = "test:counter", version = 1)]
pub trait WrongContract {
    fn add(&self, amount: f32) -> i32;
}

struct Service {
    value: Cell<i32>,
    drops: Rc<Cell<usize>>,
}

impl Counter for Service {
    fn add(&self, amount: i32) -> i32 {
        assert_eq!(active_plugin(), 10);
        self.value.set(self.value.get() + amount);
        self.value.get()
    }

    fn echo(&self, text: &str) -> String {
        // A nested call must neither borrow the registry nor lose ownership.
        assert_eq!(CounterClient::get().unwrap().add(1), self.value.get());
        text.into()
    }

    fn bytes(&self, value: &[u8]) -> Vec<u8> {
        value.to_vec()
    }

    fn fail(&self) {
        panic!("provider failure");
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        assert_eq!(active_plugin(), 10);
        self.drops.set(self.drops.get() + 1);
    }
}

unsafe extern "C" fn log(_: u32, _: *const c_char) {}

unsafe extern "C" fn host_interface(name: *const c_char, _: i32) -> *const c_void {
    let name = unsafe { CStr::from_ptr(name) }.to_bytes();
    if name == b"RSListenerApi" {
        static API: RSListenerApi = RSListenerApi {
            register_listener_with_priority: None,
            unregister_listener: None,
        };
        return (&API as *const RSListenerApi).cast();
    }

    if name == b"RSInterfaceApi" {
        static API: RSInterfaceApi = RSInterfaceApi {
            register_interface: Some(crate::exports::interfaces::rs_interface_register),
            find: Some(crate::exports::interfaces::rs_interface_find),
            invoke: Some(crate::exports::interfaces::rs_interface_invoke),
        };
        return (&API as *const RSInterfaceApi).cast();
    }

    macro_rules! tables {
        ($($api:ident),*) => { $(if name == stringify!($api).as_bytes() {
            static API: LazyLock<$api> = LazyLock::new($api::default);
            return std::ptr::from_ref(&*API).cast();
        })* };
    }

    tables!(
        RSPlayerApi,
        RSSchemaApi,
        RSEventApi,
        RSCommandApi,
        RSConsoleApi,
        RSLogApi,
        RSAdminApi,
        RSGameDataApi,
        RSNativeFunctionApi,
        RSTypedHookApi,
        RSTimerApi,
        RSConVarApi,
        RSEntityApi,
        RSTransmitApi,
        RSUserMessageApi,
        RSEngineApi,
        RSKeyValuesApi,
        RSCustomHudApi,
        RSTraceApi,
        RSNavMeshApi,
        RSTranslationApi
    );

    std::ptr::null()
}

#[test]
fn interface_registry_reclaims_entries_without_reusing_handles() {
    unsafe extern "C" fn ping(_: *mut c_void, _: u32, _: *const c_void, _: *mut c_void) -> bool {
        true
    }

    unsafe extern "C" fn release(_: *mut c_void) {}

    {
        let _other = ActivePlugin::enter(20);
        assert!(register("ping", 2, "()", std::ptr::null_mut(), ping, release));
    }
    let other = find("ping", 2, "()");
    assert_ne!(other, 0);

    let _active = ActivePlugin::enter(10);
    let mut previous = 0;
    for _ in 0..1_000 {
        assert!(register("ping", 1, "()", std::ptr::null_mut(), ping, release));
        let handle = find("ping", 1, "()");
        assert!(handle > previous);
        REGISTRY.with_borrow(|registry| assert!(registry.resolve(previous).is_none()));
        clear_plugin(10);
        previous = handle;
    }

    assert_eq!(find("ping", 1, "()"), 0);
    assert_eq!(find("ping", 2, "()"), other);
    clear_plugin(20);
    REGISTRY.with_borrow(|registry| {
        assert!(registry.entries.is_empty());
        assert!(registry.by_name.is_empty());
    });
}

#[test]
fn generated_contract_owns_data_and_rejects_mismatches_panics_and_stale_handles() {
    let host = RSHostApi {
        version: API_VERSION as i32,
        get_interface: host_interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&host) });

    let drops = Rc::new(Cell::new(0));
    {
        let _active = ActivePlugin::enter(10);
        CounterRegistrar::register(Service {
            value: Cell::new(0),
            drops: drops.clone(),
        });
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                CounterRegistrar::register(Service {
                    value: Cell::new(0),
                    drops: drops.clone(),
                });
            }))
            .is_err()
        );
        assert_eq!(drops.get(), 1);
    }
    let _consumer = ActivePlugin::enter(20);
    let client = CounterClient::get().unwrap();
    assert!(WrongContractClient::get().is_none());

    let _: fn(&WrongContractClient, f32) -> i32 = WrongContract::add;
    assert_eq!(find(CounterClient::NAME, 2, CounterClient::CONTRACT), 0);
    assert_eq!(client.add(5), 5);
    assert_eq!(client.echo("embedded\0text"), "embedded\0text");
    assert_eq!(client.bytes(&[0, 255, 3]), [0, 255, 3]);
    assert!(client.bytes(&[]).is_empty());
    assert_eq!(active_plugin(), 20);
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| client.fail())).is_err());
    assert_eq!(active_plugin(), 20);
    assert_eq!(client.add(1), 7);

    begin_unload(10);
    assert!(CounterClient::get().is_none());
    assert!(std::panic::catch_unwind(|| client.add(1)).is_err());
    {
        let _provider = ActivePlugin::enter(10);
        assert_eq!(CounterClient::get().unwrap().add(0), 7);
    }
    clear_plugin(10);
    finish_unload(10);
    assert_eq!(drops.get(), 2);
    assert!(CounterClient::get().is_none());
    assert!(std::panic::catch_unwind(|| client.add(1)).is_err());

    // Re-registering the same contract must never revive a cached client.
    {
        let _provider = ActivePlugin::enter(10);
        CounterRegistrar::register(Service {
            value: Cell::new(0),
            drops: drops.clone(),
        });
    }
    assert!(std::panic::catch_unwind(|| client.add(1)).is_err());
    assert_eq!(CounterClient::get().unwrap().add(1), 1);
    clear_plugin(10);
    assert_eq!(drops.get(), 3);

    source2rust_host::clear_host();
    finish_shutdown();
}
