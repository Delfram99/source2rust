#pragma once

#include <ISmmPlugin.h>
#include <engine2/isource2server.h>
#include <engine2/networkgameserverbase.h>
#include <engine2/inetworkserverservice.h>
#include <engine2/ivengineserver2.h>
#include <engine2/serversideclient.h>

#include "core/entity_listener.hpp"
#include <array>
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
    void AllPluginsLoaded() override;

    bool IsClientConnected(int slot) const
    {
        return m_Clients[slot].connected;
    }

    bool IsClientInGame(int slot) const
    {
        return m_Clients[slot].inGame;
    }

    bool IsClientFake(int slot) const
    {
        return m_Clients[slot].fake;
    }

    const char* ClientLanguage(int slot) const;
    void QueryClientLanguage(int slot);

    void OnLevelInit(const char*, const char*, const char*, const char*, bool, bool) override;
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
    KHook::Return<void> Hook_ClientPutInServer(IServerGameClients*, CPlayerSlot slot, const char* pszName,
                                               ClientPutInServerType_t type, uint64 xuid);
    KHook::Return<void> Hook_ClientDisconnect(IServerGameClients*, CPlayerSlot slot, ENetworkDisconnectionReason reason,
                                              const char* pszName, uint64 xuid, const char* pszNetworkID);

    KHook::Return<void> Hook_ClientActive(IServerGameClients*, CPlayerSlot slot, bool loadGame, const char*, uint64);
    KHook::Return<void> Hook_ClientFullyConnect(IServerGameClients*, CPlayerSlot slot);
    KHook::Return<void> Hook_ClientSettingsChanged(IServerGameClients*, CPlayerSlot slot);
    KHook::Return<void> Hook_ClientVoice(IServerGameClients*, CPlayerSlot slot);
    KHook::Return<void> Hook_ClientSvcUserMessage(IServerGameClients*, CPlayerSlot slot, int type, uint32 size, const void* buffer);
    KHook::Return<bool> Hook_ClientConnect(IServerGameClients*, CPlayerSlot slot, const char* name, uint64 xuid, const char* networkId,
                                           bool, CBufferString* rejectReason);
    KHook::Return<void> Hook_PreWorldUpdate(IServerGameDLL*, bool simulating);
    KHook::Return<void> Hook_UpdateWhenNotInGame(IServerGameDLL*, float frameTime);
    KHook::Return<void> Hook_OnHostNameChanged(IServerGameDLL*, const char* hostname);
    KHook::Return<void> Hook_GameServerSteamAPIActivated(IServerGameDLL*);
    KHook::Return<void> Hook_GameServerSteamAPIDeactivated(IServerGameDLL*);
    KHook::Return<void> Hook_PreFatalShutdown(const IServerGameDLL*);
    KHook::Return<void> Hook_ServerHibernationUpdate(IServerGameDLL*, bool hibernating);
    KHook::Return<bool> Hook_ClientConnectPost(IServerGameClients*, CPlayerSlot slot, const char*, uint64, const char*, bool,
                                               CBufferString*);
    KHook::Return<void> Hook_ClientDisconnectPost(IServerGameClients*, CPlayerSlot slot, ENetworkDisconnectionReason reason, const char*,
                                                  uint64, const char*);
    KHook::Return<bool> Hook_SpawnServer(INetworkGameServer*, const char* mapName);
    KHook::Return<bool> Hook_ActivateServer(INetworkGameServer*);
    void UpdateClientListeners(bool simulating);
    bool InstallServerHooks(char* error, std::size_t maxlen);
    void RemoveServerHooks();

    KHook::Virtual<IServerGameDLL, void, bool, bool, bool> m_GameFrame;
    KHook::Virtual<INetworkServerService, void, const GameSessionConfiguration_t&, ISource2WorldSession*, const char*> m_StartupServer;
    KHook::Virtual<IServerGameClients, void, CPlayerSlot, const char*, uint64, const char*, const char*, bool> m_OnClientConnected;
    KHook::Virtual<IServerGameClients, void, CPlayerSlot, const char*, ClientPutInServerType_t, uint64> m_ClientPutInServer;
    KHook::Virtual<IServerGameClients, void, CPlayerSlot, ENetworkDisconnectionReason, const char*, uint64, const char*> m_ClientDisconnect;

    KHook::Virtual<IServerGameClients, void, CPlayerSlot, bool, const char*, uint64> m_ClientActive;
    KHook::Virtual<IServerGameClients, void, CPlayerSlot> m_ClientFullyConnect;
    KHook::Virtual<IServerGameClients, void, CPlayerSlot> m_ClientSettingsChanged;
    KHook::Virtual<IServerGameClients, void, CPlayerSlot> m_ClientVoice;
    KHook::Virtual<IServerGameClients, void, CPlayerSlot, int, uint32, const void*> m_ClientSvcUserMessage;
    KHook::Virtual<IServerGameClients, bool, CPlayerSlot, const char*, uint64, const char*, bool, CBufferString*> m_ClientConnect;
    KHook::Virtual<IServerGameDLL, void, bool> m_PreWorldUpdate;
    KHook::Virtual<IServerGameDLL, void, float> m_UpdateWhenNotInGame;
    KHook::Virtual<IServerGameDLL, void, const char*> m_OnHostNameChanged;
    KHook::Virtual<IServerGameDLL, void> m_GameServerSteamAPIActivated;
    KHook::Virtual<IServerGameDLL, void> m_GameServerSteamAPIDeactivated;
    KHook::Virtual<IServerGameDLL, void> m_PreFatalShutdown;
    KHook::Virtual<IServerGameDLL, void, bool> m_ServerHibernationUpdate;
    KHook::Virtual<INetworkGameServer, bool, const char*> m_SpawnServer;
    KHook::Virtual<INetworkGameServer, bool> m_ActivateServer;
    void* m_ServerTable = nullptr;
    bool m_LevelInitialized = false;
    bool m_ButtonsPolling = false;
    int m_PendingAuthentications = 0;

    struct ClientState
    {
        bool connected = false;
        bool pendingAuth = false;
        bool inGame = false;
        bool fake = false;
        bool languagePending = false;
        const char* language = nullptr;
        int32_t pawn = -1;
        uint64 buttons = 0;
    };

    std::array<ClientState, ABSOLUTE_PLAYER_LIMIT> m_Clients{};

    CEntityListener m_EntityListener;
    S2RHostApi m_hostApi{};
    S2RPlayerApi m_PlayerApi{};
    S2RListenerApi m_ListenerApi{};
    S2RSchemaApi m_schemaApi{};
    S2REventApi m_EventApi{};
    S2RCommandApi m_CommandApi{};
    S2RAdminApi m_AdminApi{};
    S2RConsoleApi m_ConsoleApi{};
    S2RTimerApi m_TimerApi{};
    S2RConVarApi m_ConVarApi{};
    S2REntityApi m_EntityApi{};
    S2RTransmitApi m_TransmitApi{};
    S2RUserMessageApi m_UserMessageApi{};
    S2REngineApi m_EngineApi{};
    S2RKeyValuesApi m_KeyValuesApi{};
    S2RCustomHudApi m_CustomHudApi{};
    S2RTraceApi m_TraceApi{};
    S2RNavMeshApi m_NavMeshApi{};
    S2RTranslationApi m_TranslationApi{};
    S2RMenuApi m_MenuApi{};
    S2RGameDataApi m_GameDataApi{};
    S2RInterfaceApi m_InterfaceApi{};
    S2RNativeFunctionApi m_NativeFunctionApi{};
    S2RTypedHookApi m_TypedHookApi{};
};

extern Source2RustPlugin gPlugin;

}  // namespace source2rust
