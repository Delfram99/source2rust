#pragma once

#include <ISmmPlugin.h>
#include <engine2/igameeventsystem.h>
#include <networksystem/inetworkserializer.h>
#include <networksystem/inetworkmessages.h>
#include <google/protobuf/message.h>
#include "rust_abi.hpp"

#include <networksystem/inetchannel.h>
#include <array>
#include <memory>
#include <unordered_map>
#include <vector>

namespace source2rust
{

class UserMessageManager
{
public:
    UserMessageManager();
    void Initialize();
    void Shutdown();
    uint64_t Create(const char* name);
    uint64_t CreateById(int32_t messageId);
    bool Destroy(uint64_t handle);
    bool Send(uint64_t handle);
    bool Hook(int32_t messageId, int32_t mode, bool incoming, S2RUserMessageCallback callback);
    bool Unhook(int32_t messageId, int32_t mode, bool incoming, S2RUserMessageCallback callback);
    void ClearPlugin(uintptr_t owner);
    void ConnectClient(int slot);
    void DisconnectClient(int slot);

    struct MessageContext
    {
        uint64_t handle = 0;
        uintptr_t owner = 0;
        INetworkMessageInternal* type = nullptr;
        CNetMessage* data = nullptr;
        uint64 recipients = 0;
        NetChannelBufType_t buffer = BUF_RELIABLE;
        bool readOnly = false;
        bool postDispatched = false;
        MessageContext* previous = nullptr;
        int sender = -1;

        google::protobuf::Message& Proto() const
        {
            return *static_cast<google::protobuf::Message*>(data->AsProto());
        }
    };

    MessageContext* Find(uint64_t handle, bool writing = false);

private:
    struct ClientFilter final : INetworkMessageProcessingPreFilter
    {
        int slot = -1;
        INetChannel* channel = nullptr;
        bool FilterMessage(const CNetMessage* data, INetChannel* channel) override;
    };

    struct OwnedMessage : MessageContext
    {
        ~OwnedMessage();
    };

    struct Subscription
    {
        uintptr_t owner;
        int32_t mode;
        S2RUserMessageCallback callback;
        bool operator==(const Subscription&) const = default;
    };

    using Subscriptions = std::vector<Subscription>;
    using PostEvent = void (IGameEventSystem::*)(CSplitScreenSlot, bool, int, const uint64*, INetworkMessageInternal*, const CNetMessage*,
                                                 unsigned long, NetChannelBufType_t);
    static constexpr PostEvent kPostEvent = &IGameEventSystem::PostEventAbstract;

    uint64_t NextHandle();
    uint64_t Create(INetworkMessageInternal* type);
    int32_t Dispatch(MessageContext& message, int32_t mode);
    static KHook::Return<void> Hook_ChannelShutdown(INetChannel* channel, ENetworkDisconnectionReason reason);
    static KHook::Return<void> Hook_PostEvent(IGameEventSystem* system, CSplitScreenSlot slot, bool localOnly, int clientCount,
                                              const uint64* clients, INetworkMessageInternal* type, const CNetMessage* data,
                                              unsigned long size, NetChannelBufType_t buffer);
    static KHook::Return<void> Hook_PostEventPost(IGameEventSystem*, CSplitScreenSlot, bool, int clientCount, const uint64* clients,
                                                  INetworkMessageInternal* type, const CNetMessage* data, unsigned long,
                                                  NetChannelBufType_t buffer);

    KHook::Virtual<IGameEventSystem, void, CSplitScreenSlot, bool, int, const uint64*, INetworkMessageInternal*, const CNetMessage*,
                   unsigned long, NetChannelBufType_t>
        m_PostEvent;
    KHook::Virtual<INetChannel, void, ENetworkDisconnectionReason> m_ChannelShutdown;
    using SubscriptionMap = std::unordered_map<int, std::shared_ptr<const Subscriptions>>;
    std::array<SubscriptionMap, 2> m_Subscriptions;
    std::array<ClientFilter, ABSOLUTE_PLAYER_LIMIT> m_ClientFilters;
    std::unordered_map<uint64_t, std::unique_ptr<OwnedMessage>> m_Messages;
    MessageContext* m_Current = nullptr;
    uint64_t m_NextHandle = 1;
};

extern UserMessageManager g_UserMessages;

}  // namespace source2rust
