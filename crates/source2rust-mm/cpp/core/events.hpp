#pragma once

#include <ISmmPlugin.h>
#include "typed_hooks.hpp"
#include <igameevents.h>

#include "rust_abi.hpp"

#include <cstdint>
#include <map>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

namespace source2rust
{

class EventManager final : public IGameEventListener2
{
public:
    using StartupFiles = std::vector<std::pair<std::string, bool>>;

    EventManager();
    bool Initialize(bool late, char* error, std::size_t maxlen);
    StartupFiles TakeStartupFiles();
    void Shutdown();
    bool Hook(const char* name, int32_t mode, RSEventCallback callback);
    bool Unhook(const char* name, int32_t mode, RSEventCallback callback);
    void ClearPlugin(uintptr_t pluginId);

    IGameEvent* Create(const char* name, bool force);
    bool Fire(IGameEvent* event, bool dontBroadcast);
    bool Cancel(IGameEvent* event);
    bool FireToClient(IGameEvent* event, int32_t slot);
    int LoadFromFile(const char* path, bool searchAll);

    IGameEventManager2* GetManager() const
    {
        return m_Manager;
    }

    void FireGameEvent(IGameEvent*) override
    {
    }

private:
    struct Subscription
    {
        uintptr_t owner;
        int32_t mode;
        RSEventCallback callback;
        bool operator==(const Subscription&) const = default;
    };

    using Subscriptions = std::vector<Subscription>;

    struct PendingEvent
    {
        IGameEvent* copy;
        RSEventContext context;
    };

    bool AddListener(const char* name);
    void BindManager(IGameEventManager2* manager);
    void RegisterListeners();
    bool TakeOwned(IGameEvent* event);
    Subscriptions& EditSubscriptions(std::shared_ptr<Subscriptions>& subscriptions);
    int32_t Dispatch(IGameEvent* event, RSEventContext& context, int32_t mode);
    KHook::Return<bool> Hook_InitPre(IGameEventManager2* manager);
    KHook::Return<bool> Hook_Init(IGameEventManager2* manager);
    KHook::Return<int> Hook_LoadEventsFromFilePost(IGameEventManager2*, const char* filename, bool searchAll);
    KHook::Return<bool> Hook_FireEvent(IGameEventManager2*, IGameEvent* event, bool dontBroadcast);
    KHook::Return<bool> Hook_FireEventPost(IGameEventManager2*, IGameEvent*, bool);

    IGameEventManager2* m_Manager = nullptr;
    IGameEventListener2* (*m_GetClientListener)(CPlayerSlot) = nullptr;
    std::unique_ptr<KHook::Function<bool, IGameEventManager2*>> m_InitHook;
    PluginHook<IGameEventManager2, bool, IGameEvent*, bool> m_FireHook;
    PluginHook<IGameEventManager2, int, const char*, bool> m_LoadEventsHook;
    std::map<std::string, std::shared_ptr<Subscriptions>, std::less<>> m_Subscriptions;
    uint64_t m_SubscriptionRevision = 0;
    std::map<IGameEvent*, uintptr_t> m_OwnedEvents;
    std::vector<PendingEvent> m_Pending;
    std::optional<StartupFiles> m_StartupFiles;
};

extern EventManager g_Events;

}  // namespace source2rust
