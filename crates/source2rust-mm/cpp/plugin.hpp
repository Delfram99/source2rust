#pragma once

#include <ISmmPlugin.h>
#include "core/typed_hooks.hpp"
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

    static bool NativeCallsIdle();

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

    KHook::Return<void> Hook_GameFrame(IServerGameDLL*, bool simulating, bool, bool);
    KHook::Return<void> Hook_GameFramePost(IServerGameDLL*, bool simulating, bool bFirstTick, bool bLastTick);
    KHook::Return<void> Hook_LogPrint(IVEngineServer2*, const char* message);
    KHook::Return<void> Hook_StartupServer(INetworkServerService*, const GameSessionConfiguration_t& config, ISource2WorldSession* pSession, const char* pszMapName);
    KHook::Return<void> Hook_OnClientConnected(IServerGameClients*, CPlayerSlot slot, const char* pszName, uint64 xuid, const char* pszNetworkID, const char* pszAddress,
                                               bool bFakePlayer);
    KHook::Return<void> Hook_ClientPutInServer(IServerGameClients*, CPlayerSlot slot, const char* pszName, ClientPutInServerType_t type, uint64 xuid);
    KHook::Return<void> Hook_ClientDisconnect(IServerGameClients*, CPlayerSlot slot, ENetworkDisconnectionReason reason, const char* pszName, uint64 xuid,
                                              const char* pszNetworkID);

    KHook::Return<void> Hook_ClientActive(IServerGameClients*, CPlayerSlot slot, bool loadGame, const char*, uint64);
    KHook::Return<void> Hook_ClientFullyConnect(IServerGameClients*, CPlayerSlot slot);
    KHook::Return<void> Hook_ClientSettingsChanged(IServerGameClients*, CPlayerSlot slot);
    KHook::Return<void> Hook_ClientVoice(IServerGameClients*, CPlayerSlot slot);
    KHook::Return<void> Hook_ClientSvcUserMessage(IServerGameClients*, CPlayerSlot slot, int type, uint32 size, const void* buffer);
    KHook::Return<bool> Hook_ClientConnect(IServerGameClients*, CPlayerSlot slot, const char* name, uint64 xuid, const char* networkId, bool, CBufferString* rejectReason);
    KHook::Return<void> Hook_PreWorldUpdate(IServerGameDLL*, bool simulating);
    KHook::Return<void> Hook_UpdateWhenNotInGame(IServerGameDLL*, float frameTime);
    KHook::Return<void> Hook_OnHostNameChanged(IServerGameDLL*, const char* hostname);
    KHook::Return<void> Hook_GameServerSteamAPIActivated(IServerGameDLL*);
    KHook::Return<void> Hook_GameServerSteamAPIDeactivated(IServerGameDLL*);
    KHook::Return<void> Hook_PreFatalShutdown(const IServerGameDLL*);
    KHook::Return<void> Hook_ServerHibernationUpdate(IServerGameDLL*, bool hibernating);
    KHook::Return<bool> Hook_ClientConnectPost(IServerGameClients*, CPlayerSlot slot, const char*, uint64, const char*, bool, CBufferString*);
    KHook::Return<void> Hook_ClientDisconnectPost(IServerGameClients*, CPlayerSlot slot, ENetworkDisconnectionReason reason, const char*, uint64, const char*);
    KHook::Return<bool> Hook_SpawnServer(INetworkGameServer*, const char* mapName);
    KHook::Return<bool> Hook_ActivateServer(INetworkGameServer*);
    static void UpdatePluginsAndConVars();
    void UpdateClientListeners(bool simulating);
    void ClearClientState(int slot);
    bool InstallServerHooks(char* error, std::size_t maxlen);
    void RemoveServerHooks();

    PluginHook<IServerGameDLL, void, bool, bool, bool> m_GameFrame;
    PluginHook<IVEngineServer2, void, const char*> m_LogPrint;
    PluginHook<INetworkServerService, void, const GameSessionConfiguration_t&, ISource2WorldSession*, const char*> m_StartupServer;
    PluginHook<IServerGameClients, void, CPlayerSlot, const char*, uint64, const char*, const char*, bool> m_OnClientConnected;
    PluginHook<IServerGameClients, void, CPlayerSlot, const char*, ClientPutInServerType_t, uint64> m_ClientPutInServer;
    PluginHook<IServerGameClients, void, CPlayerSlot, ENetworkDisconnectionReason, const char*, uint64, const char*> m_ClientDisconnect;

    PluginHook<IServerGameClients, void, CPlayerSlot, bool, const char*, uint64> m_ClientActive;
    PluginHook<IServerGameClients, void, CPlayerSlot> m_ClientFullyConnect;
    PluginHook<IServerGameClients, void, CPlayerSlot> m_ClientSettingsChanged;
    PluginHook<IServerGameClients, void, CPlayerSlot> m_ClientVoice;
    PluginHook<IServerGameClients, void, CPlayerSlot, int, uint32, const void*> m_ClientSvcUserMessage;
    PluginHook<IServerGameClients, bool, CPlayerSlot, const char*, uint64, const char*, bool, CBufferString*> m_ClientConnect;
    PluginHook<IServerGameDLL, void, bool> m_PreWorldUpdate;
    PluginHook<IServerGameDLL, void, float> m_UpdateWhenNotInGame;
    PluginHook<IServerGameDLL, void, const char*> m_OnHostNameChanged;
    PluginHook<IServerGameDLL, void> m_GameServerSteamAPIActivated;
    PluginHook<IServerGameDLL, void> m_GameServerSteamAPIDeactivated;
    PluginHook<IServerGameDLL, void> m_PreFatalShutdown;
    PluginHook<IServerGameDLL, void, bool> m_ServerHibernationUpdate;
    PluginHook<INetworkGameServer, bool, const char*> m_SpawnServer;
    PluginHook<INetworkGameServer, bool> m_ActivateServer;
    void* m_ServerTable = nullptr;
    bool m_LevelInitialized = false;
    bool m_HadGameFrame = false;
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
    RSHostApi m_hostApi{};
    RSPlayerApi m_PlayerApi{};
    RSListenerApi m_ListenerApi{};
    RSSchemaApi m_schemaApi{};
    RSEventApi m_EventApi{};
    RSCommandApi m_CommandApi{};
    RSAdminApi m_AdminApi{};
    RSConsoleApi m_ConsoleApi{};
    RSTimerApi m_TimerApi{};
    RSConVarApi m_ConVarApi{};
    RSEntityApi m_EntityApi{};
    RSTransmitApi m_TransmitApi{};
    RSUserMessageApi m_UserMessageApi{};
    RSEngineApi m_EngineApi{};
    RSKeyValuesApi m_KeyValuesApi{};
    RSCustomHudApi m_CustomHudApi{};
    RSTraceApi m_TraceApi{};
    RSNavMeshApi m_NavMeshApi{};
    RSTranslationApi m_TranslationApi{};
    RSMenuApi m_MenuApi{};
    RSGameDataApi m_GameDataApi{};
    RSInterfaceApi m_InterfaceApi{};
    RSNativeFunctionApi m_NativeFunctionApi{};
    RSTypedHookApi m_TypedHookApi{};
};

extern Source2RustPlugin gPlugin;

}  // namespace source2rust
