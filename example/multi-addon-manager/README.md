# Multi Addon Manager

A CS2 plugin that mounts Steam Workshop addons on the server and offers them to connecting clients. Based on [Source2ZE's MultiAddonManager](https://github.com/Source2ZE/MultiAddonManager).

It uses [`source2rust-cs2`](https://crates.io/crates/source2rust-cs2) for commands and events, and [`source2rust-sys`](https://crates.io/crates/source2rust-sys) for Workshop downloads, search paths and client connections. The [server package](https://github.com/Delfram99/source2rust/releases) includes the required `sdk-cs2` extension.

## Server console commands

| Command | Action |
| --- | --- |
| `rs_add_addon <id>` | Add a Workshop item to the server list for the next map. |
| `rs_remove_addon <id>` | Remove an item from the server list for the next map. |
| `rs_add_client_addon <id>` | Offer a client-only item to newly connecting players. |
| `rs_remove_client_addon <id>` | Stop offering a client-only item to newly connecting players. |
| `rs_download_addon <id>` | Download or update a Workshop item on the server. |
| `rs_print_searchpaths` | Print the server's filesystem search paths. |

List changes made in the console apply to the current session. To keep them across restarts, edit `addons/source2rust/configs/multiaddonmanager/config.jsonc`. [Config example](configs/multiaddonmanager/config.jsonc.example)

## License

Licensed under [GPL-3.0-only](LICENSE).

- Original [MultiAddonManager](https://github.com/Source2ZE/MultiAddonManager) copyright (C) 2024-2026 xen.
- Rust port copyright (C) 2026 Delfram99.
