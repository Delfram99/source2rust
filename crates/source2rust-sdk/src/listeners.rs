//! Engine listener reference: **36 listeners**, with typed handlers and callback semantics.
//!
//! Listener names are identifiers accepted by [`crate::listener`] and [`crate::register_listener`],
//! not structs to instantiate. Use the catalog links to jump to a handler's signature,
//! arguments and example. These callbacks are separate from named game events in [`crate::events`].
//!
//! # Listener catalog
//!
//! **Map and server lifecycle**
//!
//! | Listener | When to use it |
//! | --- | --- |
//! | [`OnMapStart`](#onmapstart) | Map startup completed. |
//! | [`OnLevelInit`](#onlevelinit) | Metamod initialized a level with map-transition metadata. |
//! | [`OnLoadEventsFromFile`](#onloadeventsfromfile) | The engine processed a game-event definition file. |
//! | [`OnMapEnd`](#onmapend) | The initialized map is ending. |
//! | [`OnServerStartup`](#onserverstartup) | The engine server startup callback completed. |
//! | [`OnServerSpawn`](#onserverspawn) | The engine successfully spawned a server. |
//! | [`OnServerActivate`](#onserveractivate) | The engine successfully activated a server. |
//! | [`OnAllPluginsLoaded`](#onallpluginsloaded) | Metamod reports that plugins have loaded. |
//! | [`OnHostNameChanged`](#onhostnamechanged) | The engine hostname-change callback completed. |
//! | [`OnSteamAPIActivated`](#onsteamapiactivated) | The server Steam API activation callback completed. |
//! | [`OnSteamAPIDeactivated`](#onsteamapideactivated) | The server Steam API deactivation callback completed. |
//! | [`OnPreFatalShutdown`](#onprefatalshutdown) | The engine fatal-shutdown notification was received. |
//! | [`OnServerHibernationUpdate`](#onserverhibernationupdate) | The engine reported its hibernation state. |
//!
//! **Logging**
//!
//! | Listener | When to use it |
//! | --- | --- |
//! | [`OnLogAction`](#onlogaction) | Observe or redirect an explicitly logged action. |
//! | [`OnGameLog`](#ongamelog) | Filter a line sent to the game log. |
//!
//! **Frame callbacks**
//!
//! | Listener | When to use it |
//! | --- | --- |
//! | [`OnGameFrame`](#ongameframe) | The engine game-frame callback completed. |
//! | [`OnPreWorldUpdate`](#onpreworldupdate) | The engine pre-world-update callback completed. |
//! | [`OnUpdateWhenNotInGame`](#onupdatewhennotingame) | The engine updated outside an active game. |
//!
//! **Client connections**
//!
//! | Listener | When to use it |
//! | --- | --- |
//! | [`OnClientConnect`](#onclientconnect) | Accept or reject a connection attempt. |
//! | [`OnClientConnectPost`](#onclientconnectpost) | Observe the connection decision. |
//! | [`OnClientConnected`](#onclientconnected) | The engine connected a client. |
//! | [`OnClientPutInServer`](#onclientputinserver) | The engine put a client in the server. |
//! | [`OnClientActive`](#onclientactive) | A client became active. |
//! | [`OnClientFullyConnect`](#onclientfullyconnect) | The engine reported a fully connected client. |
//! | [`OnClientAuthenticated`](#onclientauthenticated) | The engine verified the client Steam identity. |
//! | [`OnClientSettingsChanged`](#onclientsettingschanged) | The engine processed changed client settings. |
//! | [`OnClientDisconnect`](#onclientdisconnect) | A client is about to disconnect. |
//! | [`OnClientDisconnectPost`](#onclientdisconnectpost) | The engine finished disconnecting a client. |
//! | [`OnClientVoice`](#onclientvoice) | The engine reported client voice activity. |
//! | [`OnClientSvcUserMessage`](#onclientsvcusermessage) | A client sent a user message to the game server. |
//!
//! **Entities and resources**
//!
//! | Listener | When to use it |
//! | --- | --- |
//! | [`OnEntityCreated`](#onentitycreated) | An entity was created. |
//! | [`OnEntitySpawned`](#onentityspawned) | An entity was spawned. |
//! | [`OnEntityDeleted`](#onentitydeleted) | The entity system reported deletion. |
//! | [`OnBuildGameSessionManifest`](#onbuildgamesessionmanifest) | Add resources to the session manifest. |
//! | [`OnCheckTransmit`](#onchecktransmit) | Inspect or edit an outgoing entity transmission set. |
//!
//! **Admin cache**
//!
//! | Listener | When to use it |
//! | --- | --- |
//! | [`OnRebuildAdminCache`](#onrebuildadmincache) | Repopulate a cleared admin cache section. |
//!
//! # Registration and lifetime
//!
//! Import `source2rust_sdk::prelude::*` and place an attributed function at module scope.
//! The `plugin!` entry point registers `#[listener(...)]` handlers when the plugin loads
//! and removes them on unload. Every example below is a complete handler to place in a plugin;
//! the attribute takes only the listener name, not a Pre/Post mode.
//!
//! For conditional registration or a priority, use `register_listener!` instead:
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! fn map_started(map_name: &str) {
//!     info!("Map started: {map_name}");
//! }
//!
//! fn enable_listener() -> listeners::ListenerHandle {
//!     register_listener!(OnMapStart, map_started, 10)
//! }
//!
//! fn disable_listener(handle: listeners::ListenerHandle) {
//!     handle.unregister();
//! }
//! ```
//!
//! Higher priorities run first; equal priorities retain registration order. Attribute handlers
//! use priority `0`. Do not register the same handler through both mechanisms. Dropping a
//! [`ListenerHandle`] does **not** unregister it; call [`ListenerHandle::unregister`] for early removal.
//! Register and unregister on the game thread while the plugin is active. A callback already
//! collected for a dispatch may still run after unregistration.
//!
//! Callbacks run on the game thread. Strings, payload references, [`ResourceManifest`] and
//! [`TransmitInfo`] are borrowed only for the callback. Copy needed values before scheduling
//! work; entity handles must be resolved again when that work runs. `Option<Client>` can be
//! `None` when the controller cannot be resolved, especially around connection changes.
//! No listener notification is replayed merely because a plugin registers late.
//!
//! The macro catches unwinding Rust panics at the FFI boundary and logs them. A panicking
//! `OnClientConnect` handler returns `false`; action handlers fall back to `Action::Continue`.
//! Earlier mutations are not rolled back. This does not recover from process aborts or native faults.
//!
//! Game SDKs add typed entity and gameplay listeners. Their client arguments use the game's
//! controller type instead of `Client`; consult that SDK's listener catalog.
//!
//! # Map and server lifecycle
//!
//! ## OnMapStart
//!
//! Runs after the engine startup callback, immediately after [OnServerStartup](#onserverstartup). The core has reset map timers and rebuilt the admin cache. This is a map lifecycle notification; use [OnBuildGameSessionManifest](#onbuildgamesessionmanifest) to add resources while the manifest is available.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `map_name` | `&str` | The engine map name for this server session. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnMapStart)]
//! fn on_listener(map_name: &str) {
//!     info!("Map started: {map_name}");
//! }
//! ```
//!
//! ## OnLevelInit
//!
//! Receives Metamod's level initialization notification. Use [OnMapStart](#onmapstart) for server startup.
//! The CS2 provider supplies the map name, previous level, landmark and load-game flag.
//! It currently passes an empty entity string and `false` for background. Optional names can be empty.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnLevelInit)]
//! fn level_init(map: &str, _entities: &str, previous: &str, _landmark: &str, _load_game: bool, _background: bool) {
//!     info!("Level transition: {previous} -> {map}");
//! }
//! ```
//!
//! ## OnLoadEventsFromFile
//!
//! Observes completed calls to `IGameEventManager2::LoadEventsFromFile`, including calls made by plugins.
//! The arguments identify the requested file and whether the engine searched all mounted paths.
//! On a cold start, the core delivers the initial file notifications in order after the plugins' `on_load` callbacks
//! and before `OnAllPluginsLoaded`. Later loads notify registered listeners immediately.
//! Loading the same file inside this callback re-enters it.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnLoadEventsFromFile)]
//! fn events_loaded(filename: &str, _search_all: bool) {
//!     info!("Processed {filename}");
//! }
//! ```
//!
//! ## OnMapEnd
//!
//! Runs once from level shutdown for an initialized map, before the framework performs its map-end cleanup. Clear map-scoped plugin state here; this is not a substitute for plugin unload cleanup.
//!
//! No arguments.
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnMapEnd)]
//! fn on_listener() {
//!     info!("The initialized map is ending.");
//! }
//! ```
//!
//! ## OnServerStartup
//!
//! Observes the completed engine `StartupServer` callback with the session map name. [OnMapStart](#onmapstart) follows immediately. Usually register one of these for map initialization, not both for the same work.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `map_name` | `&str` | The engine map name for this server session. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnServerStartup)]
//! fn on_listener(map_name: &str) {
//!     info!("Server startup: {map_name}");
//! }
//! ```
//!
//! ## OnServerSpawn
//!
//! Runs after `SpawnServer` only when the engine returns success. It does not report individual player spawns.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `map_name` | `&str` | The engine map name for this server session. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnServerSpawn)]
//! fn on_listener(map_name: &str) {
//!     info!("Server spawned: {map_name}");
//! }
//! ```
//!
//! ## OnServerActivate
//!
//! Runs after `ActivateServer` only when the engine returns success.
//!
//! No arguments.
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnServerActivate)]
//! fn on_listener() {
//!     info!("The engine successfully activated a server.");
//! }
//! ```
//!
//! ## OnAllPluginsLoaded
//!
//! Runs once after the initial Rust plugins have loaded and the core has delivered any startup event file notifications.
//! Loading or reloading an individual plugin does not repeat this notification.
//! On a cold start, the first admin cache rebuild happens later. Read initial
//! permissions in [`OnMapStart`](#onmapstart) once providers have populated the cache.
//!
//! No arguments.
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnAllPluginsLoaded)]
//! fn on_listener() {
//!     info!("Metamod reports that plugins have loaded.");
//! }
//! ```
//!
//! ## OnHostNameChanged
//!
//! Observes the hostname supplied by the engine after its change callback.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `hostname` | `&str` | The new server hostname. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnHostNameChanged)]
//! fn on_listener(hostname: &str) {
//!     info!("Hostname: {hostname}");
//! }
//! ```
//!
//! ## OnSteamAPIActivated
//!
//! Reports server-side Steam API activation. This does not authenticate an individual player; use [OnClientAuthenticated](#onclientauthenticated) for that.
//!
//! No arguments.
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnSteamAPIActivated)]
//! fn on_listener() {
//!     info!("The server Steam API activation callback completed.");
//! }
//! ```
//!
//! ## OnSteamAPIDeactivated
//!
//! Reports server-side Steam API deactivation.
//!
//! No arguments.
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnSteamAPIDeactivated)]
//! fn on_listener() {
//!     info!("The server Steam API deactivation callback completed.");
//! }
//! ```
//!
//! ## OnPreFatalShutdown
//!
//! Observes the engine `PreFatalShutdown` callback. Keep work minimal and do not rely on a later timer or frame running. This is not a guaranteed callback for every process crash.
//!
//! No arguments.
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnPreFatalShutdown)]
//! fn on_listener() {
//!     info!("The engine fatal-shutdown notification was received.");
//! }
//! ```
//!
//! ## OnServerHibernationUpdate
//!
//! Runs after the engine hibernation-update callback. Use the supplied state to pause plugin work that requires an active server.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `hibernating` | `bool` | `true` when the server is entering or reporting hibernation; `false` when active. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnServerHibernationUpdate)]
//! fn on_listener(hibernating: bool) {
//!     info!("Server hibernating: {hibernating}");
//! }
//! ```
//!
//! # Logging
//!
//! Both hooks run on the game thread. Return `Action::Continue` to allow the original write.
//! `Handled` suppresses the write while later listeners can still observe it. `Stop` also skips
//! later listeners. The message is read-only, so `Changed` has the same effect as `Continue`.
//!
//! ## OnLogAction
//!
//! Receives calls to [`crate::logging::log_action`], including when journal writes are disabled.
//! `source` identifies this load of the calling plugin. `plugin` is its path relative to
//! `plugins/`, with forward slashes and the library extension. Core actions use `0` and `""`.
//! Player indices start at 1 (CS2 slot + 1). A server action uses client `0`.
//! A client or target that does not apply is `-1`.
//!
//! To redirect an action, write to a named file and return `Handled` on success.
//! Calling `log_action` here dispatches a new action to the listeners.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnLogAction)]
//! fn audit_server(_source: usize, _plugin: &str, client: i32, _target: i32, message: &str) -> Action {
//!     if client == 0 && logging::log_to_file_ex("server-actions.log", message).is_ok() {
//!         return Action::Handled;
//!     }
//!     Action::Continue
//! }
//! ```
//!
//! ## OnGameLog
//!
//! Receives the original text sent to the engine's game log, including any trailing newline.
//! Ordinary console output uses a separate destination. Game-log writes made during this
//! callback bypass the hook, so a replacement line can be written once.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnGameLog)]
//! fn filter_heartbeat(message: &str) -> Action {
//!     if message.trim_end() == "plugin heartbeat" {
//!         return Action::Handled;
//!     }
//!     Action::Continue
//! }
//! ```
//!
//! # Frame callbacks
//!
//! ## OnGameFrame
//!
//! Runs after the engine `GameFrame` call and the framework's client, timer and next-frame processing. Keep this frequent callback small; avoid file I/O and per-frame logging.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `simulating` | `bool` | Whether the engine is simulating gameplay for this call. |
//! | `first_tick` | `bool` | The engine first-tick marker for the current frame. |
//! | `last_tick` | `bool` | The engine last-tick marker for the current frame. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnGameFrame)]
//! fn on_listener(simulating: bool, first_tick: bool, last_tick: bool) {
//!     if simulating && first_tick {
//!         // Update plugin state once at the start of a simulated frame.
//!     }
//!     if last_tick {
//!         // Finish any frame-local bookkeeping.
//!     }
//! }
//! ```
//!
//! ## OnPreWorldUpdate
//!
//! Observes the `PreWorldUpdate` phase. The native hook runs after that engine callback and after the framework drains its next-world-update tasks, rather than before the engine callback itself.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `simulating` | `bool` | Whether gameplay is being simulated. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnPreWorldUpdate)]
//! fn on_listener(simulating: bool) {
//!     if simulating {
//!         // Update lightweight state needed for the world-update phase.
//!     }
//! }
//! ```
//!
//! ## OnUpdateWhenNotInGame
//!
//! Runs after `UpdateWhenNotInGame`. Do not assume a map, player pawn or game entity is available.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `frame_time` | `f32` | The engine frame duration in seconds. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnUpdateWhenNotInGame)]
//! fn on_listener(frame_time: f32) {
//!     if frame_time.is_finite() && frame_time > 0.0 {
//!         // Advance plugin bookkeeping that does not require a running map.
//!     }
//! }
//! ```
//!
//! # Client connections
//!
//! ## OnClientConnect
//!
//! Runs before the engine connection check, before a controller is guaranteed to exist. The first handler returning `false` rejects the attempt and stops later connect handlers. `true` only lets the remaining handlers and engine continue; it does not guarantee acceptance. The supplied Steam ID is not proof of authentication.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `slot` | `i32` | The zero-based client slot, not a user ID or entity handle. It may be reused after disconnection. |
//! | `name` | `&str` | The name supplied for this connection. |
//! | `steam_id` | `u64` | The XUID supplied by the engine for this attempt, before authentication. |
//! | `network_id` | `&str` | The engine-provided network identity string for this connection. |
//!
//! **Returns:** `bool`.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnClientConnect)]
//! fn on_listener(slot: i32, name: &str, steam_id: u64, network_id: &str) -> bool {
//!     info!("Connection attempt in slot {slot}: {name}");
//!     let _ = (steam_id, network_id);
//!     true
//! }
//! ```
//!
//! ## OnClientConnectPost
//!
//! Runs after the engine connection check or a hook rejection. It cannot change the result. Acceptance does not mean the player is authenticated or fully in game.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `slot` | `i32` | The zero-based client slot, not a user ID or entity handle. It may be reused after disconnection. |
//! | `accepted` | `bool` | The final connection-check result visible to this post hook. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnClientConnectPost)]
//! fn on_listener(slot: i32, accepted: bool) {
//!     info!("Slot {slot}: connection accepted = {accepted}");
//! }
//! ```
//!
//! ## OnClientConnected
//!
//! Runs after the engine `OnClientConnected` callback and framework connection-state initialization. Steam authentication may still be pending.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<Client>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnClientConnected)]
//! fn on_listener(player: Option<Client>) {
//!     if let Some(player) = player {
//!         info!("OnClientConnected: slot {}", player.slot());
//!     }
//! }
//! ```
//!
//! ## OnClientPutInServer
//!
//! Runs after `ClientPutInServer`; the framework has marked the client as in game. This is not a promise that an alive pawn exists.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<Client>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnClientPutInServer)]
//! fn on_listener(player: Option<Client>) {
//!     if let Some(player) = player {
//!         info!("OnClientPutInServer: slot {}", player.slot());
//!     }
//! }
//! ```
//!
//! ## OnClientActive
//!
//! Runs after the engine `ClientActive` callback.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<Client>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//! | `load_game` | `bool` | The engine flag indicating activation while loading a saved game. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnClientActive)]
//! fn on_listener(player: Option<Client>, load_game: bool) {
//!     if let Some(player) = player {
//!         info!("Slot {} active (load game: {load_game})", player.slot());
//!     }
//! }
//! ```
//!
//! ## OnClientFullyConnect
//!
//! Runs after `ISource2GameClients::ClientFullyConnect`. Use this listener when the engine reports that a client has fully connected.
//! The client's language query may still be pending. Use [OnClientAuthenticated](#onclientauthenticated) for verified Steam identity.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<Client>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnClientFullyConnect)]
//! fn on_listener(player: Option<Client>) {
//!     if let Some(player) = player {
//!         info!("OnClientFullyConnect: slot {}", player.slot());
//!     }
//! }
//! ```
//!
//! ## OnClientAuthenticated
//!
//! Detected during game-frame processing once Steam authentication succeeds for a pending human client. The framework updates admin authentication before dispatch. Fake clients do not receive this notification.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<Client>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//! | `steam_id` | `u64` | The authenticated SteamID64 returned by the engine. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnClientAuthenticated)]
//! fn on_listener(player: Option<Client>, steam_id: u64) {
//!     if let Some(player) = player {
//!         info!("Authenticated slot {} as {steam_id}", player.slot());
//!     }
//! }
//! ```
//!
//! ## OnClientSettingsChanged
//!
//! Runs after `ClientSettingsChanged`. No list of changed keys is supplied; read only the settings your plugin needs.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<Client>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnClientSettingsChanged)]
//! fn on_listener(player: Option<Client>) {
//!     if let Some(player) = player {
//!         info!("OnClientSettingsChanged: slot {}", player.slot());
//!     }
//! }
//! ```
//!
//! ## OnClientDisconnect
//!
//! Runs before the engine disconnect callback and before framework client/admin/voice cleanup. The player argument can still be `None`; use [OnClientDisconnectPost](#onclientdisconnectpost) if you need the original slot even when no controller can be resolved.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<Client>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//! | `reason` | `i32` | The raw engine `ENetworkDisconnectionReason` code, not a plugin-defined reason string. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnClientDisconnect)]
//! fn on_listener(player: Option<Client>, reason: i32) {
//!     if let Some(player) = player {
//!         info!("Slot {} disconnecting (reason {reason})", player.slot());
//!     }
//! }
//! ```
//!
//! ## OnClientDisconnectPost
//!
//! Runs after the engine disconnect callback. The controller may already be gone. Remove slot-keyed plugin state here without treating this slot as a live player.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `slot` | `i32` | The zero-based client slot, not a user ID or entity handle. It may be reused after disconnection. |
//! | `reason` | `i32` | The raw engine `ENetworkDisconnectionReason` code, not a plugin-defined reason string. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnClientDisconnectPost)]
//! fn on_listener(slot: i32, reason: i32) {
//!     info!("Slot {slot} disconnected (reason {reason})");
//! }
//! ```
//!
//! ## OnClientSvcUserMessage
//!
//! Runs before the game handles `ISource2GameClients::ClientSvcUserMessage`. The slot identifies the sender.
//! The payload contains the serialized bytes for this message type and is borrowed only during the callback.
//! The listener observes the message and has no return value.
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnClientSvcUserMessage)]
//! fn client_message(slot: i32, message_type: i32, payload: &[u8]) {
//!     info!("Slot {slot} sent message {message_type} ({} bytes)", payload.len());
//! }
//! ```
//!
//! ## OnClientVoice
//!
//! Runs after the engine voice callback. It is a notification, not an audio packet or a mutable routing decision. It does not mean every other client heard the speaker.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<Client>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnClientVoice)]
//! fn on_listener(player: Option<Client>) {
//!     if let Some(player) = player {
//!         let speaker_slot = player.slot();
//!         // Update voice-activity state without logging every packet.
//!         let _ = speaker_slot;
//!     }
//! }
//! ```
//!
//! # Entities and resources
//!
//! ## OnEntityCreated
//!
//! Receives the engine entity-system creation notification. Properties and spawn state may not be initialized yet.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `entity_handle` | `i32` | The full entity handle including its serial number, not a plain entity index. |
//! | `class_name` | `&str` | The engine classname, such as `prop_dynamic`. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnEntityCreated)]
//! fn on_listener(entity_handle: i32, class_name: &str) {
//!     if class_name == "prop_dynamic" {
//!         info!("OnEntityCreated: handle {entity_handle}");
//!     }
//! }
//! ```
//!
//! ## OnEntitySpawned
//!
//! Receives the engine entity-system spawn notification. This applies to entities generally, not only players.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `entity_handle` | `i32` | The full entity handle including its serial number, not a plain entity index. |
//! | `class_name` | `&str` | The engine classname, such as `prop_dynamic`. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnEntitySpawned)]
//! fn on_listener(entity_handle: i32, class_name: &str) {
//!     if class_name == "prop_dynamic" {
//!         info!("OnEntitySpawned: handle {entity_handle}");
//!     }
//! }
//! ```
//!
//! ## OnEntityDeleted
//!
//! Use this to remove entity-keyed plugin state. Do not assume the entity can still be resolved, or keep a wrapper for later use.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `entity_handle` | `i32` | The full entity handle including its serial number, not a plain entity index. |
//! | `class_name` | `&str` | The engine classname, such as `prop_dynamic`. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnEntityDeleted)]
//! fn on_listener(entity_handle: i32, class_name: &str) {
//!     if class_name == "prop_dynamic" {
//!         info!("OnEntityDeleted: handle {entity_handle}");
//!     }
//! }
//! ```
//!
//! ## OnBuildGameSessionManifest
//!
//! Runs while the engine builds its resource manifest, before the hooked game-system callback. Previously registered framework resources have already been added. [ResourceManifest::add_resource] adds paths immediately; it does not distribute asset files.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `manifest` | `listeners::ResourceManifest<'_>` | A manifest borrowed for this callback only; do not retain it. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnBuildGameSessionManifest)]
//! fn on_listener(manifest: listeners::ResourceManifest<'_>) {
//!     manifest.add_resource("models/my_plugin/marker.vmdl");
//! }
//! ```
//!
//! ## OnCheckTransmit
//!
//! Runs after the engine transmission check, once for each recipient in the batch. Changes apply only to this update. Each [TransmitInfo] operation edits only its named set; missing sets, such as HLTV data for an ordinary client, return `false` or ignore writes. Pass full entity handles to transmission methods, not slots or entity indices.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<Client>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//! | `info` | `listeners::TransmitInfo<'_>` | The recipient's borrowed transmission sets; valid only during this callback. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnCheckTransmit)]
//! fn on_listener(player: Option<Client>, info: listeners::TransmitInfo<'_>) {
//!     if let Some(player) = player {
//!         let full_update = info.is_full_update();
//!         let recipient = player.slot();
//!         // Apply recipient-specific visibility here for each update.
//!         // To hide a known entity, use a mutable info binding and info.clear_entity(full_handle).
//!         let _ = (recipient, full_update);
//!     }
//! }
//! ```
//!
//! # Admin cache
//!
//! ## OnRebuildAdminCache
//!
//! The core rebuilds the shared cache before `OnMapStart` on each map. If the core
//! loads on an active map, it rebuilds the cache after activating the plugins.
//! Loading, unloading or reloading a single plugin leaves the cache intact.
//!
//! A full rebuild requests `Overrides`, `Groups`, then `Admins` synchronously.
//! Use [crate::admin] to populate only the requested section. Rebuilding `Groups`
//! also clears and rebuilds `Admins`, so create admin records during the `Admins`
//! phase. Do not request another rebuild from this callback.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `part` | `admin::AdminCachePart` | The cache section to repopulate: `Overrides`, `Groups` or `Admins`. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_sdk::prelude::*;
//!
//! #[listener(OnRebuildAdminCache)]
//! fn on_listener(part: admin::AdminCachePart) {
//!     match part {
//!         admin::AdminCachePart::Overrides => { /* Restore cached command overrides. */ }
//!         admin::AdminCachePart::Groups => { /* Restore groups and their permissions. */ }
//!         admin::AdminCachePart::Admins => { /* Restore admins and their group membership. */ }
//!     }
//! }
//! ```

pub use source2rust_host::events::listeners::{ListenerHandle, ResourceManifest};
pub use source2rust_host::transmit::TransmitInfo;
#[doc(hidden)]
pub type Player = crate::players::Client;
