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
    auto* tableObject = reinterpret_cast<INetworkGameServer*>(&m_ServerTable);
    m_SpawnServer.RemoveGlobal(tableObject);
    m_ActivateServer.RemoveGlobal(tableObject);
    m_ServerTable = nullptr;
}

KHook::Return<bool> Source2RustPlugin::Hook_SpawnServer(INetworkGameServer*, const char* mapName)
{
    if (KHook::GetCurrentReturn<bool>())
        S2RDispatchListeners<void (*)(const char*)>(LISTENER_ON_SERVER_SPAWN, mapName);
    return {KHook::Action::Ignore};
}

KHook::Return<bool> Source2RustPlugin::Hook_ActivateServer(INetworkGameServer*)
{
    if (KHook::GetCurrentReturn<bool>())
        S2RDispatchListeners<void (*)()>(LISTENER_ON_SERVER_ACTIVATE);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_PreWorldUpdate(IServerGameDLL*, bool simulating)
{
    s2r_engine_run_tasks(true);
    S2RDispatchListeners<void (*)(bool)>(LISTENER_ON_PRE_WORLD_UPDATE, simulating);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_UpdateWhenNotInGame(IServerGameDLL*, float frameTime)
{
    S2RDispatchListeners<void (*)(float)>(LISTENER_ON_UPDATE_WHEN_NOT_IN_GAME, frameTime);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_OnHostNameChanged(IServerGameDLL*, const char* hostname)
{
    S2RDispatchListeners<void (*)(const char*)>(LISTENER_ON_HOST_NAME_CHANGED, hostname);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_GameServerSteamAPIActivated(IServerGameDLL*)
{
    S2RDispatchListeners<void (*)()>(LISTENER_ON_STEAM_API_ACTIVATED);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_GameServerSteamAPIDeactivated(IServerGameDLL*)
{
    S2RDispatchListeners<void (*)()>(LISTENER_ON_STEAM_API_DEACTIVATED);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_PreFatalShutdown(const IServerGameDLL*)
{
    S2RDispatchListeners<void (*)()>(LISTENER_ON_PRE_FATAL_SHUTDOWN);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ServerHibernationUpdate(IServerGameDLL*, bool hibernating)
{
    S2RDispatchListeners<void (*)(bool)>(LISTENER_ON_SERVER_HIBERNATION_UPDATE, hibernating);
    return {KHook::Action::Ignore};
}

}  // namespace source2rust
