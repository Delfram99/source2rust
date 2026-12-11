use crate::{PluginResult, clients, config};
use source2rust_cs2::native_functions::{HookMode, HookResult, NativeFunction, NativeHook, find_vtable};
use source2rust_cs2::prelude::{Action, UserMessage, register_user_message};
use source2rust_cs2::schema::enums::{NET_Messages, SignonState_t};
use source2rust_cs2::{engine, info};
use source2rust_sys::{api, raw};
use std::cell::RefCell;
use std::ffi::c_void;

type Disconnect = NativeFunction<(*mut c_void, i32, *const c_void), ()>;

thread_local! {
    static HOOKS: RefCell<Vec<NativeHook>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn register() -> PluginResult<()> {
    if !engine::is_dedicated_server() {
        return Ok(());
    }

    let sdk = crate::sdk()?;
    let mut hooks = vec![crate::reply::register(sdk.clone())?];

    // SAFETY: both client classes expose the same Disconnect signature at the SDK-provided base-class slot.
    unsafe {
        let module = if cfg!(windows) { "engine2.dll" } else { "libengine2.so" };
        let disconnect = raw::server_side_client_base::disconnect_virtual_index(&sdk)? as usize;
        for (class, tv) in [("CServerSideClient", false), ("CHLTVClient", true)] {
            let table = find_vtable(module, class)
                .map_err(|error| format!("{class} in {module}: {error}"))?
                .cast();
            let closer = Disconnect::from_vtable(table, disconnect)?;
            let session = sdk.clone();
            hooks.push(closer.hook(HookMode::Pre, move |call| {
                let (pointer, reason, _) = call.parameters();
                if let Some(client) = api::ServerSideClientBase::from_raw(&session, pointer.cast())
                    && let Ok(Some(peer)) = peer(&client, tv)
                {
                    clients::disconnected(peer, reason);
                }
                HookResult::Continue
            })?);
        }
    }

    register_user_message!(NET_Messages::net_SignonState, direct, offer);
    HOOKS.replace(hooks);
    Ok(())
}

pub(super) fn stop() {
    HOOKS.take();
}

/// # Safety
/// The client and its server must remain valid for the duration of this game-thread callback.
pub(super) unsafe fn peer(client: &api::ServerSideClientBase<'_>, tv: bool) -> PluginResult<Option<clients::Peer>> {
    // SAFETY: the caller keeps the native client live. Only copied identifiers leave the callback.
    unsafe {
        if client.is_fake_client()? {
            return Ok(None);
        }
        let steam_id = client.client_steam_id()?.as_const().convert_to_uint64()?;
        let tv_server = if tv {
            Some(client.server()?.ok_or("missing SourceTV server")?.udp_port()?)
        } else {
            None
        };
        Ok((steam_id != 0).then_some(clients::Peer { steam_id, tv_server }))
    }
}

fn offer(message: UserMessage<'_>) -> Action {
    let Some(client) = message.direct_recipient() else {
        return Action::Continue;
    };
    if client.is_fake || client.steam_id == 0 || client.connection == 0 {
        return Action::Continue;
    }
    let peer = clients::Peer {
        steam_id: client.steam_id,
        tv_server: client.is_hltv.then_some(client.server_port),
    };
    let change_level = SignonState_t::SIGNONSTATE_CHANGELEVEL.0 as i32;
    if message.get_i32("signon_state") == change_level {
        let addons = message.get_string("addons");
        if let Some((first, multiple)) = change_level_addon(&addons) {
            clients::change_level(peer, client.connection, first.parse().ok());
            if multiple {
                message.set_string("addons", first);
                return Action::Changed;
            }
        }
        return Action::Continue;
    }

    if clients::is_settled(peer, client.connection) {
        return Action::Continue;
    }

    let map = engine::current_map_workshop_id();
    let required = clients::required_addons();
    let Some(id) = clients::select(peer, client.connection, &required, map) else {
        return Action::Continue;
    };

    message.set_string("addons", &id.to_string());
    message.set_i32("signon_state", change_level);
    clients::sent(peer, id, map);
    if config::get().debug.get_bool() {
        info!(
            "Offered Workshop item {id} to {} {}",
            if client.is_hltv { "SourceTV viewer" } else { "player" },
            peer.steam_id
        );
    }
    Action::Changed
}

// CS2 can download only one addon from a changelevel message.
fn change_level_addon(addons: &str) -> Option<(&str, bool)> {
    let mut items = addons.split(',').map(str::trim).filter(|item| !item.is_empty());
    Some((items.next()?, items.next().is_some()))
}

#[cfg(test)]
#[path = "../tests/unit/signon.rs"]
mod tests;
