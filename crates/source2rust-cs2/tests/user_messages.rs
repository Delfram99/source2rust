mod common;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_void};
use std::sync::LazyLock;

use source2rust_abi::*;
use source2rust_cs2::prelude::*;

thread_local! {
    static MESSAGES: RefCell<HashMap<u64, Vec<u8>>> = RefCell::new(HashMap::new());
    static NEXT: Cell<u64> = const { Cell::new(1) };
    static FREED: Cell<usize> = const { Cell::new(0) };
    static SENT: Cell<usize> = const { Cell::new(0) };
    static READS: Cell<usize> = const { Cell::new(0) };
    static READ_ONLY: Cell<bool> = const { Cell::new(false) };
    static DIRECT_HANDLE: Cell<Option<u64>> = const { Cell::new(None) };
    static HOOKS: RefCell<Vec<(i32, i32, RSUserMessageCallback, bool)>> = const { RefCell::new(Vec::new()) };
    static OBSERVED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn sender(_: u64) -> i32 {
    7
}

unsafe extern "C" fn direct_recipient(handle: u64, output: *mut RSMessageRecipient) -> bool {
    if DIRECT_HANDLE.get() != Some(handle) {
        return false;
    }
    unsafe {
        output.write(RSMessageRecipient {
            slot: 2,
            connection: 41,
            is_hltv: true,
            ..Default::default()
        })
    };
    true
}

fn direct_message(message: UserMessage<'_>) -> Action {
    let recipient = message.direct_recipient().unwrap();
    assert_eq!((recipient.slot, recipient.connection, recipient.is_hltv), (2, 41, true));
    message.set_string("addons", "123");
    Action::Changed
}

fn incoming_message(message: UserMessage<'_>) -> Action {
    assert!(message.direct_recipient().is_none());
    assert_eq!(message.sender_slot(), Some(7));
    message.set_bytes("data", &[0, 255, 128, 7]);
    assert_eq!(message.get_bytes("data"), [0, 255, 128, 7]);
    Action::Stop
}

unsafe extern "C" fn create(_: *const c_char) -> u64 {
    let id = NEXT.replace(NEXT.get() + 1);
    MESSAGES.with_borrow_mut(|messages| messages.insert(id, b"original".to_vec()));
    id
}

unsafe extern "C" fn create_by_id(message_id: i32) -> u64 {
    if message_id != 124 {
        return 0;
    }
    unsafe { create(c"TextMsg".as_ptr()) }
}

unsafe extern "C" fn type_name(handle: u64) -> *const c_char {
    if MESSAGES.with_borrow(|messages| messages.contains_key(&handle)) {
        c"CUserMessageTextMsg".as_ptr()
    } else {
        std::ptr::null()
    }
}

unsafe extern "C" fn destroy(handle: u64) -> bool {
    let removed = MESSAGES.with_borrow_mut(|messages| messages.remove(&handle)).is_some();
    if removed {
        FREED.set(FREED.get() + 1);
    }
    removed
}

unsafe extern "C" fn send(handle: u64) -> bool {
    SENT.set(SENT.get() + 1);
    unsafe { destroy(handle) }
}

unsafe extern "C" fn read(handle: u64, _: *const c_char, _: i32, output: *mut u8, capacity: u32, length: *mut u32) -> bool {
    READS.set(READS.get() + 1);
    MESSAGES.with_borrow(|messages| {
        let Some(text) = messages.get(&handle) else {
            return false;
        };
        unsafe { length.write(text.len() as u32) };
        if capacity < text.len() as u32 {
            return false;
        }
        unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), output, text.len()) };
        true
    })
}

unsafe extern "C" fn write(handle: u64, _: *const c_char, _: i32, input: *const u8, length: u32) -> bool {
    if READ_ONLY.get() {
        return false;
    }
    MESSAGES.with_borrow_mut(|messages| {
        let Some(text) = messages.get_mut(&handle) else {
            return false;
        };
        *text = unsafe { std::slice::from_raw_parts(input, length as usize) }.to_vec();
        true
    })
}

unsafe extern "C" fn hook(message_id: i32, mode: i32, incoming: bool, callback: RSUserMessageCallback) -> bool {
    HOOKS.with_borrow_mut(|hooks| hooks.push((message_id, mode, callback, incoming)));
    true
}

