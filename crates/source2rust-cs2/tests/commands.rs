mod common;

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::LazyLock;

use source2rust_abi::*;
use source2rust_cs2::prelude::*;

plugin! {
    name: "Chat test",
    version: "1",
    author: "Source2Rust",
    description: "Checks plugin chat output.",
    chat_prefix: Localizer::new("shop").message("chat.prefix", &[]),
}

thread_local! {
    static REQUIREMENTS: RefCell<Vec<(String, u32, String)>> = const { RefCell::new(Vec::new()) };
    static COMMANDS: RefCell<Vec<(String, RSCommandCallback)>> = const { RefCell::new(Vec::new()) };
    static LISTENERS: RefCell<Vec<(String, i32, RSCommandListenerCallback)>> = const { RefCell::new(Vec::new()) };
    static CALLS: Cell<usize> = const { Cell::new(0) };
    static ERRORS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static WARNINGS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<(i32, i32, String)>> = const { RefCell::new(Vec::new()) };
    static HTML: RefCell<Vec<(i32, String, i32)>> = const { RefCell::new(Vec::new()) };
    static PLAYER_HANDLE: Cell<i32> = const { Cell::new(12345) };
    static CLIENT_COMMANDS: RefCell<Vec<(bool, i32, String)>> = const { RefCell::new(Vec::new()) };
    static LANGUAGE_READS: Cell<usize> = const { Cell::new(0) };
    static GERMAN: Cell<bool> = const { Cell::new(true) };
    static PREFIX_LOOKUPS: Cell<usize> = const { Cell::new(0) };
}

unsafe extern "C" fn translate(catalog: *const c_char, slot: i32, key: *const c_char) -> *const c_char {
    let language = if slot == 7 && GERMAN.get() { c"de" } else { c"en" };
    unsafe { find_translation(catalog, language.as_ptr(), key) }
}

unsafe extern "C" fn find_translation(catalog: *const c_char, language: *const c_char, key: *const c_char) -> *const c_char {
    match unsafe { CStr::from_ptr(key) }.to_bytes() {
        b"chat.prefix" if unsafe { CStr::from_ptr(catalog) } == c"shop" => {
            PREFIX_LOOKUPS.set(PREFIX_LOOKUPS.get() + 1);
            if unsafe { CStr::from_ptr(language) } == c"de" {
                c"{green}[Laden]".as_ptr()
            } else {
                c"{green}[Shop]".as_ptr()
            }
        }
        b"greeting" => {
            if unsafe { CStr::from_ptr(language) }.to_bytes() == b"de" {
                c"{green}Hallo, {0}!".as_ptr()
            } else {
                c"{green}Hello, {0}!".as_ptr()
            }
        }
        b"command.usage" => c"Usage: {0} {1}".as_ptr(),
        b"command.usage_min_args" => c"Usage: {0} (requires at least {1} arguments)".as_ptr(),
        _ => std::ptr::null(),
    }
}

unsafe extern "C" fn register(
    name: *const c_char,
    _: *const c_char,
    callback: RSCommandCallback,
    flags: u32,
    group: *const c_char,
) -> bool {
    REQUIREMENTS.with_borrow_mut(|requirements| {
        requirements.push((
            unsafe { CStr::from_ptr(name) }.to_str().unwrap().into(),
            flags,
            unsafe { CStr::from_ptr(group) }.to_str().unwrap().into(),
        ))
    });
    COMMANDS.with_borrow_mut(|commands| commands.push((unsafe { CStr::from_ptr(name) }.to_str().unwrap().to_owned(), callback)));
    true
}

