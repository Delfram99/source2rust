#include "../plugin.hpp"

#include "dispatch.hpp"
#include "convars.hpp"

namespace source2rust
{

KHook::Return<void> Source2RustPlugin::Hook_OnClientConnected(IServerGameClients*, CPlayerSlot slot, const char*, uint64, const char*,
                                                              const char*, bool)
{
    S2RDispatchListeners<void (*)(int32_t)>(LISTENER_ON_CLIENT_CONNECTED, slot.Get());

    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ClientPutInServer(IServerGameClients*, CPlayerSlot slot, const char*, int, uint64)
{
    S2RDispatchListeners<void (*)(int32_t)>(LISTENER_ON_CLIENT_PUT_IN_SERVER, slot.Get());

    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ClientDisconnect(IServerGameClients*, CPlayerSlot slot, ENetworkDisconnectionReason reason,
                                                             const char*, uint64, const char*)
{
    S2RDispatchListeners<void (*)(int32_t, int32_t)>(LISTENER_ON_CLIENT_DISCONNECT, slot.Get(), static_cast<int32_t>(reason));
    g_ConVars.ClearClient(slot.Get());

    return {KHook::Action::Ignore};
}

}  // namespace source2rust