unsafe extern "C" fn unhook(message_id: i32, mode: i32, incoming: bool, callback: RSUserMessageCallback) -> bool {
    HOOKS.with_borrow_mut(|hooks| {
        let Some(index) = hooks.iter().position(|(entry_id, entry_mode, entry_callback, entry_incoming)| {
            *entry_id == message_id && *entry_mode == mode && *entry_incoming == incoming && std::ptr::fn_addr_eq(*entry_callback, callback)
        }) else {
            return false;
        };
        hooks.remove(index);
        true
    })
}

static API: LazyLock<RSUserMessageApi> = LazyLock::new(|| RSUserMessageApi {
    umsg_create: Some(create),
    umsg_destroy: Some(destroy),
    umsg_send: Some(send),
    umsg_read_string: Some(read),
    umsg_write_string: Some(write),
    umsg_hook: Some(hook),
    umsg_unhook: Some(unhook),
    umsg_create_by_id: Some(create_by_id),
    umsg_get_type_name: Some(type_name),
    umsg_get_sender: Some(sender),
    umsg_get_direct_recipient: Some(direct_recipient),
    ..Default::default()
});

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    macro_rules! table {
        ($ty:ty) => {{
            static TABLE: LazyLock<$ty> = LazyLock::new(<$ty>::default);
            std::ptr::from_ref(&*TABLE).cast()
        }};
    }
    static PLAYER: std::sync::LazyLock<RSPlayerApi> = std::sync::LazyLock::new(|| RSPlayerApi {
        get_controller_handle: None,
        change_team: None,
        ..Default::default()
    });
    static LISTENER: RSListenerApi = RSListenerApi {
        unregister_listener: None,
        register_listener_with_priority: None,
    };
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"RSPlayerApi" => std::ptr::from_ref(&*PLAYER).cast(),
        b"RSListenerApi" => std::ptr::from_ref(&LISTENER).cast(),
        b"RSSchemaApi" => table!(RSSchemaApi),
        b"RSEventApi" => table!(RSEventApi),
        b"RSCommandApi" => table!(RSCommandApi),
        b"RSConsoleApi" => table!(RSConsoleApi),
        b"RSTimerApi" => table!(RSTimerApi),
        b"RSConVarApi" => table!(RSConVarApi),
        b"RSEntityApi" => table!(RSEntityApi),
        b"RSTransmitApi" => table!(RSTransmitApi),
        b"RSKeyValuesApi" => {
            static KEYVALUES: std::sync::LazyLock<source2rust_abi::RSKeyValuesApi> =
                std::sync::LazyLock::new(source2rust_abi::RSKeyValuesApi::default);
            (&*KEYVALUES as *const source2rust_abi::RSKeyValuesApi).cast()
        }
        b"RSTranslationApi" => {
            static API: std::sync::LazyLock<source2rust_abi::RSTranslationApi> =
                std::sync::LazyLock::new(source2rust_abi::RSTranslationApi::default);
            (&*API as *const source2rust_abi::RSTranslationApi).cast()
        }
        b"RSNavMeshApi" => {
            static API: std::sync::LazyLock<source2rust_abi::RSNavMeshApi> =
                std::sync::LazyLock::new(source2rust_abi::RSNavMeshApi::default);
            std::ptr::from_ref(&*API).cast()
        }
        b"RSTraceApi" => {
            static TRACE: std::sync::LazyLock<source2rust_abi::RSTraceApi> = std::sync::LazyLock::new(source2rust_abi::RSTraceApi::default);
            (&*TRACE as *const source2rust_abi::RSTraceApi).cast()
        }
        b"RSCustomHudApi" => {
            static CUSTOM_HUD: std::sync::LazyLock<source2rust_abi::RSCustomHudApi> =
                std::sync::LazyLock::new(source2rust_abi::RSCustomHudApi::default);
            std::ptr::from_ref(&*CUSTOM_HUD).cast()
        }
        b"RSEngineApi" => {
            static ENGINE: std::sync::LazyLock<source2rust_abi::RSEngineApi> =
                std::sync::LazyLock::new(source2rust_abi::RSEngineApi::default);
            std::ptr::from_ref(&*ENGINE).cast()
        }
        b"RSUserMessageApi" => std::ptr::from_ref(&*API).cast(),
        name => common::core_service(name),
    }
}

