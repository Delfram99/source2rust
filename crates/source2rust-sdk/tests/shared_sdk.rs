//! These declarations must compile without a game SDK or generated schema.
#![forbid(unsafe_code)]

use source2rust_sdk::prelude::*;

#[plugin_config("shared")]
struct Settings {
    #[config(default = true)]
    enabled: bool,
}

#[console_command("shared_status", "Shared SDK command")]
fn info(player: Client, command: &CommandInfo) {
    let event = OwnedEvent::create("shared_event", false);
    event.cancel();
    let _ = admin::check_access(None, "shared_status", AdminFlags::empty());
    command.reply(format!("Slot: {}", player.slot()));
}

#[listener(OnClientConnected)]
fn connected(_player: Option<Client>) {}

#[command_listener("shared_status", post)]
fn after_status(_player: Option<Client>, _command: &CommandInfo) {}

#[user_message_handler(124)]
fn message(_message: UserMessage<'_>) {}

#[user_message_handler(125)]
fn handle(_message: UserMessage<'_>) {}

struct SharedEvent;

impl EventSpec for SharedEvent {
    type Player = Client;
    const NAME: &'static str = "shared_event";

    fn from_event(_event: &GameEvent<'_>) -> Self {
        Self
    }
}

#[game_event_handler]
fn event(_event: SharedEvent, _info: GameEventInfo<'_>) {}

#[game_event_handler(SharedEvent, pre)]
fn inspect(event: GameEvent<'_>) {
    let _ = event.get_int("value");
}

#[console_command("shared_register", "Manual macro registration")]
fn player(_player: Option<Client>, _command: &CommandInfo) {
    macro_rules! register_inline {
        ($handler:expr) => {
            register_command!("shared_inline", "Inline", $handler);
        };
    }

    register_command!("shared_alias", "Shared SDK command", info);
    register_inline!(|_, cmd| cmd.reply("OK"));
    register_event!(SharedEvent, event);
    register_event!(SharedEvent, pre, inspect);
    register_user_message!(125, handle);
}

plugin! {
    name: "Shared SDK test",
    version: "1",
    author: "Source2Rust",
    description: "Game-independent plugin declarations",
}

#[test]
fn shared_macros_and_types_do_not_require_a_game_sdk() {
    assert!(Settings::default().enabled);
    assert_eq!(SharedEvent::NAME, "shared_event");
    assert_eq!(size_of::<Client>(), 2 * size_of::<i32>());
}
