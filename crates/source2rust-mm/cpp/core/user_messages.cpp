#include "user_messages.hpp"

#include "dispatch.hpp"
#include "utils/module.hpp"
#include "../natives/console.hpp"
#include <cstrike15_usermessages.pb.h>
#include <engine2/ivengineserver2.h>
#include <engine2/inetworkserverservice.h>
#include <engine2/networkgameserverbase.h>
#include <engine2/serversideclientbase.h>
#include <interfaces/interfaces.h>
#include <netmessages.pb.h>
#include <networkbasetypes.pb.h>
#include <networksystem/inetworkmessages.h>
#include <usermessages.pb.h>
#include <algorithm>
#include <string>
#include <utility>

namespace source2rust
{
namespace
{
thread_local bool g_OnGameThread = false;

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
    g_OnGameThread = true;
    m_PostEvent.Add(g_pGameEventSystem);
    if (auto* server = g_pNetworkServerService->GetIGameServer())
        for (auto* client : server->m_Clients)
            if (client && client->IsConnected())
                ConnectClient(client->GetPlayerSlot().Get());
}

void UserMessageManager::Shutdown()
{
    g_OnGameThread = false;
    m_DirectHook.reset();
    m_PostEvent.Detach();
    for (int slot = 0; slot < ABSOLUTE_PLAYER_LIMIT; ++slot)
        DisconnectClient(slot);
    m_ChannelShutdown.Detach();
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

KHook::Return<void> UserMessageManager::Hook_ChannelShutdown(INetChannel* channel, ENetworkDisconnectionReason, const char*)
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
    if (!g_OnGameThread || !data || manager.m_Subscriptions[1].empty())
        return false;

    auto* type = data->GetNetMessage();
    if (!type || !manager.m_Subscriptions[1].contains(type->GetMessageId()))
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
    delete data;
}

uint64_t UserMessageManager::NextHandle()
{
    if (!m_NextHandle)
        return 0;
    return m_NextHandle++;
}

uint64_t UserMessageManager::Create(const char* name)
{
    if (!name || !*name)
        return 0;

    // Keep short-name priority in sync with the SDK's message_id lookup.
    static const std::pair<const char*, const google::protobuf::EnumDescriptor*> groups[] = {
        {"UM_",    EBaseUserMessages_descriptor()     },
        {"CS_UM_", ECstrike15UserMessages_descriptor()},
        {"clc_",   CLC_Messages_descriptor()          },
        {"net_",   NET_Messages_descriptor()          },
    };

    const std::string key(name);
    for (const auto& [prefix, messages] : groups)
        if (const auto* value = messages->FindValueByName(key.starts_with(prefix) ? key : prefix + key))
            return value->number() == UM_MAX_BASE ? 0 : CreateById(value->number());

    return 0;
}

uint64_t UserMessageManager::CreateById(int32_t messageId)
{
    if (messageId < 0 || !g_pNetworkMessages)
        return 0;

    auto* type = g_pNetworkMessages->FindNetworkMessageById(messageId);
    const auto owner = rs_plugin_get_active();
    if (!type || !rs_plugin_can_register(owner))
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
    if (found == m_Messages.end() || found->second->owner != rs_plugin_get_active())
        return false;
    m_Messages.erase(found);
    return true;
}

bool UserMessageManager::Send(uint64_t handle)
{
    const auto found = m_Messages.find(handle);
    if (found == m_Messages.end() || found->second->owner != rs_plugin_get_active())
        return false;

    auto message = std::move(found->second);
    m_Messages.erase(found);

    if (!message->Proto().IsInitialized())
        return false;

    g_pGameEventSystem->PostEventAbstract(CSplitScreenSlot(-1), false, ABSOLUTE_PLAYER_LIMIT, &message->recipients, message->type, message->data, 0, message->buffer);
    return true;
}

UserMessageManager::MessageContext* UserMessageManager::Find(uint64_t handle, bool writing)
{
    const auto owner = rs_plugin_get_active();
    for (auto* context = m_Current; context; context = context->previous)
        if (context->handle == handle)
            return context->owner == owner && (!writing || !context->readOnly) ? context : nullptr;

    const auto found = m_Messages.find(handle);
    return found != m_Messages.end() && found->second->owner == owner ? found->second.get() : nullptr;
}

UserMessageManager::MessageContext* UserMessageManager::EditPayload(uint64_t handle)
{
    auto* context = Find(handle, true);
    if (context && context->directClient && !context->privateCopy)
    {
        // The engine can send the same source message to several clients.
        context->privateCopy.reset(context->data->CopyConstruct());
        if (!context->privateCopy)
            return nullptr;
        context->data = context->privateCopy.get();
    }
    return context;
}

UserMessageManager::SubscriptionMap& UserMessageManager::SubscriptionsFor(int32_t mode, bool incoming)
{
    return m_Subscriptions[mode == USER_MESSAGE_HOOK_DIRECT ? 2 : static_cast<size_t>(incoming)];
}

bool UserMessageManager::EnableDirectHooks()
{
    if (m_DirectHook)
        return true;
    if (!g_pEngineServer)
        return false;
    auto* engine = *reinterpret_cast<void**>(g_pEngineServer);
    auto* player = utils::CModule::FindVirtualTable(engine, "CServerSideClient");
    auto* viewer = utils::CModule::FindVirtualTable(engine, "CHLTVClient");
    if (!player || !viewer)
        return false;
    auto hook = std::make_unique<KHook::Virtual<CServerSideClientBase, bool, const CNetMessage*, NetChannelBufType_t>>(&CServerSideClientBase::SendNetMessage, &Hook_SendNetMessage,
                                                                                                                       nullptr);
    hook->AddGlobal(reinterpret_cast<CServerSideClientBase*>(&player));
    hook->AddGlobal(reinterpret_cast<CServerSideClientBase*>(&viewer));
    m_DirectHook = std::move(hook);
    return true;
}

bool UserMessageManager::Hook(int32_t messageId, int32_t mode, bool incoming, RSUserMessageCallback callback)
{
    const auto owner = rs_plugin_get_active();
    if (messageId < 0 || !rs_plugin_can_register(owner) || !callback || (incoming && mode != EVENT_HOOK_PRE))
        return false;
    if (mode != EVENT_HOOK_PRE && mode != EVENT_HOOK_POST && (mode != USER_MESSAGE_HOOK_DIRECT || !EnableDirectHooks()))
        return false;

    auto& current = SubscriptionsFor(mode, incoming)[messageId];
    auto subscriptions = current ? std::make_shared<Subscriptions>(*current) : std::make_shared<Subscriptions>();
    const Subscription entry{owner, mode, callback};

    if (std::find(subscriptions->begin(), subscriptions->end(), entry) != subscriptions->end())
        return false;

    subscriptions->push_back(entry);
    current = std::move(subscriptions);

    return true;
}

bool UserMessageManager::Unhook(int32_t messageId, int32_t mode, bool incoming, RSUserMessageCallback callback)
{
    if (incoming && mode != EVENT_HOOK_PRE)
        return false;
    auto& entries = SubscriptionsFor(mode, incoming);
    const auto found = entries.find(messageId);
    if (found == entries.end())
        return false;

    auto subscriptions = std::make_shared<Subscriptions>(*found->second);
    if (!std::erase(*subscriptions, Subscription{rs_plugin_get_active(), mode, callback}))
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
    const auto id = message.type->GetMessageId();
    auto& entries = SubscriptionsFor(mode, message.sender >= 0);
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

        if (current->second != snapshot && std::find(current->second->begin(), current->second->end(), subscription) == current->second->end())
            continue;

        ActivePluginScope scope(subscription.owner);

        message.owner = subscription.owner;
        const auto action = subscription.callback(message.handle);
        message.owner = 0;

        result = (std::max) (result, action);

        if (mode != EVENT_HOOK_POST && action >= HOOK_STOP)
            break;
    }
    return result;
}

