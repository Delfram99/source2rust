use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_void};
use std::sync::LazyLock;

use source2rust_abi::*;
use source2rust_sdk::prelude::*;

thread_local! {
    static COMMANDS: RefCell<Vec<(String, S2RCommandCallback)>> = const { RefCell::new(Vec::new()) };
    static LISTENERS: RefCell<Vec<(String, i32, S2RCommandListenerCallback)>> = const { RefCell::new(Vec::new()) };
    static CALLS: Cell<usize> = const { Cell::new(0) };
    static ERRORS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<(i32, i32, String)>> = const { RefCell::new(Vec::new()) };
    static HTML: RefCell<Vec<(i32, String, i32)>> = const { RefCell::new(Vec::new()) };
    static HTML_FIX: Cell<bool> = const { Cell::new(false) };
    static PLAYER_HANDLE: Cell<i32> = const { Cell::new(12345) };
    static CLIENT_COMMANDS: RefCell<Vec<(bool, i32, String)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn register(name: *const c_char, _: *const c_char, callback: S2RCommandCallback) -> bool {
    COMMANDS.with_borrow_mut(|commands| commands.push((unsafe { CStr::from_ptr(name) }.to_str().unwrap().to_owned(), callback)));
    true
}
unsafe extern "C" fn listen(name: *const c_char, mode: i32, callback: S2RCommandListenerCallback) -> bool {
    LISTENERS.with_borrow_mut(|listeners| listeners.push((unsafe { CStr::from_ptr(name) }.to_str().unwrap().to_owned(), mode, callback)));
    true
}
unsafe extern "C" fn print_to_client(slot: i32, destination: i32, message: *const c_char) {
    let message = unsafe { CStr::from_ptr(message) }.to_str().unwrap().to_owned();
    OUTPUT.with_borrow_mut(|output| output.push((slot, destination, message)));
}
unsafe extern "C" fn print_to_server(message: *const c_char) {
    unsafe { print_to_client(-1, 0, message) };
}

unsafe extern "C" fn print_to_all_clients(destination: i32, message: *const c_char) {
    unsafe { print_to_client(-1, destination, message) };
}

unsafe extern "C" fn print_center_html(slot: i32, message: *const c_char, duration: i32) {
    let message = unsafe { CStr::from_ptr(message) }.to_str().unwrap().to_owned();
    HTML.with_borrow_mut(|messages| messages.push((slot, message, duration)));
}

unsafe extern "C" fn print_center_html_all(message: *const c_char, duration: i32) {
    unsafe { print_center_html(-1, message, duration) };
}

unsafe extern "C" fn enable_html_hud_fix() {
    HTML_FIX.set(true);
}

unsafe extern "C" fn player_handle(slot: i32) -> i32 {
    if slot == 7 { PLAYER_HANDLE.get() } else { -1 }
}

unsafe extern "C" fn client_command(slot: i32, command: *const c_char) {
    let command = unsafe { CStr::from_ptr(command) }.to_str().unwrap().to_owned();
    CLIENT_COMMANDS.with_borrow_mut(|commands| commands.push((false, slot, command)));
}

unsafe extern "C" fn fake_client_command(slot: i32, command: *const c_char) {
    let command = unsafe { CStr::from_ptr(command) }.to_str().unwrap().to_owned();
    CLIENT_COMMANDS.with_borrow_mut(|commands| commands.push((true, slot, command)));
}

static PLAYER_API: std::sync::LazyLock<S2RPlayerApi> = std::sync::LazyLock::new(|| S2RPlayerApi {
    get_controller_handle: Some(player_handle),
    change_team: None,
    ..Default::default()
});

static LISTENER_API: S2RListenerApi = S2RListenerApi {
    register_listener: None,
    unregister_listener: None,
    register_listener_with_priority: None,
};

static SCHEMA_API: LazyLock<S2RSchemaApi> = LazyLock::new(S2RSchemaApi::default);

static EVENT_API: LazyLock<S2REventApi> = LazyLock::new(S2REventApi::default);

static COMMAND_API: LazyLock<S2RCommandApi> = LazyLock::new(|| S2RCommandApi {
    register_command: Some(register),
    add_command_listener: Some(listen),
    client_command: Some(client_command),
    fake_client_command: Some(fake_client_command),
    ..S2RCommandApi::default()
});

static CONSOLE_API: S2RConsoleApi = S2RConsoleApi {
    print_to_server: Some(print_to_server),
    print_to_client: Some(print_to_client),
    print_to_all_clients: Some(print_to_all_clients),
    print_center_html: Some(print_center_html),
    print_center_html_all: Some(print_center_html_all),
    enable_html_hud_fix: Some(enable_html_hud_fix),
};

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    static CONVAR: LazyLock<source2rust_abi::S2RConVarApi> = LazyLock::new(source2rust_abi::S2RConVarApi::default);
    static TIMER: LazyLock<S2RTimerApi> = LazyLock::new(S2RTimerApi::default);
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"S2RPlayerApi" => std::ptr::from_ref(&*PLAYER_API).cast(),
        b"S2RListenerApi" => (&raw const LISTENER_API).cast(),
        b"S2RSchemaApi" => std::ptr::from_ref(&*SCHEMA_API).cast(),
        b"S2REventApi" => std::ptr::from_ref(&*EVENT_API).cast(),
        b"S2RCommandApi" => std::ptr::from_ref(&*COMMAND_API).cast(),
        b"S2RConsoleApi" => (&raw const CONSOLE_API).cast(),
        b"S2RTimerApi" => std::ptr::from_ref(&*TIMER).cast(),
        b"S2RConVarApi" => std::ptr::from_ref(&*CONVAR).cast(),
        b"S2REntityApi" => {
            static ENTITY: LazyLock<source2rust_abi::S2REntityApi> = LazyLock::new(source2rust_abi::S2REntityApi::default);
            std::ptr::from_ref(&*ENTITY).cast()
        }
        b"S2RTransmitApi" => {
            static TRANSMIT: std::sync::LazyLock<source2rust_abi::S2RTransmitApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RTransmitApi::default);
            std::ptr::from_ref(&*TRANSMIT).cast()
        }
        b"S2RKeyValuesApi" => {
            static KEYVALUES: std::sync::LazyLock<source2rust_abi::S2RKeyValuesApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RKeyValuesApi::default);
            (&*KEYVALUES as *const source2rust_abi::S2RKeyValuesApi).cast()
        }
        b"S2RNavMeshApi" => {
            static API: std::sync::LazyLock<source2rust_abi::S2RNavMeshApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RNavMeshApi::default);
            std::ptr::from_ref(&*API).cast()
        }
        b"S2RTraceApi" => {
            static TRACE: std::sync::LazyLock<source2rust_abi::S2RTraceApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RTraceApi::default);
            (&*TRACE as *const source2rust_abi::S2RTraceApi).cast()
        }
        b"S2RCustomHudApi" => {
            static CUSTOM_HUD: std::sync::LazyLock<source2rust_abi::S2RCustomHudApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RCustomHudApi::default);
            std::ptr::from_ref(&*CUSTOM_HUD).cast()
        }
        b"S2REngineApi" => {
            static ENGINE: std::sync::LazyLock<source2rust_abi::S2REngineApi> =
                std::sync::LazyLock::new(source2rust_abi::S2REngineApi::default);
            std::ptr::from_ref(&*ENGINE).cast()
        }
        b"S2RUserMessageApi" => {
            static USER_MESSAGE: std::sync::LazyLock<source2rust_abi::S2RUserMessageApi> =
                std::sync::LazyLock::new(source2rust_abi::S2RUserMessageApi::default);
            std::ptr::from_ref(&*USER_MESSAGE).cast()
        }
        _ => std::ptr::null(),
    }
}
unsafe extern "C" fn log(level: u32, message: *const c_char) {
    if level == LOG_ERROR {
        ERRORS.with_borrow_mut(|errors| errors.push(unsafe { CStr::from_ptr(message) }.to_string_lossy().into_owned()));
    }
}

