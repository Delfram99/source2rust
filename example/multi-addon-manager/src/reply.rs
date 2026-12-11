use crate::{PluginResult, clients, signon};
use source2rust_cs2::gamedata::GameData;
use source2rust_cs2::native_functions::{HookMode, HookResult, NativeFunction, NativeHook};
use source2rust_cs2::warn;
use source2rust_sys::{Owned, Sdk, api, types};
use std::ffi::{CStr, CString};

type Arguments = (*mut types::CNetworkGameServerBase, *mut types::CServerSideClientBase);
type ReplyConnection = NativeFunction<Arguments, ()>;

struct RestoreAddons<'sdk> {
    field: api::UtlString<'sdk>,
    saved: Owned<'sdk, types::CUtlString>,
}

impl Drop for RestoreAddons<'_> {
    fn drop(&mut self) {
        // SAFETY: this guard is dropped inside the reply hook while the server field and saved string are live.
        if let Err(error) = unsafe { self.field.swap(&mut self.saved) } {
            warn!("Cannot restore the server addon list: {error}");
        }
    }
}

pub(super) fn register(sdk: Sdk) -> PluginResult<NativeHook> {
    let data = GameData::load("multiaddonmanager.gamedata.jsonc");
    let address = data.resolve_signature("CNetworkGameServerBase::ReplyConnection");

    // SAFETY: the platform signature identifies the server method with the Arguments ABI above.
    unsafe {
        let reply = ReplyConnection::from_address(address)?;
        let original = reply.clone();
        Ok(
            reply.hook(HookMode::Pre, move |call| match send(&sdk, &original, call.parameters()) {
                Ok(result) => result,
                Err(error) => {
                    warn!("Cannot prepare a Workshop connection reply: {error}");
                    HookResult::Continue
                }
            })?,
        )
    }
}

/// # Safety
/// The pointers must come from the current ReplyConnection call on the game thread.
unsafe fn send(sdk: &Sdk, original: &ReplyConnection, args: Arguments) -> PluginResult<HookResult> {
    // SAFETY: all native views are used within that call. The borrowed string is read before the field is swapped.
    unsafe {
        let server = api::NetworkGameServerBase::from_raw(sdk, args.0).ok_or("missing server")?;
        let client = api::ServerSideClientBase::from_raw(sdk, args.1).ok_or("missing client")?;
        let Some(peer) = signon::peer(&client, server.is_hltv()?)? else {
            return Ok(HookResult::Continue);
        };
        let Some(channel) = client.net_channel()? else {
            return Ok(HookResult::Continue);
        };
        let connection = channel.steam_net_connection()?;
        if connection == 0 {
            return Ok(HookResult::Continue);
        }

        let field = server.addon_name_mut()?;
        let native = CStr::from_ptr(field.as_const().get()?).to_str()?;
        let required = clients::required_addons();
        if native.is_empty() && required.is_empty() {
            return Ok(HookResult::Continue);
        }

        let (addons, first) = clients::reply_addons(peer, connection, native, &required);
        if addons == native {
            return Ok(HookResult::Continue);
        }

        let text = CString::new(addons)?;
        let mut saved = api::UtlString::new_with_const_c_char(sdk, text.as_ptr())?;
        field.swap(&mut saved)?;
        let restore = RestoreAddons { field, saved };
        original.invoke_original(args)?;
        drop(restore);

        if let Some(first) = first {
            clients::replied(peer, connection, first);
        }
        Ok(HookResult::Handled)
    }
}
