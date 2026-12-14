#include "../plugin.hpp"

#include "dispatch.hpp"
#include "source2rust_ffi.hpp"
#include "utils/module.hpp"
#include "utils/utils.hpp"
#include "interfaces/interfaces.h"

namespace source2rust
{

bool Source2RustPlugin::InstallServerHooks(char* error, std::size_t maxlen)
{
    auto* server = g_pNetworkServerService->GetIGameServer();
    if (server)
        m_ServerTable = *reinterpret_cast<void**>(server);
    else
    {
        auto** service = *reinterpret_cast<void***>(g_pNetworkServerService);
        auto* startup = KHook::FindOriginalVirtual(service, KHook::GetVtableIndex(&INetworkServerService::StartupServer));
        m_ServerTable = utils::CModule::FindVirtualTable(startup, "CNetworkGameServer");
    }
    if (!m_ServerTable)
    {
        utils::SetError(error, maxlen, "Source2Rust could not find CNetworkGameServer vtable");
        return false;
    }
    auto* tableObject = reinterpret_cast<INetworkGameServer*>(&m_ServerTable);
    m_SpawnServer.AddGlobal(tableObject);
    m_ActivateServer.AddGlobal(tableObject);
    return true;
}

void Source2RustPlugin::RemoveServerHooks()
{
    if (!m_ServerTable)
        return;
    m_SpawnServer.Detach();
    m_ActivateServer.Detach();
    m_ServerTable = nullptr;
}

KHook::Return<bool> Source2RustPlugin::Hook_SpawnServer(INetworkGameServer*, const char* mapName)
{
    if (KHook::GetCurrentReturn<bool>())
        RSDispatchListeners<void (*)(const char*)>(LISTENER_ON_SERVER_SPAWN, mapName);
    return {KHook::Action::Ignore};
}

KHook::Return<bool> Source2RustPlugin::Hook_ActivateServer(INetworkGameServer*)
{
    if (KHook::GetCurrentReturn<bool>())
        RSDispatchListeners<void (*)()>(LISTENER_ON_SERVER_ACTIVATE);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_PreWorldUpdate(IServerGameDLL*, bool simulating)
{
    // CS2 skips GameFrame during hibernation, even when simulating is true.
    if (!m_HadGameFrame)
        UpdatePluginsAndConVars();
    m_HadGameFrame = false;

    rs_engine_run_tasks(true);
    RSDispatchListeners<void (*)(bool)>(LISTENER_ON_PRE_WORLD_UPDATE, simulating);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_UpdateWhenNotInGame(IServerGameDLL*, float frameTime)
{
    RSDispatchListeners<void (*)(float)>(LISTENER_ON_UPDATE_WHEN_NOT_IN_GAME, frameTime);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_OnHostNameChanged(IServerGameDLL*, const char* hostname)
{
    RSDispatchListeners<void (*)(const char*)>(LISTENER_ON_HOST_NAME_CHANGED, hostname);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_GameServerSteamAPIActivated(IServerGameDLL*)
{
    RSDispatchListeners<void (*)()>(LISTENER_ON_STEAM_API_ACTIVATED);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_GameServerSteamAPIDeactivated(IServerGameDLL*)
{
    RSDispatchListeners<void (*)()>(LISTENER_ON_STEAM_API_DEACTIVATED);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_PreFatalShutdown(const IServerGameDLL*)
{
    RSDispatchListeners<void (*)()>(LISTENER_ON_PRE_FATAL_SHUTDOWN);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ServerHibernationUpdate(IServerGameDLL*, bool hibernating)
{
    if (!hibernating)
    {
        if (const auto* globals = g_pEngineServer->GetServerGlobals())
            rs_timer_on_server_wake(globals->curtime);
    }

    RSDispatchListeners<void (*)(bool)>(LISTENER_ON_SERVER_HIBERNATION_UPDATE, hibernating);
    return {KHook::Action::Ignore};
}

}  // namespace source2rust