#[console_command("s2r_test", "Test parsed arguments")]
#[command_helper(min_args = 2, usage = "<text> <number>", who_can_execute = ServerOnly)]
fn test_command(player: Option<CCSPlayerController>, args: CommandArgs) {
    assert!(player.is_none());
    assert_eq!(args.count(), 2);
    assert_eq!(args.get(0), Some("quoted value"));
    assert_eq!(args.get_i32(1), Some(42));
    assert_eq!(args.args_string(), "\"quoted value\" 42");
    CALLS.set(CALLS.get() + 1);
}

#[console_command("s2r_client", "Requires a player")]
fn client_only(_: CCSPlayerController, _: &str) {
    panic!("must not run from server console");
}

#[console_command("s2r_echo", "Reply to the caller")]
#[command_helper(min_args = 1, usage = "<message>")]
fn echo(_: Option<CCSPlayerController>, command: &CommandInfo) {
    command.reply(command.args());
}

#[command_listener("jointeam")]
fn jointeam(_: Option<CCSPlayerController>, info: &commands::CommandInfo) -> Action {
    assert!(info.is_console());
    Action::Handled
}

fn panicking(_: Option<CCSPlayerController>, _: &commands::CommandInfo) -> Action {
    panic!("callback panic");
}

fn invalid_output(_: Option<CCSPlayerController>, _: &commands::CommandInfo) -> Action {
    console::print_to_chat_all("invalid\0message");
    CALLS.set(CALLS.get() + 1);
    Action::Stop
}