unsafe extern "C" fn log(_: u32, _: *const c_char) {}

#[user_message_handler(EBaseUserMessages::UM_TextMsg, PRE)]
fn edit_message(message: UserMessage<'_>) -> Action {
    message.set_repeated_string("param", 0, "edited");
    Action::Changed
}

const TEXT_MESSAGE: &str = "TextMsg";

#[user_message_handler(TEXT_MESSAGE)]
fn observe_message<'a>(message: UserMessage<'a>) {
    assert_eq!(message.type_name(), "CUserMessageTextMsg");
    OBSERVED.with_borrow_mut(|values| values.push(message.get_repeated_string("param", 0)));
}

#[test]
fn message_names_match_exactly_and_prefer_base_messages() {
    assert_eq!(user_messages::message_id("VoteFailed"), 348);
    assert_eq!(user_messages::message_id("CS_UM_VoteFailed"), 348);
    assert_eq!(user_messages::message_id("CallVoteFailed"), 345);
    assert_eq!(user_messages::message_id("Shake"), 120);
    assert_eq!(user_messages::message_id("CS_UM_Shake"), 312);
    assert_eq!(user_messages::message_id("ClientInfo"), 339);
    assert_eq!(user_messages::message_id("clc_ClientInfo"), 20);

    for name in [
        "VoteFai",
        "votefailed",
        "CCSUsrMsg_VoteFailed",
        "CCSUsrMsg_VoteFailed [348]",
        "UM_MAX_BASE",
        "MAX_BASE",
    ] {
        assert!(std::panic::catch_unwind(|| user_messages::message_id(name)).is_err(), "{name}");
    }
}