unsafe extern "C" fn listen(name: *const c_char, mode: i32, callback: RSCommandListenerCallback) -> bool {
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

unsafe extern "C" fn player_handle(slot: i32) -> i32 {
    if slot == 7 { PLAYER_HANDLE.get() } else { -1 }
}

unsafe extern "C" fn max_players() -> i32 {
    11
}

unsafe extern "C" fn in_game(slot: i32) -> bool {
    (7..=10).contains(&slot)
}

unsafe extern "C" fn fake_client(slot: i32) -> bool {
    slot == 10
}

unsafe extern "C" fn client_language(slot: i32) -> *const c_char {
    LANGUAGE_READS.set(LANGUAGE_READS.get() + 1);
    if slot == 7 && GERMAN.get() {
        c"de".as_ptr()
    } else {
        c"en".as_ptr()
    }
}

unsafe extern "C" fn client_command(slot: i32, command: *const c_char) {
    let command = unsafe { CStr::from_ptr(command) }.to_str().unwrap().to_owned();
    CLIENT_COMMANDS.with_borrow_mut(|commands| commands.push((false, slot, command)));
}

unsafe extern "C" fn fake_client_command(slot: i32, command: *const c_char) {
    let command = unsafe { CStr::from_ptr(command) }.to_str().unwrap().to_owned();
    CLIENT_COMMANDS.with_borrow_mut(|commands| commands.push((true, slot, command)));
}

static PLAYER_API: std::sync::LazyLock<RSPlayerApi> = std::sync::LazyLock::new(|| RSPlayerApi {
    get_controller_handle: Some(player_handle),
    get_max_players: Some(max_players),
    is_in_game: Some(in_game),
    is_fake_client: Some(fake_client),
    get_client_language: Some(client_language),
    change_team: None,
    ..Default::default()
});

static LISTENER_API: RSListenerApi = RSListenerApi {
    unregister_listener: None,
    register_listener_with_priority: None,
};

static SCHEMA_API: LazyLock<RSSchemaApi> = LazyLock::new(RSSchemaApi::default);

static EVENT_API: LazyLock<RSEventApi> = LazyLock::new(RSEventApi::default);

static COMMAND_API: LazyLock<RSCommandApi> = LazyLock::new(|| RSCommandApi {
    register_command: Some(register),
    add_command_listener: Some(listen),
    client_command: Some(client_command),
    fake_client_command: Some(fake_client_command),
    ..RSCommandApi::default()
});

static CONSOLE_API: RSConsoleApi = RSConsoleApi {
    print_to_server: Some(print_to_server),
    print_to_client: Some(print_to_client),
    print_to_all_clients: Some(print_to_all_clients),
    print_center_html: Some(print_center_html),
    print_center_html_all: Some(print_center_html_all),
};

unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
    static CONVAR: LazyLock<source2rust_abi::RSConVarApi> = LazyLock::new(source2rust_abi::RSConVarApi::default);
    static TIMER: LazyLock<RSTimerApi> = LazyLock::new(RSTimerApi::default);
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"RSPlayerApi" => std::ptr::from_ref(&*PLAYER_API).cast(),
        b"RSListenerApi" => (&raw const LISTENER_API).cast(),
        b"RSSchemaApi" => std::ptr::from_ref(&*SCHEMA_API).cast(),
        b"RSEventApi" => std::ptr::from_ref(&*EVENT_API).cast(),
        b"RSCommandApi" => std::ptr::from_ref(&*COMMAND_API).cast(),
        b"RSConsoleApi" => (&raw const CONSOLE_API).cast(),
        b"RSTimerApi" => std::ptr::from_ref(&*TIMER).cast(),
        b"RSConVarApi" => std::ptr::from_ref(&*CONVAR).cast(),
        b"RSEntityApi" => {
            static ENTITY: LazyLock<source2rust_abi::RSEntityApi> = LazyLock::new(source2rust_abi::RSEntityApi::default);
            std::ptr::from_ref(&*ENTITY).cast()
        }
        b"RSTransmitApi" => {
            static TRANSMIT: std::sync::LazyLock<source2rust_abi::RSTransmitApi> =
                std::sync::LazyLock::new(source2rust_abi::RSTransmitApi::default);
            std::ptr::from_ref(&*TRANSMIT).cast()
        }
        b"RSKeyValuesApi" => {
            static KEYVALUES: std::sync::LazyLock<source2rust_abi::RSKeyValuesApi> =
                std::sync::LazyLock::new(source2rust_abi::RSKeyValuesApi::default);
            (&*KEYVALUES as *const source2rust_abi::RSKeyValuesApi).cast()
        }
        b"RSTranslationApi" => {
            static API: std::sync::LazyLock<source2rust_abi::RSTranslationApi> = std::sync::LazyLock::new(|| RSTranslationApi {
                find_for_player: Some(translate),
                find: Some(find_translation),
            });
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
        b"RSUserMessageApi" => {
            static USER_MESSAGE: std::sync::LazyLock<source2rust_abi::RSUserMessageApi> =
                std::sync::LazyLock::new(source2rust_abi::RSUserMessageApi::default);
            std::ptr::from_ref(&*USER_MESSAGE).cast()
        }
        name => common::core_service(name),
    }
}