#[test]
fn commands_use_engine_arguments_helpers_and_contain_callback_panics() {
    assert!(unsafe {
        source2rust_host::init_host(&S2RHostApi {
            version: 1,
            get_interface: interface,
            log,
        })
    });
    source2rust_host::events::commands::register_all().unwrap();
    hook_command_listener!("panic", panicking);
    hook_command_listener!("api_error", invalid_output);

    let values = [c"s2r_test".as_ptr(), c"quoted value".as_ptr(), c"42".as_ptr()];
    let args = S2RCommandArgs {
        count: 3,
        values: values.as_ptr(),
        command_line: c"s2r_test \"quoted value\" 42".as_ptr(),
        args_string: c"\"quoted value\" 42".as_ptr(),
    };
    let command = |name| COMMANDS.with_borrow(|commands| commands.iter().find(|(registered, _)| registered == name).unwrap().1.unwrap());
    unsafe {
        command("s2r_test")(-1, COMMAND_CONTEXT_CONSOLE, &args);
        command("s2r_test")(0, COMMAND_CONTEXT_CONSOLE, &args);
        command("s2r_client")(-1, COMMAND_CONTEXT_CONSOLE, &args);
    }
    assert_eq!(CALLS.get(), 1);
    OUTPUT.with_borrow(|messages| {
        assert!(
            messages
                .iter()
                .any(|(_, _, message)| message.contains("only be executed by clients"))
        );
        assert!(messages.iter().any(|(_, _, message)| message.contains("server console")));
    });

    OUTPUT.with_borrow_mut(Vec::clear);
    let echo = command("s2r_echo");
    let values = [c"s2r_echo".as_ptr(), c"hello 100%".as_ptr()];
    let missing = S2RCommandArgs {
        count: 1,
        values: values.as_ptr(),
        command_line: c"s2r_echo".as_ptr(),
        args_string: c"".as_ptr(),
    };
    unsafe {
        echo(7, COMMAND_CONTEXT_CHAT, &missing);
        echo(7, COMMAND_CONTEXT_CONSOLE, &missing);
        echo(-1, COMMAND_CONTEXT_CONSOLE, &missing);
        echo(
            7,
            COMMAND_CONTEXT_CHAT,
            &S2RCommandArgs {
                count: 2,
                command_line: c"s2r_echo hello 100%".as_ptr(),
                args_string: c"hello 100%".as_ptr(),
                ..missing
            },
        );
    }
    OUTPUT.with_borrow(|output| {
        assert_eq!(
            output.as_slice(),
            &[
                (7, 3, "Usage: s2r_echo <message>".to_owned()),
                (7, 2, "Usage: s2r_echo <message>\n".to_owned()),
                (-1, 0, "Usage: s2r_echo <message>\n".to_owned()),
                (7, 3, "hello 100%".to_owned()),
            ]
        )
    });
    ERRORS.with_borrow(|errors| assert!(errors.is_empty(), "unexpected callback errors: {errors:?}"));
    OUTPUT.with_borrow_mut(Vec::clear);
    let values = [c"s2r_echo".as_ptr(), c"{GrEeN}Ready{default}".as_ptr()];
    let colored = S2RCommandArgs {
        count: 2,
        values: values.as_ptr(),
        command_line: c"s2r_echo {GrEeN}Ready{default}".as_ptr(),
        args_string: values[1],
    };
    unsafe {
        echo(7, COMMAND_CONTEXT_CHAT, &colored);
        echo(7, COMMAND_CONTEXT_CONSOLE, &colored);
        echo(-1, COMMAND_CONTEXT_CONSOLE, &colored);
    }
    OUTPUT.with_borrow(|output| {
        assert_eq!(
            output.as_slice(),
            &[
                (7, 3, " \x04Ready\x01".into()),
                (7, 2, "{GrEeN}Ready{default}\n".into()),
                (-1, 0, "{GrEeN}Ready{default}\n".into()),
            ]
        );
    });
    for (name, expected_mode, expected) in [
        ("jointeam", EVENT_HOOK_PRE, HOOK_HANDLED),
        ("panic", EVENT_HOOK_PRE, HOOK_CONTINUE),
        ("api_error", EVENT_HOOK_PRE, HOOK_CONTINUE),
    ] {
        let (mode, callback) = LISTENERS.with_borrow(|listeners| {
            let (_, mode, callback) = listeners.iter().find(|(registered, _, _)| registered == name).unwrap();
            (*mode, callback.unwrap())
        });
        assert_eq!(mode, expected_mode);
        assert_eq!(unsafe { callback(-1, COMMAND_CONTEXT_CONSOLE, &args) }, expected);
    }
    ERRORS.with_borrow(|errors| {
        assert_eq!(errors.len(), 2);
        assert!(errors[0].contains("callback panic"));
        assert!(errors[1].contains("print_to_all_clients: invalid string argument"));
    });
    assert_eq!(CALLS.get(), 1);

    OUTPUT.with_borrow_mut(Vec::clear);
    let player = CCSPlayerController::from_slot(7).unwrap();
    console::print_to_chat_all("Hello everyone");
    console::print_to_center(&player, "Ready");
    console::print_to_chat(&player, "{red}Warning{default}");
    console::print_to_client(&player, HudDestination::Chat, "\x04Ready");
    console::print_to_all_clients(HudDestination::Chat, "{Light_Blue}Round{default}");
    console::print_to_console(&player, "{green}literal");
    console::print_to_center(&player, "{red}literal");
    console::print_to_chat_all(" \x04Ready");
    OUTPUT.with_borrow(|output| {
        assert_eq!(
            output.as_slice(),
            &[
                (-1, 3, "Hello everyone".into()),
                (7, 4, "Ready".into()),
                (7, 3, " \x07Warning\x01".into()),
                (7, 3, " \x04Ready".into()),
                (-1, 3, " \x0BRound\x01".into()),
                (7, 2, "{green}literal".into()),
                (7, 4, "{red}literal".into()),
                (-1, 3, " \x04Ready".into()),
            ]
        );
    });

    console::print_center_html(&player, "<b>100%</b>", 5);
    console::print_center_html_all("<b>Round started</b>", 3);
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| console::print_center_html(
            &player,
            "invalid\0message",
            5
        )))
        .is_err()
    );
    HTML.with_borrow(|messages| {
        assert_eq!(
            messages.as_slice(),
            &[(7, "<b>100%</b>".into(), 5), (-1, "<b>Round started</b>".into(), 3)]
        )
    });
    assert!(!HTML_FIX.get());
    console::enable_html_hud_fix();
    assert!(HTML_FIX.get());

    commands::client_command(&player, "status");
    commands::fake_client_command(&player, "jointeam 2");
    CLIENT_COMMANDS.with_borrow(|commands| assert_eq!(commands.as_slice(), &[(false, 7, "status".into()), (true, 7, "jointeam 2".into())]));

    PLAYER_HANDLE.set(54321);
    assert!(!player.is_valid());
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| console::print_to_chat(&player, "stale player"))).is_err());
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| console::print_center_html(
            &player,
            "stale player",
            5
        )))
        .is_err()
    );
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| commands::client_command(&player, "status"))).is_err());
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| commands::fake_client_command(
            &player,
            "jointeam 2"
        )))
        .is_err()
    );
    OUTPUT.with_borrow(|messages| assert_eq!(messages.len(), 8));
    HTML.with_borrow(|messages| assert_eq!(messages.len(), 2));
    CLIENT_COMMANDS.with_borrow(|commands| assert_eq!(commands.len(), 2));
    source2rust_host::clear_host();
}
