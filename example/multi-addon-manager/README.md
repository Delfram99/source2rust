# Multi Addon Manager

A CS2 plugin that mounts Steam Workshop addons on the server and offers them to connecting clients. Based on [Source2ZE's MultiAddonManager](https://github.com/Source2ZE/MultiAddonManager).

The plugin uses `source2rust-cs2` for commands and events, and `source2rust-sys` with the bundled `sdk-cs2` extension for Workshop access, filesystem search paths and native connection data.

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
