#include "plugin.hpp"

#include "core/dispatch.hpp"
#include "natives/console.hpp"
#include "engine/igameeventsystem.h"
#include "networksystem/inetworkmessages.h"
#include "core/events.hpp"
#include "core/commands.hpp"
#include "core/convars.hpp"
#include "core/gamedata.hpp"
#include "core/sdk/vscript.hpp"
#include "core/logger.hpp"
#include "core/utils/utils.hpp"
#include "rust_abi_layout.inl"
#include "source2rust_ffi.hpp"
#include "interfaces/interfaces.h"
#include "entity2/entitysystem.h"

#include <cstdint>

class GameSessionConfiguration_t
{
};

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
CGameEntitySystem* GameEntitySystem()
{
    static const auto offset = source2rust::g_GameData.GetOffset("GameEntitySystem");
    return *reinterpret_cast<CGameEntitySystem**>(reinterpret_cast<std::uintptr_t>(g_pGameResourceServiceServer) + offset);
}

namespace source2rust
{

Source2RustPlugin gPlugin;

Source2RustPlugin::Source2RustPlugin()
    : m_GameFrame(&IServerGameDLL::GameFrame, this, nullptr, &Source2RustPlugin::Hook_GameFrame),
      m_StartupServer(&INetworkServerService::StartupServer, this, nullptr, &Source2RustPlugin::Hook_StartupServer),
      m_OnClientConnected(&IServerGameClients::OnClientConnected, this, nullptr, &Source2RustPlugin::Hook_OnClientConnected),
      m_ClientPutInServer(&IServerGameClients::ClientPutInServer, this, nullptr, &Source2RustPlugin::Hook_ClientPutInServer),
      m_ClientDisconnect(&IServerGameClients::ClientDisconnect, this, &Source2RustPlugin::Hook_ClientDisconnect, nullptr)
{
    InitializeHostApi();
}

void Source2RustPlugin::InstallHooks()
{
    m_GameFrame.Add(g_pSource2Server);
    m_StartupServer.Add(g_pNetworkServerService);
    m_OnClientConnected.Add(g_pSource2GameClients);
    m_ClientPutInServer.Add(g_pSource2GameClients);
    m_ClientDisconnect.Add(g_pSource2GameClients);
}

void Source2RustPlugin::RemoveHooks()
{
    m_GameFrame.Remove(g_pSource2Server);
    m_StartupServer.Remove(g_pNetworkServerService);
    m_OnClientConnected.Remove(g_pSource2GameClients);
    m_ClientPutInServer.Remove(g_pSource2GameClients);
    m_ClientDisconnect.Remove(g_pSource2GameClients);
}

void Source2RustPlugin::AddEntityListener()
{
    CGameEntitySystem* pEntitySystem = GameEntitySystem();
    if (!pEntitySystem)
    {
        Warning("[Source2Rust] Cannot add entity listener: entity system is unavailable\n");
        return;
    }

    pEntitySystem->AddListenerEntity(&m_EntityListener);
}

void Source2RustPlugin::RemoveEntityListener()
{
    if (!g_pGameResourceServiceServer)
        return;

    CGameEntitySystem* pEntitySystem = GameEntitySystem();
    if (pEntitySystem)
        pEntitySystem->RemoveListenerEntity(&m_EntityListener);
}

bool Source2RustPlugin::Load(PluginId id, ISmmAPI* ismm, char* error, size_t maxlen, bool late)
{
    PLUGIN_SAVEVARS();
    g_SMAPI->AddListener(this, this);
    logger::EnableConsoleColors();

    const std::uint64_t abi_fingerprint = (static_cast<std::uint64_t>(ABI_MAGIC) << 32u) | API_VERSION;
    if (s2r_abi_fingerprint() != abi_fingerprint)
    {
        utils::SetError(error, maxlen, "Source2Rust ABI mismatch");
        return false;
    }

    GET_V_IFACE_CURRENT(GetEngineFactory, g_pGameResourceServiceServer, IGameResourceService, GAMERESOURCESERVICESERVER_INTERFACE_VERSION);
    GET_V_IFACE_CURRENT(GetEngineFactory, g_pSchemaSystem, ISchemaSystem, SCHEMASYSTEM_INTERFACE_VERSION);
    GET_V_IFACE_CURRENT(GetEngineFactory, g_pEngineServer, IVEngineServer2, SOURCE2ENGINETOSERVER_INTERFACE_VERSION);
    GET_V_IFACE_CURRENT(GetEngineFactory, g_pCVar, ICvar, CVAR_INTERFACE_VERSION);
    GET_V_IFACE_ANY(GetServerFactory, g_pSource2Server, ISource2Server, SOURCE2SERVER_INTERFACE_VERSION);
    GET_V_IFACE_ANY(GetServerFactory, g_pSource2GameClients, IServerGameClients, SOURCE2GAMECLIENTS_INTERFACE_VERSION);
    GET_V_IFACE_ANY(GetEngineFactory, g_pNetworkServerService, INetworkServerService, NETWORKSERVERSERVICE_INTERFACE_VERSION);
    GET_V_IFACE_ANY(GetEngineFactory, g_pNetworkMessages, INetworkMessages, NETWORKMESSAGES_INTERFACE_VERSION);
    GET_V_IFACE_ANY(GetEngineFactory, g_pGameEventSystem, IGameEventSystem, GAMEEVENTSYSTEM_INTERFACE_VERSION);

    if (!g_GameData.Init(g_SMAPI->GetBaseDir(), error, maxlen))
        return false;

    if (g_GameData.GetOffset("GameEntitySystem") < 0)
    {
        utils::SetError(error, maxlen, "Source2Rust gamedata is missing offset 'GameEntitySystem'");
        return false;
    }

    if (g_GameData.GetOffset("CollisionRulesChanged") < 0)
    {
        utils::SetError(error, maxlen, "Source2Rust gamedata is missing offset 'CollisionRulesChanged'");
        return false;
    }

    if (!vscript::Initialize(g_SMAPI->GetBaseDir(), error, maxlen))
        return false;

    if (!g_Events.Initialize(error, maxlen))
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

    if (!s2r_core_start(&m_hostApi, g_SMAPI->GetBaseDir()))
    {
        s2r_core_stop();
        g_ConVars.Shutdown();
        ShutdownConsole();
        g_Commands.Shutdown();
        g_Events.Shutdown();
        vscript::Shutdown();
        utils::SetError(error, maxlen, "Source2Rust Rust core failed to start");

        return false;
    }

    InstallHooks();

    if (late)
        AddEntityListener();

    return true;
}

bool Source2RustPlugin::Unload(char* error, size_t max_length)
{
    if (!s2r_core_stop())
    {
        utils::SetError(error, max_length, "Source2Rust cannot unload while a plugin callback is running");
        return false;
    }

    g_ConVars.Shutdown();
    RemoveHooks();
    RemoveEntityListener();
    ShutdownConsole();
    g_Commands.Shutdown();
    g_Events.Shutdown();
    vscript::Shutdown();

    return true;
}

KHook::Return<void> Source2RustPlugin::Hook_GameFrame(IServerGameDLL*, bool simulating, bool bFirstTick, bool bLastTick)
{
    g_ConVars.Update();
    auto* globals = g_pEngineServer->GetServerGlobals();
    if (globals)
        s2r_timer_on_game_frame(simulating, globals->curtime);

    if (simulating)
        UpdateHtmlHudFix();

    S2RDispatchListeners<void (*)(bool, bool, bool)>(LISTENER_ON_GAME_FRAME, simulating, bFirstTick, bLastTick);

    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_StartupServer(INetworkServerService*, const GameSessionConfiguration_t&, ISource2WorldSession*,
                                                          const char* pszMapName)
{
    s2r_timer_on_map_start();
    ResetHtmlHudFix();
    AddEntityListener();
    S2RDispatchListeners<void (*)(const char*)>(LISTENER_ON_SERVER_STARTUP, pszMapName);

    return {KHook::Action::Ignore};
}

void Source2RustPlugin::OnLevelShutdown()
{
    s2r_timer_on_map_end();
    g_ConVars.ClearQueries();
}

}  // namespace source2rust

PLUGIN_EXPOSE(Source2RustPlugin, source2rust::gPlugin);
