#pragma once

#include <ISmmPlugin.h>
#include <eiface.h>
#include <iserver.h>

#include "core/entity_listener.hpp"
#include "rust_abi.hpp"
#include "version_gen.hpp"

#if __cplusplus < 202002L
#error Source2Rust requires C++20 or newer
#endif

PLUGIN_GLOBALVARS();

namespace source2rust
{

class Source2RustPlugin final : public ISmmPlugin, public IMetamodListener
{
public:
    Source2RustPlugin();

    bool Load(PluginId id, ISmmAPI* ismm, char* error, size_t maxlen, bool late) override;
    bool Unload(char* error, size_t max_length) override;
    void OnLevelShutdown() override;

    const char* GetAuthor() override
    {
        return PLUGIN_AUTHOR;
    }

    const char* GetName() override
    {
        return PLUGIN_NAME;
    }

    const char* GetDescription() override
    {
        return PLUGIN_DESCRIPTION;
    }

    const char* GetURL() override
    {
        return PLUGIN_URL;
    }

    const char* GetLicense() override
    {
        return PLUGIN_LICENSE;
    }

    const char* GetVersion() override
    {
        return PLUGIN_VERSION;
    }

    const char* GetDate() override
    {
        return __DATE__;
    }

    const char* GetLogTag() override
    {
        return PLUGIN_LOG_TAG;
    }

private:
    void InitializeHostApi();
    static const void* GetInterface(const char* name, int version) noexcept;

    void InstallHooks();
    void RemoveHooks();
    void AddEntityListener();
    void RemoveEntityListener();

    KHook::Return<void> Hook_GameFrame(IServerGameDLL*, bool simulating, bool bFirstTick, bool bLastTick);
    KHook::Return<void> Hook_StartupServer(INetworkServerService*, const GameSessionConfiguration_t& config, ISource2WorldSession* pSession,
                                           const char* pszMapName);
    KHook::Return<void> Hook_OnClientConnected(IServerGameClients*, CPlayerSlot slot, const char* pszName, uint64 xuid,
                                               const char* pszNetworkID, const char* pszAddress, bool bFakePlayer);
    KHook::Return<void> Hook_ClientPutInServer(IServerGameClients*, CPlayerSlot slot, const char* pszName, int type, uint64 xuid);
    KHook::Return<void> Hook_ClientDisconnect(IServerGameClients*, CPlayerSlot slot, ENetworkDisconnectionReason reason,
                                              const char* pszName, uint64 xuid, const char* pszNetworkID);

    KHook::Virtual<IServerGameDLL, void, bool, bool, bool> m_GameFrame;
    KHook::Virtual<INetworkServerService, void, const GameSessionConfiguration_t&, ISource2WorldSession*, const char*> m_StartupServer;
    KHook::Virtual<IServerGameClients, void, CPlayerSlot, const char*, uint64, const char*, const char*, bool> m_OnClientConnected;
    KHook::Virtual<IServerGameClients, void, CPlayerSlot, const char*, int, uint64> m_ClientPutInServer;
    KHook::Virtual<IServerGameClients, void, CPlayerSlot, ENetworkDisconnectionReason, const char*, uint64, const char*> m_ClientDisconnect;

    CEntityListener m_EntityListener;
    S2RHostApi m_hostApi{};
    S2RPlayerApi m_PlayerApi{};
    S2RListenerApi m_ListenerApi{};
    S2RSchemaApi m_schemaApi{};
    S2REventApi m_EventApi{};
    S2RCommandApi m_CommandApi{};
    S2RConsoleApi m_ConsoleApi{};
    S2RTimerApi m_TimerApi{};
    S2RConVarApi m_ConVarApi{};
    S2REntityApi m_EntityApi{};
};

extern Source2RustPlugin gPlugin;

}  // namespace source2rust