unsafe extern "C" fn log(level: u32, message: *const c_char) {
    if level == LOG_ERROR {
        ERRORS.with_borrow_mut(|errors| errors.push(unsafe { CStr::from_ptr(message) }.to_string_lossy().into_owned()));
    } else if level == LOG_WARN {
        WARNINGS.with_borrow_mut(|warnings| warnings.push(unsafe { CStr::from_ptr(message) }.to_string_lossy().into_owned()));
    }
}

#[console_command("rs_test", "Test parsed arguments")]
#[command_helper(min_args = 2, usage = "<text> <number>", who_can_execute = ServerOnly)]
fn test_command(player: Option<CCSPlayerController>, args: CommandArgs) {
    assert!(player.is_none());
    assert_eq!(args.count(), 2);
    assert_eq!(args.get(0), Some("quoted value"));
    assert_eq!(args.get_i32(1), Some(42));
    assert_eq!(args.args_string(), "\"quoted value\" 42");
    CALLS.set(CALLS.get() + 1);
}

#[console_command("rs_client", "Requires a player")]
fn client_only(_: CCSPlayerController, _: &str) {
    panic!("must not run from server console");
}

const ECHO: &str = "rs_echo";
const ECHO_DESCRIPTION: &str = "Reply to the caller";

#[console_command(ECHO, ECHO_DESCRIPTION)]
#[command_helper(min_args = 1, usage = "<message>", who_can_execute = ClientAndServer)]
fn echo<'a>(_: Option<CCSPlayerController>, command: &CommandInfo<'a>) {
    command.reply(command.args());
}

#[console_command("rs_translated", "Localized reply")]
fn translated_reply(_: Option<CCSPlayerController>, command: &CommandInfo) {
    if let Some(language) = command.arguments().get(0) {
        command.reply(translations::CORE.t("greeting", language, &[&"Player"]));
    } else {
        command.reply(translations::CORE.message("greeting", &[&"Player"]));
    }
}

#[console_command("rs_translated_all", "Localized broadcast")]
fn translated_broadcast(_: Option<CCSPlayerController>, command: &CommandInfo) {
    if let Some(language) = command.arguments().get(0) {
        console::print_to_chat_all(translations::CORE.t("greeting", language, &[&"Player"]));
    } else {
        console::print_to_chat_all(translations::CORE.message("greeting", &[&"Player"]));
    }
}

#[console_command("rs_invalid_translation", "Check translation failures")]
fn invalid_translation(_: Option<CCSPlayerController>, command: &CommandInfo) {
    command.reply(translations::CORE.message(command.args(), &[]));
}

const JOIN_TEAM: &str = "jointeam";