#[test]
fn ownership_hooks_and_callback_failures() {
    let host = RSHostApi {
        version: 1,
        get_interface: interface,
        log,
    };
    assert!(unsafe { source2rust_host::init_host(&host) });
    source2rust_host::user_messages::register_all().unwrap();
    let callbacks = HOOKS.with_borrow(|hooks| hooks.clone());
    assert!(callbacks.iter().all(|(id, _, _, _)| *id == 124));
    let pre = callbacks.iter().find(|(_, mode, _, _)| *mode == EVENT_HOOK_PRE).unwrap().2;
    let post = callbacks.iter().find(|(_, mode, _, _)| *mode == EVENT_HOOK_POST).unwrap().2;
    let handle = unsafe { create(c"TextMsg".as_ptr()) };
    assert_eq!(unsafe { pre(handle) }, HOOK_CHANGED);
    READ_ONLY.set(true);
    assert_eq!(unsafe { post(handle) }, HOOK_CONTINUE);
    assert_eq!(OBSERVED.take(), ["edited"]);
    assert_eq!(unsafe { pre(handle) }, HOOK_CONTINUE); // Rejected mutation is caught at the callback boundary.
    READ_ONLY.set(false);
    unsafe { destroy(handle) };

    let before = FREED.get();
    {
        let message = OwnedUserMessage::new("TextMsg");
        message.set_string("text", "owned");
        READS.set(0);
        assert_eq!(message.get_string("text"), "owned");
        assert_eq!(READS.get(), 1);
        let bytes = vec![0xff; 1024];
        message.set_bytes("text", &bytes);
        READS.set(0);
        assert_eq!(message.get_bytes("text"), bytes);
        assert_eq!(READS.get(), 2);
        READS.set(0);
        assert_eq!(message.get_string("text"), "\u{fffd}".repeat(1024));
        assert_eq!(READS.get(), 2);
        message.send();
    }
    assert_eq!(FREED.get(), before + 1);
    assert_eq!(SENT.get(), 1);
    source2rust_cs2::__runtime::panic_guard::catch_or_ignore("user message test", || {
        let _message = OwnedUserMessage::new("TextMsg");
        panic!("callback failed");
    });
    assert_eq!(FREED.get(), before + 2);
    assert!(MESSAGES.with_borrow(HashMap::is_empty));
    let before = FREED.get();
    let message = OwnedUserMessage::from_id(EBaseUserMessages::UM_TextMsg);
    let type_name = message.type_name();
    drop(message);
    assert_eq!(type_name, "CUserMessageTextMsg");
    assert_eq!(FREED.get(), before + 1);
    let message = OwnedUserMessage::from_id(124);
    assert_eq!(message.type_name(), "CUserMessageTextMsg");
    message.send();
    assert_eq!(FREED.get(), before + 2);
    assert_eq!(SENT.get(), 2);
    for id in [-1, 99999] {
        assert!(matches!(
            source2rust_host::user_messages::OwnedUserMessage::create_by_id(id),
            Err(source2rust_host::ApiError::UserMessageOperationFailed)
        ));
    }
    assert!(matches!(
        source2rust_host::user_messages::OwnedUserMessage::create_by_id(u64::MAX),
        Err(source2rust_host::ApiError::UserMessageOperationFailed)
    ));
    assert!(matches!(
        source2rust_host::user_messages::OwnedUserMessage::create_by_id(EBaseUserMessages(u32::MAX)),
        Err(source2rust_host::ApiError::UserMessageOperationFailed)
    ));
    assert!(MESSAGES.with_borrow(HashMap::is_empty));
    let hook = register_user_message!(EBaseUserMessages::UM_TextMsg, pOsT, observe_message);
    const TEXT_MSG: i32 = 124;
    register_user_message!(TEXT_MSG, observe_message);
    HOOKS.with_borrow(|hooks| {
        assert!(
            hooks[2..]
                .iter()
                .all(|(id, mode, _, incoming)| *id == 124 && *mode == EVENT_HOOK_POST && !incoming)
        )
    });
    hook.unregister();
    HOOKS.with_borrow(|hooks| assert_eq!(hooks.len(), 3));
    let named_hook = register_user_message!(TEXT_MESSAGE, observe_message);
    HOOKS.with_borrow(|hooks| assert_eq!(hooks.last().unwrap().0, 124));
    named_hook.unregister();
    let numeric_hook = register_user_message!(124, observe_message);
    numeric_hook.unregister();
    let cs_hook = register_user_message!(ECstrike15UserMessages::CS_UM_TextMsg_CSGOLegacy, observe_message);
    HOOKS.with_borrow(|hooks| assert_eq!(hooks.last().unwrap().0, 307));
    cs_hook.unregister();
    let cs_hook = register_user_message!("CS_UM_TextMsg_CSGOLegacy", observe_message);
    HOOKS.with_borrow(|hooks| assert_eq!(hooks.last().unwrap().0, 307));
    cs_hook.unregister();
    assert_eq!(user_messages::message_id("HintText"), 323);
    assert!(std::panic::catch_unwind(|| register_user_message!("UnknownMessage", observe_message)).is_err());
    assert!(unsafe { source2rust_host::user_messages::register(EBaseUserMessages(u32::MAX), EVENT_HOOK_PRE, false, pre) }.is_err());
    HOOKS.with_borrow(|hooks| assert_eq!(hooks.len(), 3));
    let incoming = register_user_message!(user_messages::CLC_Messages::clc_Move, incoming, incoming_message);
    let (id, mode, callback, direction) = HOOKS.with_borrow(|hooks| *hooks.last().unwrap());
    assert_eq!((id, mode, direction), (21, EVENT_HOOK_PRE, true));
    let handle = unsafe { create(c"Move".as_ptr()) };
    assert_eq!(unsafe { callback(handle) }, HOOK_STOP);
    unsafe { destroy(handle) };
    incoming.unregister();
    let named = register_user_message!("clc_Move", incoming, incoming_message);
    named.unregister();
    assert_eq!(user_messages::message_id("net_Tick"), 4);
    let direct = register_user_message!(NET_Messages::net_SignonState, direct, direct_message);
    let (id, mode, callback, incoming) = HOOKS.with_borrow(|hooks| *hooks.last().unwrap());
    assert_eq!((id, mode, incoming), (7, USER_MESSAGE_HOOK_DIRECT, false));
    let handle = unsafe { create(c"SignonState".as_ptr()) };
    DIRECT_HANDLE.set(Some(handle));
    assert_eq!(unsafe { callback(handle) }, HOOK_CHANGED);
    DIRECT_HANDLE.set(None);
    assert_eq!(MESSAGES.with_borrow(|messages| messages[&handle].clone()), b"123");
    unsafe { destroy(handle) };
    direct.unregister();
    assert_eq!(HOOKS.with_borrow(Vec::len), 3);
    source2rust_host::clear_host();
}