KHook::Return<bool> UserMessageManager::Hook_SendNetMessage(CServerSideClientBase* client, const CNetMessage* data, NetChannelBufType_t buffer)
{
    // Engine send jobs can run off-thread. Plugin handles and callbacks belong to the game thread.
    if (!g_OnGameThread)
        return {KHook::Action::Ignore, false};
    auto& manager = g_UserMessages;
    const auto& hooks = manager.SubscriptionsFor(USER_MESSAGE_HOOK_DIRECT, false);
    if (hooks.empty() || !data)
        return {KHook::Action::Ignore, false};
    auto* type = data->GetNetMessage();
    if (!type || !hooks.contains(type->GetMessageId()) || !data->AsProto())
        return {KHook::Action::Ignore, false};

    MessageContext message;
    message.handle = manager.NextHandle();
    if (!message.handle)
        return {KHook::Action::Ignore, false};
    message.type = type;
    message.data = const_cast<CNetMessage*>(data);
    message.directClient = client;
    message.buffer = buffer;
    message.previous = manager.m_Current;
    manager.m_Current = &message;
    const auto action = manager.Dispatch(message, USER_MESSAGE_HOOK_DIRECT);
    manager.m_Current = message.previous;

    if (action >= HOOK_HANDLED)
        return {KHook::Action::Supersede, true};
    if (!message.privateCopy && buffer == message.buffer)
        return {KHook::Action::Ignore, false};
    if (!message.Proto().IsInitialized())
        return {KHook::Action::Supersede, false};
    // Recall runs the rest of the chain synchronously while the private copy is alive.
    return KHook::Recall(&CServerSideClientBase::SendNetMessage, KHook::Return<bool>{KHook::Action::Ignore, false}, client, message.data, message.buffer);
}

KHook::Return<void> UserMessageManager::Hook_PostEvent(IGameEventSystem* system, CSplitScreenSlot slot, bool localOnly, int clientCount, const uint64* clients,
                                                       NetMessageInfo_t* type, const CNetMessage* data, unsigned long size, NetChannelBufType_t buffer)
{
    auto& manager = g_UserMessages;
    if (!manager.m_Current && !manager.m_Subscriptions[0].contains(type->GetMessageId()))
        return {KHook::Action::Ignore};

    const uint64 recipients = RecipientMask(clientCount, clients);
    MessageContext message{manager.NextHandle(), 0, type, const_cast<CNetMessage*>(data), recipients, buffer, false, false, manager.m_Current};
    manager.m_Current = &message;
    const auto action = manager.Dispatch(message, EVENT_HOOK_PRE);

    const bool changedRecipients = message.recipients != recipients;
    const auto hookAction = action >= HOOK_HANDLED ? KHook::Action::Supersede : KHook::Action::Ignore;
    const auto result = KHook::Recall(kPostEvent, KHook::Return<void>{hookAction}, system, slot, localOnly, changedRecipients ? ABSOLUTE_PLAYER_LIMIT : clientCount,
                                      changedRecipients ? &message.recipients : clients, type, data, size, message.buffer);
    manager.m_Current = message.previous;

    return result;
}

KHook::Return<void> UserMessageManager::Hook_PostEventPost(IGameEventSystem*, CSplitScreenSlot, bool, int clientCount, const uint64* clients, NetMessageInfo_t* type,
                                                           const CNetMessage* data, unsigned long, NetChannelBufType_t buffer)
{
    auto& manager = g_UserMessages;
    auto* message = manager.m_Current;

    if (message && !message->directClient && message->sender < 0 && !message->postDispatched)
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