#[command_listener(JOIN_TEAM)]
fn jointeam<'a>(_: Option<CCSPlayerController>, info: &commands::CommandInfo<'a>) -> Action {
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
        source2rust_host::init_host(&RSHostApi {
            version: source2rust_abi::API_VERSION as i32,
            get_interface: interface,
            log,
        })
    });
    source2rust_host::events::commands::register_all().unwrap();
    hook_command_listener!("panic", panicking);
    hook_command_listener!("api_error", invalid_output);
    hook_command_listener!("jointeam_post", post, jointeam);
    hook_command_listener!("jointeam_mode", mode = HookMode::Post, jointeam);
    hook_command_listener!("inline", |player, command| {
        assert!(player.is_none());
        assert!(command.is_console());
        Action::Handled
    });
    commands::add_listener("callback", on_command_listener!(|_, command| command.reply("OK")));

    let values = [c"rs_test".as_ptr(), c"quoted value".as_ptr(), c"42".as_ptr()];
    let args = RSCommandArgs {
        count: 3,
        values: values.as_ptr(),
        command_line: c"rs_test \"quoted value\" 42".as_ptr(),
        args_string: c"\"quoted value\" 42".as_ptr(),
    };
    let command = |name| COMMANDS.with_borrow(|commands| commands.iter().find(|(registered, _)| registered == name).unwrap().1.unwrap());
    for slot in [0, 7] {
        for context in [COMMAND_CONTEXT_CHAT, COMMAND_CONTEXT_CONSOLE] {
            unsafe {
                command("rs_test")(slot, context, &args);
                command("rs_test")(slot, context, &RSCommandArgs { count: 1, ..args });
            }
        }
    }
    assert_eq!(CALLS.get(), 0);
    OUTPUT.with_borrow(|messages| assert!(messages.is_empty(), "server-only commands must not reply to players"));
    ERRORS.with_borrow(|errors| assert!(errors.is_empty(), "server-only callbacks must not run for players"));
    unsafe {
        command("rs_test")(-1, COMMAND_CONTEXT_CONSOLE, &args);
        command("rs_client")(-1, COMMAND_CONTEXT_CONSOLE, &args);
    }
    assert_eq!(CALLS.get(), 1);
    OUTPUT.with_borrow(|messages| {
        assert_eq!(
            messages.as_slice(),
            &[(-1, 0, "This command can only be executed by clients.\n".to_owned())],
        );
    });

    OUTPUT.with_borrow_mut(Vec::clear);
    let echo = command("rs_echo");
    let values = [c"rs_echo".as_ptr(), c"hello 100%".as_ptr()];
    let missing = RSCommandArgs {
        count: 1,
        values: values.as_ptr(),
        command_line: c"rs_echo".as_ptr(),
        args_string: c"".as_ptr(),
    };
    unsafe {
        echo(7, COMMAND_CONTEXT_CHAT, &missing);
        echo(7, COMMAND_CONTEXT_CONSOLE, &missing);
        echo(-1, COMMAND_CONTEXT_CONSOLE, &missing);
        echo(
            7,
            COMMAND_CONTEXT_CHAT,
            &RSCommandArgs {
                count: 2,
                command_line: c"rs_echo hello 100%".as_ptr(),
                args_string: c"hello 100%".as_ptr(),
                ..missing
            },
        );
    }
    OUTPUT.with_borrow(|output| {
        assert_eq!(
            output.as_slice(),
            &[
                (7, 3, "Usage: rs_echo <message>".to_owned()),
                (7, 2, "Usage: rs_echo <message>\n".to_owned()),
                (-1, 0, "Usage: rs_echo <message>\n".to_owned()),
                (7, 3, "hello 100%".to_owned()),
            ]
        )
    });
    ERRORS.with_borrow(|errors| assert!(errors.is_empty(), "unexpected callback errors: {errors:?}"));
    OUTPUT.with_borrow_mut(Vec::clear);
    let values = [c"rs_echo".as_ptr(), c"{GrEeN}Ready{default}".as_ptr()];
    let colored = RSCommandArgs {
        count: 2,
        values: values.as_ptr(),
        command_line: c"rs_echo {GrEeN}Ready{default}".as_ptr(),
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
        ("jointeam_post", EVENT_HOOK_POST, HOOK_HANDLED),
        ("jointeam_mode", EVENT_HOOK_POST, HOOK_HANDLED),
        ("inline", EVENT_HOOK_PRE, HOOK_HANDLED),
        ("callback", EVENT_HOOK_PRE, HOOK_CONTINUE),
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

#[test]
fn translated_output_uses_recipient_language_and_formats_once_per_broadcast_language() {
    assert!(unsafe {
        source2rust_host::init_host(&RSHostApi {
            version: source2rust_abi::API_VERSION as i32,
            get_interface: interface,
            log,
        })
    });
    source2rust_host::events::commands::register_all().unwrap();
    let player = CCSPlayerController::from_slot(7).unwrap();
    let lang = translations::CORE;
    console::print_to_chat(&player, lang.t("command.usage", "en", &[&"demo", &56]));
    console::print_to_chat_all(lang.t("command.usage", "5675", &[&"demo", &56]));
    OUTPUT.with_borrow(|output| {
        assert_eq!(
            output.as_slice(),
            &[(7, 3, "Usage: demo 56".into()), (-1, 3, "Usage: demo 56".into()),]
        )
    });
    OUTPUT.with_borrow_mut(Vec::clear);
    console::print_to_chat(&player, lang.message("greeting", &[&"Player"]));
    console::print_to_server(lang.message("greeting", &[&"Player"]));
    console::print_center_html(&player, lang.message("greeting", &[&"Player"]), 3);
    let command = COMMANDS.with_borrow(|commands| commands.iter().find(|(name, _)| name == "rs_translated").unwrap().1.unwrap());
    let values = [c"rs_translated".as_ptr()];
    let args = RSCommandArgs {
        count: 1,
        values: values.as_ptr(),
        command_line: values[0],
        args_string: c"".as_ptr(),
    };
    unsafe {
        command(7, COMMAND_CONTEXT_CHAT, &args);
        command(-1, COMMAND_CONTEXT_CONSOLE, &args);
    }
    OUTPUT.with_borrow(|output| {
        assert_eq!(
            output.as_slice(),
            &[
                (7, 3, " \x04Hallo, Player!".into()),
                (-1, 0, "{green}Hello, Player!".into()),
                (7, 3, " \x04Hallo, Player!".into()),
                (-1, 0, "{green}Hello, Player!\n".into()),
            ]
        )
    });
    HTML.with_borrow(|output| assert_eq!(output.as_slice(), &[(7, "{green}Hallo, Player!".into(), 3)]));

    OUTPUT.with_borrow_mut(Vec::clear);
    let broadcast = COMMANDS.with_borrow(|commands| commands.iter().find(|(name, _)| name == "rs_translated_all").unwrap().1.unwrap());
    for language in [c"en", c"de"] {
        let values = [c"rs_translated_all".as_ptr(), language.as_ptr()];
        let explicit = RSCommandArgs {
            count: 2,
            values: values.as_ptr(),
            command_line: c"rs_translated_all".as_ptr(),
            args_string: language.as_ptr(),
        };
        unsafe {
            command(7, COMMAND_CONTEXT_CHAT, &explicit);
            broadcast(7, COMMAND_CONTEXT_CHAT, &explicit);
        }
    }
    OUTPUT.with_borrow(|output| {
        assert_eq!(
            output.as_slice(),
            &[
                (7, 3, " \x04Hello, Player!".into()),
                (-1, 3, " \x04Hello, Player!".into()),
                (7, 3, " \x04Hallo, Player!".into()),
                (-1, 3, " \x04Hallo, Player!".into()),
            ]
        )
    });
    OUTPUT.with_borrow_mut(Vec::clear);
    unsafe {
        broadcast(7, COMMAND_CONTEXT_CHAT, &args);
    }
    OUTPUT.with_borrow(|output| {
        assert_eq!(
            output.as_slice(),
            &[
                (7, 3, " \x04Hallo, Player!".into()),
                (8, 3, " \x04Hello, Player!".into()),
                (9, 3, " \x04Hello, Player!".into()),
            ]
        )
    });

    struct Counted(Cell<usize>);
    impl std::fmt::Display for Counted {
        fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            self.0.set(self.0.get() + 1);
            output.write_str("Player")
        }
    }
    let name = Counted(Cell::new(0));
    for destination in [
        HudDestination::Chat,
        HudDestination::Console,
        HudDestination::Center,
        HudDestination::Notify,
        HudDestination::Alert,
    ] {
        OUTPUT.with_borrow_mut(Vec::clear);
        name.0.set(0);
        LANGUAGE_READS.set(0);
        console::print_to_all_clients(destination, lang.message("greeting", &[&name]));
        assert_eq!(name.0.get(), 2);
        assert_eq!(LANGUAGE_READS.get(), 3);
        let prefix = if destination == HudDestination::Chat { " \x04" } else { "{green}" };
        OUTPUT.with_borrow(|output| {
            assert_eq!(
                output.as_slice(),
                &[
                    (7, destination as i32, format!("{prefix}Hallo, Player!")),
                    (8, destination as i32, format!("{prefix}Hello, Player!")),
                    (9, destination as i32, format!("{prefix}Hello, Player!")),
                ]
            )
        });
    }
    HTML.with_borrow_mut(Vec::clear);
    console::print_center_html_all(lang.message("greeting", &[&"Player"]), 5);
    HTML.with_borrow(|output| {
        assert_eq!(
            output.as_slice(),
            &[
                (7, "{green}Hallo, Player!".into(), 5),
                (8, "{green}Hello, Player!".into(), 5),
                (9, "{green}Hello, Player!".into(), 5),
            ]
        )
    });
    GERMAN.set(false);
    OUTPUT.with_borrow_mut(Vec::clear);
    name.0.set(0);
    console::print_to_chat_all(lang.message("greeting", &[&name]));
    assert_eq!(name.0.get(), 1);
    OUTPUT.with_borrow(|output| assert!(output.iter().all(|(_, _, text)| text == " \x04Hello, Player!")));
    ERRORS.with_borrow(|errors| assert!(errors.is_empty(), "unexpected callback errors: {errors:?}"));

    OUTPUT.with_borrow_mut(Vec::clear);
    let invalid = COMMANDS.with_borrow(|commands| {
        commands
            .iter()
            .find(|(name, _)| name == "rs_invalid_translation")
            .unwrap()
            .1
            .unwrap()
    });
    for key in [c"missing", c"greeting"] {
        unsafe {
            invalid(
                7,
                COMMAND_CONTEXT_CHAT,
                &RSCommandArgs {
                    args_string: key.as_ptr(),
                    ..args
                },
            )
        };
    }
    OUTPUT.with_borrow(|output| assert!(output.is_empty(), "translation errors must not be sent to the player"));
    ERRORS.with_borrow(|errors| {
        assert_eq!(errors.len(), 2);
        assert!(errors[0].contains("Translation 'core/missing' was not found"));
        assert!(errors[1].contains("Translation 'core/greeting' requires argument {0}"));
    });
    source2rust_host::clear_host();
}

