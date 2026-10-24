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
    if name == b"S2RListenerApi" {
        static API: S2RListenerApi = S2RListenerApi {
            register_listener: None,
            register_listener_with_priority: None,
            unregister_listener: None,
        };
        return (&API as *const S2RListenerApi).cast();
    }
    if name == b"S2RInterfaceApi" {
        static API: S2RInterfaceApi = S2RInterfaceApi {
            register_interface: Some(crate::exports::interfaces::s2r_interface_register),
            find: Some(crate::exports::interfaces::s2r_interface_find),
            invoke: Some(crate::exports::interfaces::s2r_interface_invoke),
        };
        return (&API as *const S2RInterfaceApi).cast();
    }
    macro_rules! tables {
        ($($api:ident),*) => { $(if name == stringify!($api).as_bytes() {
            static API: LazyLock<$api> = LazyLock::new($api::default);
            return std::ptr::from_ref(&*API).cast();
        })* };
    }
    tables!(
        S2RPlayerApi,
        S2RSchemaApi,
        S2REventApi,
        S2RCommandApi,
        S2RConsoleApi,
        S2RTimerApi,
        S2RConVarApi,
        S2REntityApi,
        S2RTransmitApi,
        S2RUserMessageApi,
        S2REngineApi,
        S2RKeyValuesApi,
        S2RCustomHudApi,
        S2RTraceApi,
        S2RNavMeshApi,
        S2RTranslationApi
    );
    std::ptr::null()
}

#[test]
fn generated_contract_owns_data_and_rejects_mismatches_panics_and_stale_handles() {
    let host = S2RHostApi {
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
    assert_eq!(consumers(10), HashSet::from([20]));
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
    clear_plugin(20);
    assert!(consumers(10).is_empty());
    assert_eq!(client.add(0), 7);
    assert_eq!(consumers(10), HashSet::from([20]));
    begin_unload(10);
    assert!(CounterClient::get().is_none());
    {
        let _provider = ActivePlugin::enter(10);
        assert_eq!(CounterClient::get().unwrap().add(0), 7);
    }
    clear_plugin(10);
    assert_eq!(drops.get(), 2);
    assert!(CounterClient::get().is_none());
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| client.add(1))).is_err());
    source2rust_host::clear_host();
    finish_shutdown();
}
