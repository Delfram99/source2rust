# Multi Addon Manager

A CS2 plugin that mounts Steam Workshop addons on the server and offers them to connecting clients. Based on [Source2ZE's MultiAddonManager](https://github.com/Source2ZE/MultiAddonManager).

It uses [`source2rust-cs2`](https://crates.io/crates/source2rust-cs2) for commands and events, and [`source2rust-sys`](https://crates.io/crates/source2rust-sys) for Workshop downloads, search paths and client connections. The [server package](https://github.com/Delfram99/source2rust/releases) includes the required `sdk-cs2` extension.

## Installation

[Install Source2Rust](../../crates/source2rust-cs2/README.md#1-install-source2rust-on-the-server) and build for the server's platform from the repository root.

```sh
cargo build --locked --release -p multi-addon-manager
```

1. Copy the **required** [multiaddonmanager.gamedata.jsonc](gamedata/multiaddonmanager.gamedata.jsonc) to `game/csgo/addons/source2rust/gamedata/` alongside the existing `gamedata.jsonc`.
2. Copy `target/release/libmulti_addon_manager.so` (Linux) or `target/release/multi_addon_manager.dll` (Windows) to `game/csgo/addons/source2rust/plugins/`.
3. Start the server and run `rs plugins list` in the server console. Check that Multi Addon Manager is listed as `loaded`.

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