#[test]
fn long_client_text_is_bounded_before_ffi_after_formatting_and_colors() {
    assert!(unsafe {
        source2rust_host::init_host(&RSHostApi {
            version: source2rust_abi::API_VERSION as i32,
            get_interface: interface,
            log,
        })
    });
    let player = CCSPlayerController::from_slot(7).unwrap();

    for (text, expected) in [
        (String::new(), String::new()),
        ("x".repeat(254), "x".repeat(254)),
        ("x".repeat(255), "x".repeat(255)),
        ("{green}".repeat(40), format!(" {}", "\x04".repeat(40))),
    ] {
        console::print_to_chat(&player, &text);
        OUTPUT.with_borrow_mut(|output| assert_eq!(output.pop().unwrap().2, expected));
    }
    WARNINGS.with_borrow(|warnings| assert!(warnings.is_empty()));

    for (text, expected) in [
        ("x".repeat(256), "x".repeat(255)),
        ("\u{1f3ae}".repeat(64), "\u{1f3ae}".repeat(63)),
        (format!("{{green}}{}\u{20ac}", "x".repeat(252)), format!(" \x04{}", "x".repeat(252))),
    ] {
        console::print_to_chat_all(&text);
        OUTPUT.with_borrow_mut(|output| assert_eq!(output.pop().unwrap().2, expected));
    }
    WARNINGS.with_borrow(|warnings| assert_eq!(warnings.len(), 3));

    WARNINGS.with_borrow_mut(Vec::clear);
    let argument = "x".repeat(1024);
    console::print_to_chat_all(translations::CORE.message("greeting", &[&argument]));
    OUTPUT.with_borrow_mut(|output| {
        assert_eq!(output.len(), 3);
        assert!(output.iter().all(|(_, _, text)| text.len() == 255));
        assert!(output[0].2.starts_with(" \x04Hallo, "));
        assert!(output[1].2.starts_with(" \x04Hello, "));
        assert_eq!(output[1].2, output[2].2);
        output.clear();
    });
    WARNINGS.with_borrow(|warnings| assert_eq!(warnings.len(), 2, "warn once per language, not per recipient"));

    let html = format!("<font color=\"green\">{argument}</font>");
    console::print_center_html_all(&html, 5);
    HTML.with_borrow(|messages| assert_eq!(messages[0].1, html));
    console::print_to_server(&argument);
    OUTPUT.with_borrow(|output| assert_eq!(output[0].2, argument));
    source2rust_host::clear_host();
}

