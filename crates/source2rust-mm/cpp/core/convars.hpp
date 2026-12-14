#pragma once

#include <ISmmPlugin.h>
#include <tier0/convar.h>
#include <engine2/serversideclient.h>
#include "rust_abi.hpp"

#include <chrono>
#include <map>
#include <memory>
#include <string>
#include <variant>
#include <vector>

class CServerSideClient;
class CCLCMsg_RespondCvarValue;
class CNETMsg_SetConVar;
struct NetMessageInfo_t;
template <typename T>
class CNetMessagePB;

namespace source2rust
{

class ConVarManager
{
public:
    using Value = std::variant<bool, int32_t, float, std::string, Vector>;

    ~ConVarManager();
    bool Initialize(char* error, std::size_t maxlen);
    void Shutdown();
    void UnlockConVars();
    void UnlockConCommands();
    void Update();
    void ClearPlugin(uintptr_t owner);
    void ClearClient(int32_t slot);
    void ClearQueries();

    ConVarRefAbstract* Get(uint64_t handle);
    uint64_t Find(const char* name);
    uint64_t Create(const char* name, const char* description, EConVarType type, const CVValue_t& value, uint64_t flags, const CVValue_t* min = nullptr,
                    const CVValue_t* max = nullptr);
    bool Set(uint64_t handle, const char* value);
    bool QueueSet(uint64_t handle, Value value);
    uintptr_t Hook(uint64_t handle, RSConVarChangeCallback callback, void* data, RSConVarDrop release);
    uintptr_t HookGlobal(RSNativeConVarCallback callback, void* data, RSConVarDrop release);
    bool Unhook(uintptr_t id);
    bool Query(int32_t slot, const char* name, RSConVarQueryCallback callback, void* data, RSConVarDrop release);
    bool QueryClientLanguage(int32_t slot, RSConVarQueryCallback callback);
    bool Replicate(int32_t slot, const char* const* names, const char* const* values, uint32_t count);

private:
    bool StartQuery(int32_t slot, const char* name, RSConVarQueryCallback callback, void* data, RSConVarDrop release, uintptr_t owner);

    struct Callback
    {
        uintptr_t owner;
        void* data;
        RSConVarDrop release;
        bool active = true;
        ~Callback();
    };

    struct Change : Callback
    {
        uint64_t handle;
        RSConVarChangeCallback call;
        RSNativeConVarCallback globalCall = nullptr;
    };

    struct QueryRequest : Callback
    {
        int32_t slot;
        std::string name;
        RSConVarQueryCallback call;
        std::chrono::steady_clock::time_point deadline;

        void Cancel() const;
    };

    struct PendingValue
    {
        uintptr_t owner;
        uint64_t handle;
        int timesChanged;
        Value value;
    };

    struct UnlockedEntry
    {
        std::string name;
        uint16_t index;
        uint64_t flags;
    };

    static void OnChanged(ConVarRefAbstract* ref, CSplitScreenSlot, const char* value, const char* oldValue, ConVarUserInfoSet_t*);
    KHook::Return<bool> OnResponse(CServerSideClient* client, const CNetMessagePB<CCLCMsg_RespondCvarValue>& message);

    std::map<uint64_t, ConVarRefAbstract> m_ConVars;
    std::vector<std::shared_ptr<ConVarRefAbstract>> m_Created;
    std::map<uintptr_t, std::shared_ptr<Change>> m_Changes;
    std::map<int32_t, std::shared_ptr<QueryRequest>> m_Queries;
    std::vector<PendingValue> m_PendingValues;
    std::vector<UnlockedEntry> m_UnlockedConVars;
    std::vector<UnlockedEntry> m_UnlockedConCommands;
    uintptr_t m_NextHook = 1;
    uint32_t m_NextCookie = 0;
    std::unique_ptr<KHook::Virtual<CServerSideClient, bool, const CNetMessagePB<CCLCMsg_RespondCvarValue>&>> m_ResponseHook;
    NetMessageInfo_t* m_ReplicationType = nullptr;
    std::unique_ptr<CNetMessagePB<CNETMsg_SetConVar>> m_ReplicationMessage;
    bool m_Initialized = false;
    bool m_CancellingQueries = false;
};

extern ConVarManager g_ConVars;

}  // namespace source2rust
