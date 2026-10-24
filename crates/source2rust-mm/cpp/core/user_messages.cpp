#include "user_messages.hpp"

#include "dispatch.hpp"
#include <engine2/ivengineserver2.h>
#include <engine2/inetworkserverservice.h>
#include <engine2/networkgameserverbase.h>
#include <engine2/serversideclientbase.h>
#include <interfaces/interfaces.h>
#include "../natives/console.hpp"
#include <networksystem/inetworkmessages.h>
#include <algorithm>

namespace source2rust
{
namespace
{
INetworkMessageInternal* FindMessage(const char* name)
{
    if (!name || !*name || !g_pNetworkMessages)
        return nullptr;
    return g_pNetworkMessages->FindNetworkMessagePartial(name);
}

uint64 RecipientMask(int clientCount, const uint64* clients)
{
    if (clients)
        return *clients;
    return clientCount == -1 ? ~uint64{0} : 0;
}
}  // namespace

UserMessageManager g_UserMessages;

UserMessageManager::UserMessageManager()
    : m_PostEvent(kPostEvent, &UserMessageManager::Hook_PostEvent, &UserMessageManager::Hook_PostEventPost),
      m_ChannelShutdown(&INetChannel::Shutdown, &UserMessageManager::Hook_ChannelShutdown, nullptr)
{
}

void UserMessageManager::Initialize()
{
    m_PostEvent.Add(g_pGameEventSystem);
    if (auto* server = g_pNetworkServerService->GetIGameServer())
        for (auto* client : server->m_Clients)
            if (client && client->IsConnected())
                ConnectClient(client->GetPlayerSlot().Get());
}

void UserMessageManager::Shutdown()
{
    m_PostEvent.Remove(g_pGameEventSystem);
    for (int slot = 0; slot < ABSOLUTE_PLAYER_LIMIT; ++slot)
        DisconnectClient(slot);
    for (auto& subscriptions : m_Subscriptions)
        subscriptions.clear();
    m_Messages.clear();
}

void UserMessageManager::ConnectClient(int slot)
{
    if (slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT || g_pEngineServer->GetPlayerUserId(CPlayerSlot(slot)).Get() == -1)
        return;

    auto* channel = static_cast<INetChannel*>(g_pEngineServer->GetPlayerNetInfo(CPlayerSlot(slot)));
    auto& filter = m_ClientFilters[slot];
    if (filter.channel == channel)
        return;

    DisconnectClient(slot);
    filter.slot = slot;
    filter.channel = channel;
    if (channel)
    {
        m_ChannelShutdown.Add(channel);
        channel->InstallMessageFilter(&filter);
    }
}

void UserMessageManager::DisconnectClient(int slot)
{
    if (slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT)
        return;

    auto& filter = m_ClientFilters[slot];
    if (filter.channel)
    {
        filter.channel->UninstallMessageFilter(&filter);
        m_ChannelShutdown.Remove(filter.channel);
    }
    filter.channel = nullptr;
}

KHook::Return<void> UserMessageManager::Hook_ChannelShutdown(INetChannel* channel, ENetworkDisconnectionReason)
{
    // Full server shutdown can destroy channels without a game-DLL ClientDisconnect callback.
    // Detach while the channel is still alive, before the engine frees its filters.
    auto& manager = g_UserMessages;
    for (auto& filter : manager.m_ClientFilters)
        if (filter.channel == channel)
            manager.DisconnectClient(filter.slot);
    return {KHook::Action::Ignore};
}

bool UserMessageManager::ClientFilter::FilterMessage(const CNetMessage* data, INetChannel*)
{
    auto& manager = g_UserMessages;
    if (!data || manager.m_Subscriptions[1].empty())
        return false;

    auto* type = data->GetNetMessage();
    if (!type || !manager.m_Subscriptions[1].contains(type->GetNetMessageInfo()->m_MessageId))
        return false;

    MessageContext message;
    message.handle = manager.NextHandle();
    if (!message.handle)
        return false;
    message.type = type;
    message.data = const_cast<CNetMessage*>(data);
    message.sender = slot;
    message.previous = manager.m_Current;
    manager.m_Current = &message;
    const auto action = manager.Dispatch(message, EVENT_HOOK_PRE);
    manager.m_Current = message.previous;

    // Never pass a protobuf with missing required fields into the engine decoder.
    return action >= HOOK_HANDLED || !message.Proto().IsInitialized();
}

UserMessageManager::OwnedMessage::~OwnedMessage()
{
    if (data)
        g_pNetworkMessages->DeallocateNetMessageAbstract(type, data);
}

uint64_t UserMessageManager::NextHandle()
{
    if (!m_NextHandle)
        return 0;
    return m_NextHandle++;
}

uint64_t UserMessageManager::Create(const char* name)
{
    return Create(FindMessage(name));
}

uint64_t UserMessageManager::CreateById(int32_t messageId)
{
    if (messageId < 0 || !g_pNetworkMessages)
        return 0;
    return Create(g_pNetworkMessages->FindNetworkMessageById(messageId));
}

uint64_t UserMessageManager::Create(INetworkMessageInternal* type)
{
    const auto owner = s2r_plugin_get_active();
    if (!type || !s2r_plugin_can_register(owner))
        return 0;

    auto message = std::make_unique<OwnedMessage>();
    message->handle = NextHandle();
    message->owner = owner;
    message->type = type;
    message->data = type->AllocateMessage();
    if (!message->handle || !message->data)
        return 0;
    const auto handle = message->handle;
    m_Messages.emplace(handle, std::move(message));
    return handle;
}

bool UserMessageManager::Destroy(uint64_t handle)
{
    const auto found = m_Messages.find(handle);
    if (found == m_Messages.end() || found->second->owner != s2r_plugin_get_active())
        return false;
    m_Messages.erase(found);
    return true;
}

bool UserMessageManager::Send(uint64_t handle)
{
    const auto found = m_Messages.find(handle);
    if (found == m_Messages.end() || found->second->owner != s2r_plugin_get_active())
        return false;

    auto message = std::move(found->second);
    m_Messages.erase(found);

    if (!message->Proto().IsInitialized())
        return false;

    g_pGameEventSystem->PostEventAbstract(CSplitScreenSlot(-1), false, ABSOLUTE_PLAYER_LIMIT, &message->recipients,
                                         message->type, message->data, 0, message->buffer);
    return true;
}

UserMessageManager::MessageContext* UserMessageManager::Find(uint64_t handle, bool writing)
{
    const auto owner = s2r_plugin_get_active();
    for (auto* context = m_Current; context; context = context->previous)
        if (context->handle == handle)
            return context->owner == owner && (!writing || !context->readOnly) ? context : nullptr;

    const auto found = m_Messages.find(handle);
    return found != m_Messages.end() && found->second->owner == owner ? found->second.get() : nullptr;
}

bool UserMessageManager::Hook(int32_t messageId, int32_t mode, bool incoming, S2RUserMessageCallback callback)
{
    const auto owner = s2r_plugin_get_active();
    if (messageId < 0 || !s2r_plugin_can_register(owner) || !callback || (mode != EVENT_HOOK_PRE && mode != EVENT_HOOK_POST) || (incoming && mode != EVENT_HOOK_PRE))
        return false;

    auto& current = m_Subscriptions[incoming][messageId];
    auto subscriptions = current ? std::make_shared<Subscriptions>(*current) : std::make_shared<Subscriptions>();
    const Subscription entry{owner, mode, callback};

    if (std::find(subscriptions->begin(), subscriptions->end(), entry) != subscriptions->end())
        return false;

    subscriptions->push_back(entry);
    current = std::move(subscriptions);

    return true;
}

bool UserMessageManager::Unhook(int32_t messageId, int32_t mode, bool incoming, S2RUserMessageCallback callback)
{
    auto& entries = m_Subscriptions[incoming];
    const auto found = entries.find(messageId);
    if (found == entries.end())
        return false;

    auto subscriptions = std::make_shared<Subscriptions>(*found->second);
    if (!std::erase(*subscriptions, Subscription{s2r_plugin_get_active(), mode, callback}))
        return false;

    if (subscriptions->empty())
        entries.erase(found);
    else
        found->second = std::move(subscriptions);

    return true;
}

void UserMessageManager::ClearPlugin(uintptr_t owner)
{
    for (auto& entries : m_Subscriptions)
        for (auto it = entries.begin(); it != entries.end();)
        {
            auto subscriptions = std::make_shared<Subscriptions>(*it->second);
            std::erase_if(*subscriptions, [owner](const auto& entry) { return entry.owner == owner; });
            if (subscriptions->empty())
                it = entries.erase(it);
            else
                (it++)->second = std::move(subscriptions);
        }

    std::erase_if(m_Messages, [owner](const auto& entry) { return entry.second->owner == owner; });
}

int32_t UserMessageManager::Dispatch(MessageContext& message, int32_t mode)
{
    const auto id = message.type->GetNetMessageInfo()->m_MessageId;
    auto& entries = m_Subscriptions[message.sender >= 0];
    const auto found = entries.find(id);
    if (found == entries.end())
        return HOOK_CONTINUE;

    const auto snapshot = found->second;
    int32_t result = HOOK_CONTINUE;

    for (const auto& subscription : *snapshot)
    {
        if (subscription.mode != mode)
            continue;

        const auto current = entries.find(id);
        if (current == entries.end())
            break;

        if (current->second != snapshot &&
            std::find(current->second->begin(), current->second->end(), subscription) == current->second->end())
            continue;

        ActivePluginScope scope(subscription.owner);

        message.owner = subscription.owner;
        const auto action = subscription.callback(message.handle);
        message.owner = 0;

        result = (std::max)(result, action);

        if (mode == EVENT_HOOK_PRE && action >= HOOK_STOP)
            break;
    }
    return result;
}

KHook::Return<void> UserMessageManager::Hook_PostEvent(IGameEventSystem* system, CSplitScreenSlot slot, bool localOnly,
                                                     int clientCount, const uint64* clients, INetworkMessageInternal* type,
                                                     const CNetMessage* data, unsigned long size, NetChannelBufType_t buffer)
{
    auto& manager = g_UserMessages;
    if (!manager.m_Current && !manager.m_Subscriptions[0].contains(type->GetNetMessageInfo()->m_MessageId))
        return {KHook::Action::Ignore};

    const uint64 recipients = RecipientMask(clientCount, clients);
    MessageContext message{manager.NextHandle(), 0, type, const_cast<CNetMessage*>(data), recipients, buffer,
                           false, false, manager.m_Current};
    manager.m_Current = &message;
    const auto action = manager.Dispatch(message, EVENT_HOOK_PRE);

    const bool changedRecipients = message.recipients != recipients;
    const auto hookAction = action >= HOOK_HANDLED ? KHook::Action::Supersede : KHook::Action::Ignore;
    const auto result = KHook::Recall(kPostEvent, KHook::Return<void>{hookAction}, system, slot, localOnly,
                                      changedRecipients ? ABSOLUTE_PLAYER_LIMIT : clientCount,
                                      changedRecipients ? &message.recipients : clients, type, data, size, message.buffer);
    manager.m_Current = message.previous;

    return result;
}

KHook::Return<void> UserMessageManager::Hook_PostEventPost(IGameEventSystem*, CSplitScreenSlot, bool, int clientCount,
                                                         const uint64* clients, INetworkMessageInternal* type,
                                                         const CNetMessage* data, unsigned long, NetChannelBufType_t buffer)
{
    auto& manager = g_UserMessages;
    auto* message = manager.m_Current;

    if (message && message->sender < 0 && !message->postDispatched)
    {
        message->postDispatched = true;
        if (!KHook::WasOriginalFunctionSkipped())
        {
            message->readOnly = true;
            message->type = type;
            message->data = const_cast<CNetMessage*>(data);
            message->recipients = RecipientMask(clientCount, clients);
            message->buffer = buffer;
            manager.Dispatch(*message, EVENT_HOOK_POST);
        }
    }

    return {KHook::Action::Ignore};
}

}  // namespace source2rust