#[test]
fn plugin_prefix_is_installed_on_load_for_chat_and_command_replies() {
    unsafe extern "C" {
        fn rs_plugin_entry() -> *const RSPluginApi;
    }

    // SAFETY: The local plugin! entry exports a static lifecycle table.
    let plugin = unsafe { rs_plugin_entry().as_ref() }.expect("missing plugin API");
    let host = RSHostApi {
        version: API_VERSION as i32,
        get_interface: interface,
        log,
    };
    assert!(unsafe { plugin.on_load.unwrap()(&host, false) });
    assert_eq!(PREFIX_LOOKUPS.get(), 0);

    let player = CCSPlayerController::from_slot(7).unwrap();
    console::print_to_chat(&player, "Ready!");
    console::print_to_chat_all("Ready!");
    console::print_to_chat_all(translations::CORE.message("greeting", &[&"Player"]));
    console::print_to_center(&player, "Ready!");
    assert_eq!(PREFIX_LOOKUPS.get(), 5);

    let values = [c"rs_echo".as_ptr(), c"Ready!".as_ptr()];
    let args = RSCommandArgs {
        count: 2,
        values: values.as_ptr(),
        command_line: c"rs_echo Ready!".as_ptr(),
        args_string: values[1],
    };
    let echo = COMMANDS.with_borrow(|commands| commands.iter().find(|(name, _)| name == "rs_echo").unwrap().1.unwrap());
    unsafe {
        echo(7, COMMAND_CONTEXT_CHAT, &args);
        echo(7, COMMAND_CONTEXT_CONSOLE, &args);
        echo(-1, COMMAND_CONTEXT_CONSOLE, &args);
    }

    let german = " \x04[Laden]\x01 ";
    let english = " \x04[Shop]\x01 ";
    assert_eq!(
        OUTPUT.take(),
        [
            (7, 3, format!("{german}Ready!")),
            (7, 3, format!("{german}Ready!")),
            (8, 3, format!("{english}Ready!")),
            (9, 3, format!("{english}Ready!")),
            (7, 3, format!("{german}\x04Hallo, Player!")),
            (8, 3, format!("{english}\x04Hello, Player!")),
            (9, 3, format!("{english}\x04Hello, Player!")),
            (7, 4, "Ready!".into()),
            (7, 3, format!("{german}Ready!")),
            (7, 2, "[Laden] Ready!\n".into()),
            (-1, 0, "[Shop] Ready!\n".into()),
        ]
    );

    GERMAN.set(false);
    console::print_to_chat(&player, "Ready!");
    assert_eq!(OUTPUT.take(), [(7, 3, format!("{english}Ready!"))]);

    source2rust_sdk::console::prefix::broadcast("  Ready!  ".into(), |_, text| text.trim().into()).unwrap();
    assert_eq!(
        OUTPUT.take(),
        [(7, 3, "Ready!".into()), (8, 3, "Ready!".into()), (9, 3, "Ready!".into())]
    );

    console::__set_chat_prefix("[Shop]");
    console::print_to_chat_all("Ready!");
    assert_eq!(OUTPUT.take(), [(-1, 3, "[Shop] Ready!".into())]);

    console::__set_chat_prefix("");
    console::print_to_chat_all("[Manual] Ready!");
    assert_eq!(OUTPUT.take(), [(-1, 3, "[Manual] Ready!".into())]);

    unsafe {
        plugin.on_unload.unwrap()(false);
        plugin.on_finalize.unwrap()();
    }
}

