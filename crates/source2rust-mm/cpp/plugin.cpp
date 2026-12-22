#include "plugin.hpp"

#include "core/commands.hpp"
#include "core/convars.hpp"
#include "core/core_config.hpp"
#include "core/dispatch.hpp"
#include "core/engine.hpp"
#include "core/entities.hpp"
#include "core/events.hpp"
#include "core/extensions.hpp"
#include "core/gamedata.hpp"
#include "core/listeners.hpp"
#include "core/logger.hpp"
#include "core/native_functions.hpp"
#include "core/typed_hooks.hpp"
#include "core/players.hpp"
#include "core/sdk/custom_hud.hpp"
#include "core/sdk/navmesh.hpp"
#include "core/sdk/navphysics.hpp"
#include "core/sdk/schema.hpp"
#include "core/sdk/schema_access.hpp"
#include "core/sdk/vscript.hpp"
#include "core/translations.hpp"
#include "core/user_messages.hpp"
#include "core/utils/utils.hpp"
#include "core/voice.hpp"
#include "natives/console.hpp"
#include "natives/engine.hpp"
#include "natives/players.hpp"

#include "source2rust_ffi.hpp"
#include "rust_abi_layout.inl"

#include "engine2/gamesessionconfiguration.h"
#include "engine2/igameeventsystem.h"
#include "entity2/entityinstance.h"
#include "entity2/entitysystem.h"
#include "interfaces/interfaces.h"
#include "networksystem/inetworkmessages.h"
#include "networksystem/inetworksystem.h"

#include <cstdint>
#include <cstring>

