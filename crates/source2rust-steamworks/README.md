# Source2Rust Steamworks

Call [`Steamworks::connect()`] once on the game thread and keep the handle in
plugin state. It loads the bundled `sdk-cs2` extension on demand. CS2 owns the
Steam session and dispatches its callbacks.

- [`Steamworks::game_server()`] provides the server's Steam sign-in status and notifications.
- [`Steamworks::workshop()`] provides item downloads, progress, installation details and completion notifications.

```no_run
use source2rust_steamworks::{Steamworks, Subscription};
use std::num::NonZeroU64;

fn download(steam: &Steamworks, item: NonZeroU64) -> Result<Subscription, Box<dyn std::error::Error>> {
    let workshop = steam.workshop();
    let subscription = workshop.on_download(move |event| {
        if event.app_id == 730 && event.file_id == item.get() && event.succeeded() {
            // The installed files can now be opened.
        }
    })?;
    if !workshop.download(item)? {
        return Err("Steam declined the request".into());
    }
    Ok(subscription)
}
```

The returned [`Subscription`] owns the registration and can outlive the
Steamworks handle. Keep it until completion. Dropping it unsubscribes.
Steam broadcasts completions for other callers too, so match both IDs.

After Steam API activation, subscribe with [`GameServer::on_logged_on`] and
then check [`GameServer::logged_on`] to cover a late plugin load. Drop the
subscriptions on deactivation and register again when the next session starts.
