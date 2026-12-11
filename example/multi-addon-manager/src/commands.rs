use crate::{
    config::{self, AddonList},
    mounts, workshop,
};
use source2rust_cs2::prelude::*;
use std::num::NonZeroU64;

fn workshop_id(command: &CommandInfo) -> Option<NonZeroU64> {
    let args = command.arguments();
    if args.count() != 1 {
        command.reply(format!("Usage: {} <workshop-id>", args.command()));
        return None;
    }

    args.get_parsed(0).or_else(|| {
        command.reply("Expected a nonzero numeric Workshop ID.");
        None
    })
}

fn edit(command: &CommandInfo, list: AddonList, add: bool) {
    let Some(id) = workshop_id(command) else {
        return;
    };

    let mut ids = list.ids();
    match (add, ids.iter().position(|&item| item == id)) {
        (true, None) => ids.push(id),
        (false, Some(index)) => {
            ids.remove(index);
        }
        (true, Some(_)) => return command.reply("Item is already listed."),
        (false, None) => return command.reply("Item is not listed."),
    }

    let value = list.set_ids(&ids);
    command.reply(format!("Configured Workshop IDs: {value}"));
}

#[console_command("rs_download_addon", "Download or update a Workshop item")]
#[command_helper(who_can_execute = ServerOnly)]
fn download_addon(_player: Option<CCSPlayerController>, command: &CommandInfo) {
    let Some(id) = workshop_id(command) else {
        return;
    };

    match workshop::download(id) {
        Ok(workshop::Request::WaitingForLogin) => command.reply(format!("Queued Workshop item {id} until Steam login.")),
        Ok(workshop::Request::Started) => command.reply(format!("Steam accepted Workshop item {id}. See the server log for the result.")),
        Ok(workshop::Request::AlreadyPending) => command.reply(format!("Already waiting for Workshop item {id}.")),
        Err(error) => command.reply(format!("Cannot download Workshop item {id}: {error}")),
    }
}

#[console_command("rs_print_searchpaths", "Print the server's filesystem search paths")]
#[command_helper(who_can_execute = ServerOnly)]
fn print_paths(_player: Option<CCSPlayerController>, command: &CommandInfo) {
    if let Err(error) = mounts::print_search_paths() {
        command.reply(format!("Cannot print search paths: {error}"));
    }
}

#[console_command("rs_add_addon", "Add a Workshop item to the server list")]
#[command_helper(who_can_execute = ServerOnly)]
fn add_addon(_player: Option<CCSPlayerController>, command: &CommandInfo) {
    edit(command, config::get().server, true);
}

#[console_command("rs_remove_addon", "Remove a Workshop item from the server list")]
#[command_helper(who_can_execute = ServerOnly)]
fn remove_addon(_player: Option<CCSPlayerController>, command: &CommandInfo) {
    edit(command, config::get().server, false);
}

#[console_command("rs_add_client_addon", "Add a Workshop item to the client-only list")]
#[command_helper(who_can_execute = ServerOnly)]
fn add_client_addon(_player: Option<CCSPlayerController>, command: &CommandInfo) {
    edit(command, config::get().client, true);
}

#[console_command("rs_remove_client_addon", "Remove a Workshop item from the client-only list")]
#[command_helper(who_can_execute = ServerOnly)]
fn remove_client_addon(_player: Option<CCSPlayerController>, command: &CommandInfo) {
    edit(command, config::get().client, false);
}