#[console_command("rs_protected", "Protected command")]
#[console_command("rs_protected_alias", "Protected alias")]
#[requires_permissions(AdminFlags::KICK | AdminFlags::BAN)]
#[command_helper(group = "moderation")]
fn protected<'a>(_player: Option<CCSPlayerController>, _args: &'a CommandArgs<'a>) {}

#[console_command("rs_player", "Player only")]
fn player_command<'a>(player: CCSPlayerController, command: &'a CommandInfo<'a>) {
    command.reply(format!("{}: {}", player.slot(), command.arguments().get(0).unwrap()));
}

#[test]
fn manual_and_attributed_commands_share_callers_validation_and_replies() {
    assert!(unsafe {
        source2rust_host::init_host(&RSHostApi {
            version: API_VERSION as i32,
            get_interface: interface,
            log,
        })
    });
    source2rust_host::events::commands::register_all().unwrap();
    register_command!("rs_manual_player", "Player only", player_command);
    commands::register_command("rs_callback", "Player only", on_command!(player_command));
    register_command!("rs_manual_echo", ECHO_DESCRIPTION, echo, min_args = 1, usage = "<message>");
    register_command!("rs_inline", "Inline", |_, command| command.reply(command.args()));
    register_command!("rs_console", "Server only", echo, who_can_execute = ServerOnly);

    let run = |name: &str, slot, context, text: &CStr| {
        let callback = COMMANDS.with_borrow(|commands| commands.iter().find(|(registered, _)| registered == name).unwrap().1.unwrap());
        let line = CString::new(format!("{name} {}", text.to_str().unwrap()).trim_end()).unwrap();
        let name = CString::new(name).unwrap();
        let values = [name.as_ptr(), text.as_ptr()];
        let args = RSCommandArgs {
            count: if text.is_empty() { 1 } else { 2 },
            values: values.as_ptr(),
            command_line: line.as_ptr(),
            args_string: text.as_ptr(),
        };
        unsafe { callback(slot, context, &args) };
    };

    for name in ["rs_player", "rs_manual_player", "rs_callback"] {
        run(name, 7, COMMAND_CONTEXT_CHAT, c"ready");
        run(name, 7, COMMAND_CONTEXT_CONSOLE, c"ready");
        run(name, -1, COMMAND_CONTEXT_CONSOLE, c"ready");
        run(name, 3, COMMAND_CONTEXT_CHAT, c"ready");

        assert_eq!(
            OUTPUT.take(),
            [
                (7, 3, "7: ready".into()),
                (7, 2, "7: ready\n".into()),
                (-1, 0, "This command can only be executed by clients.\n".into()),
            ]
        );
    }

    for name in ["rs_echo", "rs_manual_echo"] {
        run(name, -1, COMMAND_CONTEXT_CONSOLE, c"ready");
        run(name, 7, COMMAND_CONTEXT_CHAT, c"");

        assert_eq!(
            OUTPUT.take(),
            [(-1, 0, "ready\n".into()), (7, 3, format!("Usage: {name} <message>"))]
        );
    }

    run("rs_inline", 7, COMMAND_CONTEXT_CHAT, c"ready");
    run("rs_console", 7, COMMAND_CONTEXT_CHAT, c"ready");
    run("rs_console", -1, COMMAND_CONTEXT_CONSOLE, c"ready");
    assert_eq!(OUTPUT.take(), [(7, 3, "ready".into()), (-1, 0, "ready\n".into())]);
    assert!(ERRORS.take().is_empty());

    source2rust_host::clear_host();
}

