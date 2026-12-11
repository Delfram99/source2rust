use source2rust_cs2::prelude::*;

plugin! {
    name: "Schema Example",
    version: env!("CARGO_PKG_VERSION"),
    author: env!("CARGO_PKG_AUTHORS"),
    description: env!("CARGO_PKG_DESCRIPTION"),
}

#[game_event_handler]
fn on_player_connect_full(event: PlayerConnectFullEvent) {
    if let Some(player) = event.userid {
        console::print_to_chat(&player, "{green}Welcome to the server!{default}");
    }
}

#[console_command("rs_sethealth", "Set your current health")]
fn set_health(player: CCSPlayerController, command: &CommandInfo) {
    let args = command.arguments();
    if args.count() != 1 {
        return command.reply("Usage: !sethealth <hp>");
    }

    let Some(health) = args.get_i32(0).filter(|&hp| hp > 0) else {
        return command.reply("Enter a positive whole number of HP.");
    };

    let pawn = player.player_pawn();
    if !player.pawn_is_alive() || !pawn.is_valid() {
        return command.reply("Spawn before using this command.");
    }

    pawn.set_health(health);
    command.reply(format!("Health set to {health} HP."));
}
