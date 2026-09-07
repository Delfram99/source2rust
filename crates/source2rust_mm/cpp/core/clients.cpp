#include "../plugin.hpp"

#include "dispatch.hpp"

namespace source2rust
{

KHook::Return<void> Source2RustPlugin::Hook_OnClientConnected(IServerGameClients*, CPlayerSlot slot, const char* pszName, uint64 xuid,
                                                              const char* pszNetworkID, const char* pszAddress, bool bFakePlayer)
{
    S2RDispatchListeners<void (*)(int32_t, const char*, uint64_t, const char*, const char*, bool)>(
        LISTENER_ON_CLIENT_CONNECTED, slot.Get(), pszName, xuid, pszNetworkID, pszAddress, bFakePlayer);

    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ClientPutInServer(IServerGameClients*, CPlayerSlot slot, const char* pszName, int type,
                                                              uint64 xuid)
{
    S2RDispatchListeners<void (*)(int32_t, const char*, int32_t, uint64_t)>(LISTENER_ON_CLIENT_PUT_IN_SERVER, slot.Get(), pszName, type,
                                                                            xuid);

    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ClientDisconnect(IServerGameClients*, CPlayerSlot slot, ENetworkDisconnectionReason reason,
                                                             const char* pszName, uint64 xuid, const char* pszNetworkID)
{
    S2RDispatchListeners<void (*)(int32_t, int32_t, const char*, uint64_t, const char*)>(
        LISTENER_ON_CLIENT_DISCONNECT, slot.Get(), static_cast<int32_t>(reason), pszName, xuid, pszNetworkID);

    return {KHook::Action::Ignore};
}

}  // namespace source2rust
