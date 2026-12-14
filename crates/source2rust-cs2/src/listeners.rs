//! Engine listener reference: **52 listeners**, with typed handlers and callback semantics.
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
//! | [`OnEntityParentChanged`](#onentityparentchanged) | The entity system reported a parent change. |
//! | [`OnEntityStartTouch`](#onentitystarttouch) | An entity starts touching another entity. |
//! | [`OnEntityTouch`](#onentitytouch) | The engine processes an entity's touch callback. |
//! | [`OnEntityEndTouch`](#onentityendtouch) | An entity ends touching another entity. |
//!
//! **CS2 gameplay**
//!
//! | Listener | When to use it |
//! | --- | --- |
//! | [`OnRoundTerminated`](#onroundterminated) | The engine round-termination method completed. |
//! | [`OnPostThink`](#onpostthink) | A player pawn completed its PostThink method. |
//! | [`OnEntityTakeDamagePre`](#onentitytakedamagepre) | Inspect, change or block damage before processing. |
//! | [`OnEntityTakeDamagePost`](#onentitytakedamagepost) | Observe the result of engine damage processing. |
//! | [`OnPlayerTakeDamagePre`](#onplayertakedamagepre) | Inspect, change or block damage before processing. |
//! | [`OnPlayerTakeDamagePost`](#onplayertakedamagepost) | Observe the result of engine damage processing. |
//! | [`OnCanAcquire`](#oncanacquire) | Override the engine item-acquisition result. |
//! | [`OnEntityOutputPre`](#onentityoutputpre) | Observe or block an entity output. |
//! | [`OnEntityOutputPost`](#onentityoutputpost) | Observe an output after engine dispatch. |
//! | [`OnPlayerButtonsChanged`](#onplayerbuttonschanged) | A sampled player button state changed. |
//! | [`OnProcessUsercmds`](#onprocessusercmds) | Inspect or edit each incoming base user command. |
//! | [`OnCustomHudClicked`](#oncustomhudclicked) | A client sent a custom HUD button click. |
//!
//! **Admin cache**
//!
//! | Listener | When to use it |
//! | --- | --- |
//! | [`OnRebuildAdminCache`](#onrebuildadmincache) | Repopulate a cleared admin cache section. |
//!
//! # Registration and lifetime
//!
//! Import `source2rust_cs2::prelude::*` and place an attributed function at module scope.
//! The `plugin!` entry point registers `#[listener(...)]` handlers when the plugin loads
//! and removes them on unload. Every example below is a complete handler to place in a plugin;
//! the attribute takes only the listener name, not a Pre/Post mode.
//!
//! For conditional registration or a priority, use `register_listener!` instead:
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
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
//! work; entity handles must be resolved again when that work runs. `Option<CCSPlayerController>` can be
//! `None` when the controller cannot be resolved, especially around connection changes.
//! No listener notification is replayed merely because a plugin registers late.
//!
//! The macro catches unwinding Rust panics at the FFI boundary and logs them. A panicking
//! `OnClientConnect` handler returns `false`; action handlers fall back to `Action::Continue`.
//! Earlier mutations are not rolled back. This does not recover from process aborts or native faults.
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! | `player` | `Option<CCSPlayerController>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnClientConnected)]
//! fn on_listener(player: Option<CCSPlayerController>) {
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
//! | `player` | `Option<CCSPlayerController>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnClientPutInServer)]
//! fn on_listener(player: Option<CCSPlayerController>) {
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
//! | `player` | `Option<CCSPlayerController>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//! | `load_game` | `bool` | The engine flag indicating activation while loading a saved game. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnClientActive)]
//! fn on_listener(player: Option<CCSPlayerController>, load_game: bool) {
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
//! To subscribe to the CS2 game event `player_connect_full`, use [`PlayerConnectFullEvent`](crate::events::PlayerConnectFullEvent).
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<CCSPlayerController>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnClientFullyConnect)]
//! fn on_listener(player: Option<CCSPlayerController>) {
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
//! | `player` | `Option<CCSPlayerController>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//! | `steam_id` | `u64` | The authenticated SteamID64 returned by the engine. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnClientAuthenticated)]
//! fn on_listener(player: Option<CCSPlayerController>, steam_id: u64) {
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
//! | `player` | `Option<CCSPlayerController>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnClientSettingsChanged)]
//! fn on_listener(player: Option<CCSPlayerController>) {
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
//! | `player` | `Option<CCSPlayerController>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//! | `reason` | `i32` | The raw engine `ENetworkDisconnectionReason` code, not a plugin-defined reason string. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnClientDisconnect)]
//! fn on_listener(player: Option<CCSPlayerController>, reason: i32) {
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
//! use source2rust_cs2::prelude::*;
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
//! The listener observes the message and has no return value. Use [OnCustomHudClicked](#oncustomhudclicked) for decoded HUD clicks.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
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
//! | `player` | `Option<CCSPlayerController>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnClientVoice)]
//! fn on_listener(player: Option<CCSPlayerController>) {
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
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
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnBuildGameSessionManifest)]
//! fn on_listener(manifest: listeners::ResourceManifest<'_>) {
//!     manifest.add_resource("agents/models/ctm_sas/ctm_sas.vmdl");
//! }
//! ```
//!
//! ## OnCheckTransmit
//!
//! Runs after the engine transmission check, once for each recipient in the batch. Changes apply only to this update. Each [TransmitInfo] operation edits only its named set; missing sets, such as HLTV data for an ordinary client, return `false` or ignore writes. Pass full entity handles to transmission methods, not slots or entity indices.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<CCSPlayerController>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//! | `info` | `listeners::TransmitInfo<'_>` | The recipient's borrowed transmission sets; valid only during this callback. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnCheckTransmit)]
//! fn on_listener(player: Option<CCSPlayerController>, info: listeners::TransmitInfo<'_>) {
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
//! ## OnEntityParentChanged
//!
//! The new parent may be absent when an entity is detached. These are entity wrappers, not player controllers.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `entity` | `Option<wrappers::CBaseEntity>` | The affected entity, if its full handle resolves to a base entity. |
//! | `parent` | `Option<wrappers::CBaseEntity>` | The new parent, or `None` when detached or not resolvable. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnEntityParentChanged)]
//! fn on_listener(
//!     entity: Option<wrappers::CBaseEntity>,
//!     parent: Option<wrappers::CBaseEntity>,
//! ) {
//!     if entity.is_some() && parent.is_none() {
//!         // Update state for an entity that no longer has a resolvable parent.
//!     }
//! }
//! ```
//!
//! ## OnEntityStartTouch
//!
//! Runs before the corresponding engine touch method. It is a notification and cannot cancel touch processing by returning an action.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `entity` | `Option<wrappers::CBaseEntity>` | The affected entity, if its full handle resolves to a base entity. |
//! | `other` | `Option<wrappers::CBaseEntity>` | The other entity in the touch callback, if resolvable. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnEntityStartTouch)]
//! fn on_listener(entity: Option<wrappers::CBaseEntity>, other: Option<wrappers::CBaseEntity>) {
//!     if let (Some(entity), Some(other)) = (entity, other) {
//!         let _ = (entity, other);
//!         // Update the plugin's contact tracking.
//!     }
//! }
//! ```
//!
//! ## OnEntityTouch
//!
//! Runs before `CBaseEntity::Touch` for the receiving entity and the entity it touches.
//! The engine can call it repeatedly during contact. For enter/exit tracking use
//! [OnEntityStartTouch](#onentitystarttouch) and [OnEntityEndTouch](#onentityendtouch).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnEntityTouch)]
//! fn touch(entity: Option<wrappers::CBaseEntity>, other: Option<wrappers::CBaseEntity>) {
//!     let _ = (entity, other);
//! }
//! ```
//!
//! ## OnEntityEndTouch
//!
//! Runs before the corresponding engine touch method. It is a notification and cannot cancel touch processing by returning an action.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `entity` | `Option<wrappers::CBaseEntity>` | The affected entity, if its full handle resolves to a base entity. |
//! | `other` | `Option<wrappers::CBaseEntity>` | The other entity in the touch callback, if resolvable. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnEntityEndTouch)]
//! fn on_listener(entity: Option<wrappers::CBaseEntity>, other: Option<wrappers::CBaseEntity>) {
//!     if let (Some(entity), Some(other)) = (entity, other) {
//!         let _ = (entity, other);
//!         // Update the plugin's contact tracking.
//!     }
//! }
//! ```
//!
//! # CS2 gameplay
//!
//! ## OnRoundTerminated
//!
//! Observes the round-termination call after it runs. This is not the start of the next round and cannot cancel the termination.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `delay` | `f32` | The requested delay in seconds before the round transition. |
//! | `reason` | `i32` | The raw CS2 round-termination reason code passed to the engine. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnRoundTerminated)]
//! fn on_listener(delay: f32, reason: i32) {
//!     info!("Round terminated: reason {reason}, delay {delay}s");
//! }
//! ```
//!
//! ## OnPostThink
//!
//! Runs after the hooked pawn `PostThink` method. It is a frequent pawn callback, not a controller callback.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `pawn` | `Option<wrappers::CCSPlayerPawn>` | The player pawn receiving the callback, if still resolvable; this is not a controller. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnPostThink)]
//! fn on_listener(pawn: Option<wrappers::CCSPlayerPawn>) {
//!     if let Some(pawn) = pawn {
//!         // Read pawn state needed for this simulation step.
//!         let _ = pawn;
//!     }
//! }
//! ```
//!
//! ## OnEntityTakeDamagePre
//!
//! Receives mutable [DamageInfo] before engine damage processing. Entity pre listeners run first; player pre listeners follow for player pawns unless an entity listener returned `Stop`. Edits are shared between handlers and written back even with `Continue`; return `Changed` to signal an edit. `Handled` blocks engine damage but allows remaining pre handlers; `Stop` also stops dispatch. A blocked call does not produce damage-post notifications. Do not call `take_damage` on the same target unconditionally here: that re-enters the hook.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `entity` | `Option<wrappers::CBaseEntity>` | The affected entity, if its full handle resolves to a base entity. |
//! | `info` | `&mut listeners::DamageInfo` | Editable damage data; its field documentation explains entity handles, flags and vectors. |
//!
//! **Returns:** `Action`.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnEntityTakeDamagePre)]
//! fn on_listener(entity: Option<wrappers::CBaseEntity>, info: &mut listeners::DamageInfo) -> Action {
//!     let _ = entity;
//!     info.damage *= 0.5;
//!     Action::Changed
//! }
//! ```
//!
//! ## OnEntityTakeDamagePost
//!
//! Runs after the engine damage method, only if that method was not skipped. Entity post listeners run before player post listeners. Both payloads are read-only copies; this callback cannot change the already processed damage. A notification does not guarantee positive health loss.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `entity` | `Option<wrappers::CBaseEntity>` | The affected entity, if its full handle resolves to a base entity. |
//! | `info` | `&listeners::DamageInfo` | The damage record after processing. |
//! | `result` | `&listeners::DamageResult` | The engine outcome, including health lost and damage dealt. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnEntityTakeDamagePost)]
//! fn on_listener(
//!     entity: Option<wrappers::CBaseEntity>,
//!     info: &listeners::DamageInfo,
//!     result: &listeners::DamageResult,
//! ) {
//!     let _ = (entity, info);
//!     if result.health_lost > 0 {
//!         info!("Health lost: {}", result.health_lost);
//!     }
//! }
//! ```
//!
//! ## OnPlayerTakeDamagePre
//!
//! Receives mutable [DamageInfo] before engine damage processing. Entity pre listeners run first; player pre listeners follow for player pawns unless an entity listener returned `Stop`. Edits are shared between handlers and written back even with `Continue`; return `Changed` to signal an edit. `Handled` blocks engine damage but allows remaining pre handlers; `Stop` also stops dispatch. A blocked call does not produce damage-post notifications. Do not call `take_damage` on the same target unconditionally here: that re-enters the hook.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `pawn` | `Option<wrappers::CCSPlayerPawn>` | The player pawn receiving the callback, if still resolvable; this is not a controller. |
//! | `info` | `&mut listeners::DamageInfo` | Editable damage data; its field documentation explains entity handles, flags and vectors. |
//!
//! **Returns:** `Action`.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnPlayerTakeDamagePre)]
//! fn on_listener(pawn: Option<wrappers::CCSPlayerPawn>, info: &mut listeners::DamageInfo) -> Action {
//!     let _ = pawn;
//!     info.damage *= 0.5;
//!     Action::Changed
//! }
//! ```
//!
//! ## OnPlayerTakeDamagePost
//!
//! Runs after the engine damage method, only if that method was not skipped. Entity post listeners run before player post listeners. Both payloads are read-only copies; this callback cannot change the already processed damage. A notification does not guarantee positive health loss.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `pawn` | `Option<wrappers::CCSPlayerPawn>` | The player pawn receiving the callback, if still resolvable; this is not a controller. |
//! | `info` | `&listeners::DamageInfo` | The damage record after processing. |
//! | `result` | `&listeners::DamageResult` | The engine outcome, including health lost and damage dealt. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnPlayerTakeDamagePost)]
//! fn on_listener(
//!     pawn: Option<wrappers::CCSPlayerPawn>,
//!     info: &listeners::DamageInfo,
//!     result: &listeners::DamageResult,
//! ) {
//!     let _ = (pawn, info);
//!     if result.health_lost > 0 {
//!         info!("Health lost: {}", result.health_lost);
//!     }
//! }
//! ```
//!
//! ## OnCanAcquire
//!
//! Runs after the engine acquisition check. Edit `result` and return `Changed` to replace its result. `Continue` leaves the engine return value unchanged. `Handled` and `Stop` also apply `result`; `Stop` additionally stops later handlers. These actions do not themselves mean "deny": the result code determines whether acquisition is allowed.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `pawn` | `Option<wrappers::CCSPlayerPawn>` | The player pawn receiving the callback, if still resolvable; this is not a controller. |
//! | `item_definition` | `u16` | The item definition index from the engine item view. |
//! | `method` | `i32` | The raw engine acquisition method, such as a purchase or pickup check. |
//! | `result` | `&mut i32` | The current engine acquisition result code; use the engine's codes, not a boolean. |
//!
//! **Returns:** `Action`.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnCanAcquire)]
//! fn on_listener(
//!     pawn: Option<wrappers::CCSPlayerPawn>,
//!     item_definition: u16,
//!     method: i32,
//!     result: &mut i32,
//! ) -> Action {
//!     let _ = (pawn, item_definition, method, result);
//!     // Observe the check without changing the engine decision.
//!     Action::Continue
//! }
//! ```
//!
//! ## OnEntityOutputPre
//!
//! Runs before engine output dispatch, after matching targeted entity-output hooks unless one stops dispatch. `Handled` blocks the engine output while continuing remaining handlers; `Stop` also stops later handlers. `Changed` alone does not edit these immutable arguments. For a specific classname/output or typed variant access, prefer [crate::entity_outputs].
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `caller` | `Option<wrappers::CBaseEntity>` | The entity firing the output, if resolvable. |
//! | `activator` | `Option<wrappers::CBaseEntity>` | The entity that activated the output, if resolvable. |
//! | `output_name` | `&str` | The engine output name, such as `OnTrigger`. |
//! | `value` | `&str` | A text representation of the optional engine variant; empty when no value is supplied. |
//! | `delay` | `f32` | The output delay in seconds. |
//!
//! **Returns:** `Action`.
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnEntityOutputPre)]
//! fn on_listener(
//!     caller: Option<wrappers::CBaseEntity>,
//!     activator: Option<wrappers::CBaseEntity>,
//!     output_name: &str,
//!     value: &str,
//!     delay: f32,
//! ) -> Action {
//!     let _ = (caller, activator, value, delay);
//!     if output_name == "OnTrigger" {
//!         info!("Trigger output observed");
//!     }
//!     Action::Continue
//! }
//! ```
//!
//! ## OnEntityOutputPost
//!
//! Runs after the engine output method only when it was not skipped, and after matching targeted post hooks. This does not mean delayed target inputs have already executed. Arguments are read-only.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `caller` | `Option<wrappers::CBaseEntity>` | The entity firing the output, if resolvable. |
//! | `activator` | `Option<wrappers::CBaseEntity>` | The entity that activated the output, if resolvable. |
//! | `output_name` | `&str` | The engine output name, such as `OnTrigger`. |
//! | `value` | `&str` | A text representation of the optional engine variant; empty when no value is supplied. |
//! | `delay` | `f32` | The output delay in seconds. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnEntityOutputPost)]
//! fn on_listener(
//!     caller: Option<wrappers::CBaseEntity>,
//!     activator: Option<wrappers::CBaseEntity>,
//!     output_name: &str,
//!     value: &str,
//!     delay: f32,
//! ) {
//!     let _ = (caller, activator, value, delay);
//!     if output_name == "OnTrigger" {
//!         info!("Trigger output dispatched");
//!     }
//! }
//! ```
//!
//! ## OnPlayerButtonsChanged
//!
//! Detected during simulated game frames by comparing the current button state with the previous sample. Starting polling or changing pawns establishes a baseline without synthetic button presses. This is not a stream of every subtick input transition; use [OnProcessUsercmds](#onprocessusercmds) for the exposed command fields.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<CCSPlayerController>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//! | `pressed` | `u64` | Bit mask of buttons newly pressed since the previous sample. |
//! | `released` | `u64` | Bit mask of buttons newly released since the previous sample. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnPlayerButtonsChanged)]
//! fn on_listener(player: Option<CCSPlayerController>, pressed: u64, released: u64) {
//!     if let Some(player) = player {
//!         info!("Slot {}: pressed {pressed:#x}, released {released:#x}", player.slot());
//!     }
//! }
//! ```
//!
//! ## OnProcessUsercmds
//!
//! Runs before engine command processing, once for each command that has a base payload. The copied [UserCmd] fields are shared between handlers and changed fields are written back afterward. This does not expose or copy subtick/input-history protobuf entries. Keep work small: several commands can arrive in one batch. No action return value is accepted.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<CCSPlayerController>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//! | `command` | `&mut listeners::UserCmd` | Editable command data; see its fields for units and history-index limitations. |
//! | `paused` | `bool` | The pause flag supplied to the engine processing call. |
//! | `margin` | `f32` | The engine processing margin forwarded unchanged; the SDK does not interpret it. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnProcessUsercmds)]
//! fn on_listener(
//!     player: Option<CCSPlayerController>,
//!     command: &mut listeners::UserCmd,
//!     paused: bool,
//!     margin: f32,
//! ) {
//!     let _ = (player, margin);
//!     if paused {
//!         command.forward_move = 0.0;
//!         command.left_move = 0.0;
//!         command.up_move = 0.0;
//!     }
//! }
//! ```
//!
//! ## OnCustomHudClicked
//!
//! Runs when the framework parses a `CustomHudClicked` client message with a valid layout handle. Treat it as client input: verify the player, expected layout and allowed button before performing an action. Receiving the message alone is not an authorization check.
//!
//! | Argument | Rust type | Meaning |
//! | --- | --- | --- |
//! | `player` | `Option<CCSPlayerController>` | The client resolved from the callback slot; `None` if its controller cannot be resolved. |
//! | `layout` | `Option<wrappers::CCSCustomHudLayout>` | The referenced custom HUD layout, if it can be resolved. |
//! | `button_id` | `&str` | The button identifier supplied in the client message. |
//!
//! **Returns:** `()` (notification only).
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//!
//! #[listener(OnCustomHudClicked)]
//! fn on_listener(
//!     player: Option<CCSPlayerController>,
//!     layout: Option<wrappers::CCSCustomHudLayout>,
//!     button_id: &str,
//! ) {
//!     if let (Some(player), Some(layout)) = (player, layout) {
//!         if button_id == "close" {
//!             // Verify this layout belongs to the player's open menu before acting.
//!             let _ = (player, layout);
//!         }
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
//! use source2rust_cs2::prelude::*;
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

pub use source2rust_abi::{RSDamageInfo as DamageInfo, RSDamageResult as DamageResult, RSUserCmd as UserCmd};
pub use source2rust_host::events::listeners::{ListenerHandle, ResourceManifest};
pub use source2rust_host::transmit::TransmitInfo;

#[doc(hidden)]
pub type Player = crate::CCSPlayerController;
#[doc(hidden)]
pub use crate::schema::wrappers::{
    CBaseEntity as Entity, CBasePlayerWeapon as Weapon, CCSCustomHudLayout as CustomHudLayout, CCSPlayerPawn as Pawn,
    CEntityInstance as EntityInstance,
};