#[test]
fn command_macros_and_manual_registration_pass_permissions_to_the_host() {
    assert!(unsafe {
        source2rust_host::init_host(&RSHostApi {
            version: API_VERSION as i32,
            get_interface: interface,
            log,
        })
    });
    source2rust_host::events::commands::register_all().unwrap();
    commands::register_admin_command(
        "rs_manual_admin",
        "Manual",
        on_command!(|_: Option<CCSPlayerController>, _: &str| {}),
        AdminFlags::CUSTOM1,
        "tools",
    );
    register_command!("rs_manual_public", "Public", |_: Option<CCSPlayerController>, _: &str| {});
    register_command!(
        "rs_manual_protected",
        "Protected command",
        protected,
        requires_permissions = AdminFlags::KICK | AdminFlags::BAN,
        group = "moderation",
    );
    REQUIREMENTS.with_borrow(|requirements| {
        for name in ["rs_protected", "rs_protected_alias", "rs_manual_protected"] {
            let (_, flags, group) = requirements.iter().find(|entry| entry.0 == name).unwrap();
            assert_eq!(*flags, (AdminFlags::KICK | AdminFlags::BAN).bits());
            assert_eq!(group, "moderation");
        }
        let (_, flags, group) = requirements.iter().find(|entry| entry.0 == "rs_manual_admin").unwrap();
        assert_eq!(*flags, 1 << 15);
        assert_eq!(group, "tools");
        let (_, flags, group) = requirements.iter().find(|entry| entry.0 == "rs_manual_public").unwrap();
        assert_eq!(*flags, 0);
        assert!(group.is_empty());
    });
    source2rust_host::clear_host();
}