namespace source2rust
{

Source2RustPlugin gPlugin;

Source2RustPlugin::Source2RustPlugin()
    : m_GameFrame(&IServerGameDLL::GameFrame, this, &Source2RustPlugin::Hook_GameFrame, &Source2RustPlugin::Hook_GameFramePost),
      m_LogPrint(&IVEngineServer2::LogPrint, this, &Source2RustPlugin::Hook_LogPrint, nullptr),
      m_StartupServer(&INetworkServerService::StartupServer, this, nullptr, &Source2RustPlugin::Hook_StartupServer),
      m_OnClientConnected(&IServerGameClients::OnClientConnected, this, nullptr, &Source2RustPlugin::Hook_OnClientConnected),
      m_ClientPutInServer(&IServerGameClients::ClientPutInServer, this, nullptr, &Source2RustPlugin::Hook_ClientPutInServer),
      m_ClientDisconnect(&IServerGameClients::ClientDisconnect, this, &Source2RustPlugin::Hook_ClientDisconnect, &Source2RustPlugin::Hook_ClientDisconnectPost),
      m_ClientActive(&IServerGameClients::ClientActive, this, nullptr, &Source2RustPlugin::Hook_ClientActive),
      m_ClientFullyConnect(&IServerGameClients::ClientFullyConnect, this, nullptr, &Source2RustPlugin::Hook_ClientFullyConnect),
      m_ClientSettingsChanged(&IServerGameClients::ClientSettingsChanged, this, nullptr, &Source2RustPlugin::Hook_ClientSettingsChanged),
      m_ClientVoice(&IServerGameClients::ClientVoice, this, nullptr, &Source2RustPlugin::Hook_ClientVoice),
      m_ClientSvcUserMessage(&IServerGameClients::ClientSvcUserMessage, this, &Source2RustPlugin::Hook_ClientSvcUserMessage, nullptr),
      m_ClientConnect(&IServerGameClients::ClientConnect, this, &Source2RustPlugin::Hook_ClientConnect, &Source2RustPlugin::Hook_ClientConnectPost),
      m_PreWorldUpdate(&IServerGameDLL::PreWorldUpdate, this, nullptr, &Source2RustPlugin::Hook_PreWorldUpdate),
      m_UpdateWhenNotInGame(&IServerGameDLL::UpdateWhenNotInGame, this, nullptr, &Source2RustPlugin::Hook_UpdateWhenNotInGame),
      m_OnHostNameChanged(&IServerGameDLL::OnHostNameChanged, this, nullptr, &Source2RustPlugin::Hook_OnHostNameChanged),
      m_GameServerSteamAPIActivated(&IServerGameDLL::GameServerSteamAPIActivated, this, nullptr, &Source2RustPlugin::Hook_GameServerSteamAPIActivated),
      m_GameServerSteamAPIDeactivated(&IServerGameDLL::GameServerSteamAPIDeactivated, this, nullptr, &Source2RustPlugin::Hook_GameServerSteamAPIDeactivated),
      m_PreFatalShutdown(&IServerGameDLL::PreFatalShutdown, this, nullptr, &Source2RustPlugin::Hook_PreFatalShutdown),
      m_ServerHibernationUpdate(&IServerGameDLL::ServerHibernationUpdate, this, nullptr, &Source2RustPlugin::Hook_ServerHibernationUpdate),
      m_SpawnServer(&INetworkGameServer::SpawnServer, this, nullptr, &Source2RustPlugin::Hook_SpawnServer),
      m_ActivateServer(&INetworkGameServer::ActivateServer, this, nullptr, &Source2RustPlugin::Hook_ActivateServer)
{
    InitializeHostApi();
}

void Source2RustPlugin::InstallHooks()
{
    m_GameFrame.Add(g_pSource2Server);
    m_LogPrint.Add(g_pEngineServer);
    m_StartupServer.Add(g_pNetworkServerService);
    m_OnClientConnected.Add(g_pSource2GameClients);
    m_ClientPutInServer.Add(g_pSource2GameClients);
    m_ClientDisconnect.Add(g_pSource2GameClients);
    m_ClientActive.Add(g_pSource2GameClients);
    m_ClientFullyConnect.Add(g_pSource2GameClients);
    m_ClientSettingsChanged.Add(g_pSource2GameClients);
    m_ClientVoice.Add(g_pSource2GameClients);
    m_ClientSvcUserMessage.Add(g_pSource2GameClients);
    m_ClientConnect.Add(g_pSource2GameClients);
    m_PreWorldUpdate.Add(g_pSource2Server);
    m_UpdateWhenNotInGame.Add(g_pSource2Server);
    m_OnHostNameChanged.Add(g_pSource2Server);
    m_GameServerSteamAPIActivated.Add(g_pSource2Server);
    m_GameServerSteamAPIDeactivated.Add(g_pSource2Server);
    m_PreFatalShutdown.Add(g_pSource2Server);
    m_ServerHibernationUpdate.Add(g_pSource2Server);
}

void Source2RustPlugin::RemoveHooks()
{
    voice::Shutdown();
    m_GameFrame.Detach();
    m_LogPrint.Detach();
    m_StartupServer.Detach();
    m_OnClientConnected.Detach();
    m_ClientPutInServer.Detach();
    m_ClientDisconnect.Detach();
    m_ClientActive.Detach();
    m_ClientFullyConnect.Detach();
    m_ClientSettingsChanged.Detach();
    m_ClientVoice.Detach();
    m_ClientSvcUserMessage.Detach();
    m_ClientConnect.Detach();
    m_PreWorldUpdate.Detach();
    m_UpdateWhenNotInGame.Detach();
    m_OnHostNameChanged.Detach();
    m_GameServerSteamAPIActivated.Detach();
    m_GameServerSteamAPIDeactivated.Detach();
    m_PreFatalShutdown.Detach();
    m_ServerHibernationUpdate.Detach();
    RemoveServerHooks();
}

void Source2RustPlugin::AddEntityListener()
{
    CGameEntitySystem* pEntitySystem = GameEntitySystem();
    if (!pEntitySystem)
    {
        logger::Write(LOG_WARN, "Cannot add entity listener: entity system is unavailable");
        return;
    }

    pEntitySystem->AddListenerEntity(&m_EntityListener);
    g_ListenerHooks.RefreshEntities();
}

void Source2RustPlugin::RemoveEntityListener()
{
    if (auto* system = GameEntitySystem())
        system->RemoveListenerEntity(&m_EntityListener);
}

bool Source2RustPlugin::Load(PluginId id, ISmmAPI* ismm, char* error, size_t maxlen, bool late)
{
    PLUGIN_SAVEVARS();
    g_SMAPI->AddListener(this, this);

    const std::uint64_t abi_fingerprint = (static_cast<std::uint64_t>(ABI_MAGIC) << 32u) | API_VERSION;
    if (rs_abi_fingerprint() != abi_fingerprint)
    {
        utils::SetError(error, maxlen, "Source2Rust ABI mismatch");
        return false;
    }

    GET_V_IFACE_CURRENT(GetEngineFactory, g_pGameResourceServiceServer, IGameResourceService, GAMERESOURCESERVICESERVER_INTERFACE_VERSION);
    GET_V_IFACE_CURRENT(GetEngineFactory, g_pSchemaSystem, ISchemaSystem, SCHEMASYSTEM_INTERFACE_VERSION);
    GET_V_IFACE_CURRENT(GetEngineFactory, g_pEngineServer, IVEngineServer2, SOURCE2ENGINETOSERVER_INTERFACE_VERSION);
    GET_V_IFACE_CURRENT(GetEngineFactory, g_pCVar, ICvar, CVAR_INTERFACE_VERSION);
    GET_V_IFACE_CURRENT(GetFileSystemFactory, g_pFullFileSystem, IFileSystem, FILESYSTEM_INTERFACE_VERSION);
    GET_V_IFACE_ANY(GetServerFactory, g_pSource2Server, ISource2Server, SOURCE2SERVER_INTERFACE_VERSION);
    GET_V_IFACE_ANY(GetServerFactory, g_pSource2GameClients, IServerGameClients, SOURCE2GAMECLIENTS_INTERFACE_VERSION);
    GET_V_IFACE_ANY(GetServerFactory, g_pSource2GameEntities, ISource2GameEntities, SOURCE2GAMEENTITIES_INTERFACE_VERSION);
    GET_V_IFACE_ANY(GetEngineFactory, g_pEngineServiceMgr, IEngineServiceMgr, ENGINESERVICEMGR_INTERFACE_VERSION);
    GET_V_IFACE_ANY(GetEngineFactory, g_pNetworkServerService, INetworkServerService, NETWORKSERVERSERVICE_INTERFACE_VERSION);
    GET_V_IFACE_ANY(GetEngineFactory, g_pNetworkMessages, INetworkMessages, NETWORKMESSAGES_INTERFACE_VERSION);
    GET_V_IFACE_ANY(GetEngineFactory, g_pGameEventSystem, IGameEventSystem, GAMEEVENTSYSTEM_INTERFACE_VERSION);

    g_pNetworkSystem = static_cast<INetworkSystem*>(QueryInterface("networksystem", NETWORKSYSTEM_INTERFACE_VERSION));
    if (!g_pNetworkSystem)
    {
        utils::SetError(error, maxlen, "Source2Rust could not acquire the network system interface");
        return false;
    }

    g_pResourceSystem = static_cast<IResourceSystem*>(QueryInterface("resourcesystem", RESOURCESYSTEM_INTERFACE_VERSION));
    if (!g_pResourceSystem)
    {
        utils::SetError(error, maxlen, "Source2Rust could not acquire the resource system interface");
        return false;
    }

    if (!g_CoreConfig.Load(g_SMAPI->GetBaseDir(), error, maxlen) || !g_GameData.Init(g_SMAPI->GetBaseDir(), error, maxlen))
        return false;

    if (!schema_access::InitializeMetadata())
    {
        utils::SetError(error, maxlen, "Source2Rust could not snapshot the server schema metadata");
        return false;
    }

    if (g_GameData.GetOffset("CollisionRulesChanged") < 0)
    {
        utils::SetError(error, maxlen, "Source2Rust gamedata is missing offset 'CollisionRulesChanged'");
        return false;
    }

    if (!vscript::Initialize(g_SMAPI->GetBaseDir(), error, maxlen))
        return false;

    if (!g_Events.Initialize(late, error, maxlen))
    {
        vscript::Shutdown();
        return false;
    }

    g_Commands.Initialize();
    if (!g_ConVars.Initialize(error, maxlen))
    {
        g_Commands.Shutdown();
        g_Events.Shutdown();
        vscript::Shutdown();
        return false;
    }

    if (!engine::Initialize(error, maxlen) || !players::Initialize(error, maxlen) || !entities::Initialize(error, maxlen) || !INavPhysicsInterface::Initialize(error, maxlen) ||
        !navmesh::Initialize(error, maxlen) || !g_ListenerHooks.Initialize(error, maxlen) || !InstallServerHooks(error, maxlen))
    {
        engine::Shutdown();
        RemoveServerHooks();
        g_ListenerHooks.Shutdown();
        g_ConVars.Shutdown();
        g_Commands.Shutdown();
        g_Events.Shutdown();
        vscript::Shutdown();
        return false;
    }

    g_UserMessages.Initialize();
    typed_hooks::Initialize(m_TypedHookApi);
    logger::Initialize(g_SMAPI->GetBaseDir());
    custom_hud::Initialize();

    if (late)
    {
        auto* server = g_pNetworkServerService->GetIGameServer();
        m_LevelInitialized = server && server->IsActive();
        if (m_LevelInitialized)
            logger::MapStart(GetCurrentMap());
        if (server)
        {
            for (auto* client : server->m_Clients)
            {
                if (!client || !client->IsConnected())
                    continue;
                const int slot = client->GetPlayerSlot().Get();
                if (slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT)
                    continue;

                m_Clients[slot] = {};
                m_Clients[slot].connected = true;
                m_Clients[slot].inGame = client->IsActive();
                m_Clients[slot].fake = client->IsFakePlayer() || client->IsHLTV();
                m_Clients[slot].pendingAuth = !m_Clients[slot].fake;
                m_PendingAuthentications += m_Clients[slot].pendingAuth;
                QueryClientLanguage(slot);
            }
        }
    }

    InstallHooks();
    if (late)
        AddEntityListener();

    if (g_CoreConfig.UnlockConVars())
        g_ConVars.UnlockConVars();
    if (g_CoreConfig.UnlockConCommands())
        g_ConVars.UnlockConCommands();

    g_Translations.Load(std::filesystem::path(g_SMAPI->GetBaseDir()) / "addons/source2rust/translations");

    if (!rs_core_start(&m_hostApi, g_SMAPI->GetBaseDir(), late))
    {
        rs_core_stop();
        logger::Shutdown();
        typed_hooks::Shutdown();
        g_Translations.Clear();
        RemoveHooks();
        RemoveEntityListener();
        g_UserMessages.Shutdown();
        engine::Shutdown();
        RemoveServerHooks();
        g_ListenerHooks.Shutdown();
        g_ConVars.Shutdown();
        ShutdownConsole();
        g_Commands.Shutdown();
        g_Events.Shutdown();
        vscript::Shutdown();
        utils::SetError(error, maxlen, "Source2Rust Rust core failed to start");

        return false;
    }

    return true;
}

void Source2RustPlugin::AllPluginsLoaded()
{
    // At cold start CS2 initializes game events between Load and this callback.
    // Metamod also calls this immediately after a successful late load.
    if (!g_Events.GetManager())
    {
        logger::Write(LOG_ERROR, "Cannot start Rust plugins: CS2 did not initialize the game event manager");
        return;
    }

    // Files loaded by plugins in on_load must still notify listeners synchronously.
    const auto startupFiles = g_Events.TakeStartupFiles();
    if (!rs_core_activate_plugins())
    {
        logger::Write(LOG_ERROR, "Cannot start Rust plugins");
        return;
    }

    // StartupServer rebuilds the cache on each map. A late load missed that callback.
    if (m_LevelInitialized)
        rs_admin_rebuild_cache();

    for (const auto& [filename, searchAll] : startupFiles)
        RSDispatchListeners<void (*)(const char*, bool)>(LISTENER_ON_LOAD_EVENTS_FROM_FILE, filename.c_str(), searchAll);

    RSDispatchListeners<void (*)()>(LISTENER_ON_ALL_PLUGINS_LOADED);
}

bool Source2RustPlugin::NativeCallsIdle()
{
    return !native_functions::Dispatching() && !typed_hooks::Dispatching() && !extensions::Busy();
}

bool Source2RustPlugin::Unload(char* error, size_t max_length)
{
    if (!NativeCallsIdle())
    {
        utils::SetError(error, max_length, "Source2Rust cannot unload during a hook or extension call");
        return false;
    }
    if (!rs_core_stop())
    {
        utils::SetError(error, max_length, "Source2Rust cannot unload while a plugin callback is running");
        return false;
    }

    typed_hooks::Shutdown();
    schema_access::ShutdownMetadata();
    native_functions::Shutdown();
    g_Translations.Clear();
    g_UserMessages.Shutdown();
    engine::Shutdown();
    g_ConVars.Shutdown();
    RemoveHooks();
    g_ListenerHooks.Shutdown();
    RemoveEntityListener();
    ShutdownConsole();
    g_Commands.Shutdown();
    g_Events.Shutdown();
    vscript::Shutdown();

    logger::Shutdown();
    return true;
}

void Source2RustPlugin::UpdatePluginsAndConVars()
{
    rs_plugin_process_commands(NativeCallsIdle(), g_CoreConfig.PluginHotReload());
    native_functions::CollectRetired();
    typed_hooks::Collect();
    g_ConVars.Update();
}

KHook::Return<void> Source2RustPlugin::Hook_GameFrame(IServerGameDLL*, bool simulating, bool, bool)
{
    rs_engine_begin_frame();
    if (const auto* globals = g_pEngineServer->GetServerGlobals())
        rs_timer_begin_frame(simulating, globals->curtime);

    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_GameFramePost(IServerGameDLL*, bool simulating, bool bFirstTick, bool bLastTick)
{
    m_HadGameFrame = true;

    logger::FlushGameLog();
    UpdatePluginsAndConVars();
    UpdateClientListeners(simulating);

    if (const auto* globals = g_pEngineServer->GetServerGlobals())
    {
        rs_timer_run_ready();
        rs_engine_run_tick_tasks(globals->tickcount);
    }
    rs_engine_run_tasks(false);

    if (simulating)
        UpdateHtmlHudFix();

    RSDispatchListeners<void (*)(bool, bool, bool)>(LISTENER_ON_GAME_FRAME, simulating, bFirstTick, bLastTick);

    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_LogPrint(IVEngineServer2*, const char* message)
{
    return {logger::BlockGameLog(message) ? KHook::Action::Supersede : KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_StartupServer(INetworkServerService*, const GameSessionConfiguration_t&, ISource2WorldSession*, const char* pszMapName)
{
    logger::MapStart(pszMapName);

    // changelevel can discard bots without calling ClientDisconnect.
    for (int slot = 0; slot < ABSOLUTE_PLAYER_LIMIT; ++slot)
        if (m_Clients[slot].fake && GetPlayerUserId(slot) == -1)
            ClearClientState(slot);

    rs_timer_on_map_start();
    typed_hooks::MapStart();
    rs_admin_rebuild_cache();
    ResetHtmlHudFix();
    AddEntityListener();
    RSDispatchListeners<void (*)(const char*)>(LISTENER_ON_SERVER_STARTUP, pszMapName);
    RSDispatchListeners<void (*)(const char*)>(LISTENER_ON_MAP_START, pszMapName);

    return {KHook::Action::Ignore};
}

void Source2RustPlugin::OnLevelInit(const char* mapName, const char* mapEntities, const char* previousMap, const char* landmark, bool loadGame, bool background)
{
    navmesh::Invalidate();
    m_LevelInitialized = true;
    RSDispatchListeners<void (*)(const char*, const char*, const char*, const char*, bool, bool)>(LISTENER_ON_LEVEL_INIT, mapName, mapEntities, previousMap, landmark, loadGame,
                                                                                                  background);
}

void Source2RustPlugin::OnLevelShutdown()
{
    if (!m_LevelInitialized)
        return;

    m_LevelInitialized = false;
    typed_hooks::MapEnd();
    RSDispatchListeners<void (*)()>(LISTENER_ON_MAP_END);
    navmesh::Invalidate();
    for (auto& client : m_Clients)
    {
        client.inGame = false;
        client.pawn = -1;
        client.buttons = 0;
    }
    m_ButtonsPolling = false;
    rs_timer_on_map_end();
    rs_engine_clear_tick_tasks();
    engine::OnMapEnd();
    g_ConVars.ClearQueries();
}

}  // namespace source2rust

PLUGIN_EXPOSE(Source2RustPlugin, source2rust::gPlugin);
