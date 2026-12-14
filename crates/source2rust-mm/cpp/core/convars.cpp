#include "convars.hpp"
#include "tier0/icvar.h"

#include "dispatch.hpp"
#include "extensions.hpp"
#include "logger.hpp"
#include "utils/module.hpp"
#include "utils/utils.hpp"
#include "../natives/console.hpp"
#include "../plugin.hpp"
#include "engine2/igameeventsystem.h"
#include "interfaces/interfaces.h"
#include "engine2/ivengineserver2.h"
#include "networksystem/inetworkmessages.h"
#include <netmessages.pb.h>

#include <algorithm>
#include <cstring>
#include <limits>
#include <type_traits>

namespace source2rust
{
ConVarManager g_ConVars;

namespace
{
constexpr uint64_t VisibilityFlags = FCVAR_HIDDEN | FCVAR_DEVELOPMENTONLY;
constexpr std::chrono::seconds QueryTimeout{10};

void UnlockEntry(auto& ref, auto& entries)
{
    const auto flags = ref.GetFlags() & VisibilityFlags;
    if (!flags)
        return;

    entries.push_back({ref.GetName(), ref.GetAccessIndex(), flags});
    ref.RemoveFlags(flags);
}

template <typename Ref>
void RestoreFlags(auto& entries)
{
    // Other plugins may unregister entries or change unrelated flags while we are loaded.
    for (const auto& [name, index, flags] : entries)
    {
        Ref ref(name.c_str(), true);
        if (ref.IsValidRef() && ref.GetAccessIndex() == index)
            ref.AddFlags(flags);
    }
    entries.clear();
}
}  // namespace

ConVarManager::~ConVarManager() = default;

ConVarManager::Callback::~Callback()
{
    ActivePluginScope scope(owner);
    if (release)
        release(data);
}

bool ConVarManager::Initialize(char* error, std::size_t maxlen)
{
    const int index = KHook::GetVtableIndex(&CServerSideClient::ProcessRespondCvarValue);
    auto* vtable = utils::CModule::FindVirtualTable(*reinterpret_cast<void**>(g_pEngineServer), "CServerSideClient");
    if (!vtable)
    {
        utils::SetError(error, maxlen, "Source2Rust could not initialize client convar queries");
        return false;
    }

    m_ResponseHook = std::make_unique<KHook::Virtual<CServerSideClient, bool, const CNetMessagePB<CCLCMsg_RespondCvarValue>&>>(index, this, nullptr, &ConVarManager::OnResponse);
    m_ResponseHook->AddGlobal(reinterpret_cast<CServerSideClient*>(&vtable));
    g_pCVar->InstallGlobalChangeCallback(&OnChanged);
    m_Initialized = true;
    return true;
}

void ConVarManager::Shutdown()
{
    if (!m_Initialized)
        return;

    m_Initialized = false;
    RestoreFlags<ConVarRefAbstract>(m_UnlockedConVars);
    RestoreFlags<ConCommandRef>(m_UnlockedConCommands);
    g_pCVar->RemoveGlobalChangeCallback(&OnChanged);
    m_ResponseHook.reset();
    ClearPlugin(0);
    m_PendingValues.clear();
    m_ConVars.clear();
    m_Created.clear();
    m_ReplicationMessage.reset();
    m_ReplicationType = nullptr;
}

bool ConVarManager::Replicate(int32_t slot, const char* const* names, const char* const* values, uint32_t count)
{
    if (!m_Initialized || !names || !values || slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT || !g_pEngineServer->GetPlayerNetInfo(CPlayerSlot(slot)))
        return false;
    for (uint32_t i = 0; i < count; ++i)
        if (!names[i] || !*names[i] || !values[i])
            return false;

    if (!m_ReplicationType)
        m_ReplicationType = g_pNetworkMessages->FindNetworkMessageById(net_SetConVar);
    if (!m_ReplicationType)
        return false;

    // Hooks can replicate again while this message is being dispatched. Keep the
    // active message out of the cache so nested calls cannot clear or overwrite it.
    auto message = std::move(m_ReplicationMessage);
    if (!message)
        message.reset(m_ReplicationType->AllocateMessage()->ToPB<CNETMsg_SetConVar>());
    for (uint32_t i = 0; i < count; ++i)
    {
        auto* convar = message->mutable_convars()->add_cvars();
        convar->set_name(names[i]);
        convar->set_value(values[i]);
    }

    CPlayerBitVec recipients;
    recipients.Set(slot);
    g_pGameEventSystem->PostEventAbstract(-1, false, ABSOLUTE_PLAYER_LIMIT, reinterpret_cast<const uint64*>(recipients.Base()), m_ReplicationType, message.get(), 0, BUF_RELIABLE);
    message->Clear();
    m_ReplicationMessage = std::move(message);
    return true;
}

ConVarRefAbstract* ConVarManager::Get(uint64_t handle)
{
    const auto found = m_ConVars.find(handle);
    return found == m_ConVars.end() ? nullptr : &found->second;
}

uint64_t ConVarManager::Find(const char* name)
{
    if (!name || !*name)
        return 0;

    ConVarRefAbstract ref(name, true);
    if (!ref.IsValidRef() || !ref.IsConVarDataAvailable())
        return 0;

    const uint64_t handle = static_cast<uint64_t>(ref.GetAccessIndex()) + 1;
    m_ConVars.try_emplace(handle, ref);
    return handle;
}

uint64_t ConVarManager::Create(const char* name, const char* description, EConVarType type, const CVValue_t& value, uint64_t flags, const CVValue_t* min, const CVValue_t* max)
{
    if (!m_Initialized || !rs_plugin_can_register(rs_plugin_get_active()) || !name || !*name)
        return 0;

    if (const auto existing = Find(name))
        return Get(existing)->GetType() == type ? existing : 0;

    if (g_pCVar->FindConCommand(name, true).IsValidRef())
        return 0;

    std::shared_ptr<ConVarRefAbstract> ref;
    const auto create = [&]<typename T>()
    {
        return std::make_shared<CConVar<T>>(name, flags | FCVAR_RELEASE, description ? description : "", static_cast<const T&>(value), min != nullptr,
                                            min ? static_cast<const T&>(*min) : T{}, max != nullptr, max ? static_cast<const T&>(*max) : T{});
    };
    switch (type)
    {
        case EConVarType_Bool:
            ref = create.operator()<bool>();
            break;
        case EConVarType_Int32:
            ref = create.operator()<int32>();
            break;
        case EConVarType_Float32:
            ref = create.operator()<float32>();
            break;
        case EConVarType_String:
            ref = create.operator()<CUtlString>();
            break;
        case EConVarType_Vector3:
            ref = create.operator()<Vector>();
            break;
        default:
            return 0;
    }
    m_Created.push_back(std::move(ref));
    return Find(name);
}

bool ConVarManager::Set(uint64_t handle, const char* value)
{
    auto* ref = Get(handle);
    if (!ref || !value)
        return false;

    if (ref->IsFlagSet(FCVAR_PERFORMING_CALLBACKS))
        return QueueSet(handle, std::string(value));
    return ref->SetString(value);
}

bool ConVarManager::QueueSet(uint64_t handle, Value value)
{
    const auto owner = rs_plugin_get_active();
    const auto* ref = Get(handle);
    if (!m_Initialized || !ref || !rs_plugin_can_register(owner))
        return false;

    m_PendingValues.push_back({owner, handle, ref->GetConVarData()->GetTimesChanged(), std::move(value)});
    return true;
}

void ConVarManager::Update()
{
    if (!m_Queries.empty())
    {
        const auto now = std::chrono::steady_clock::now();
        while (!m_Queries.empty() && m_Queries.begin()->second->deadline <= now)
        {
            auto expired = m_Queries.extract(m_Queries.begin());
            expired.mapped()->Cancel();
        }
    }

    auto pending = std::move(m_PendingValues);
    m_PendingValues.clear();
    for (auto it = pending.begin(); it != pending.end(); ++it)
    {
        auto& [owner, handle, timesChanged, value] = *it;
        // Pick the last write only after unloaded plugins have had their entries removed.
        if (std::any_of(it + 1, pending.end(), [handle](const auto& later) { return later.handle == handle; }))
            continue;

        // A console command or another callback may have changed this ConVar since it was queued.
        auto* ref = Get(handle);
        if (!ref || ref->GetConVarData()->GetTimesChanged() != timesChanged)
            continue;

        ActivePluginScope scope(owner);
        if (ref->IsFlagSet(FCVAR_PERFORMING_CALLBACKS))
        {
            QueueSet(handle, std::move(value));
            continue;
        }

        std::visit(
            [ref](const auto& stored)
            {
                if constexpr (std::is_same_v<std::decay_t<decltype(stored)>, std::string>)
                    ref->SetString(stored.c_str());
                else
                    ref->SetAs(stored);
            },
            value);
    }
}

uintptr_t ConVarManager::Hook(uint64_t handle, RSConVarChangeCallback callback, void* data, RSConVarDrop release)
{
    const auto owner = rs_plugin_get_active();
    if (!m_Initialized || !rs_plugin_can_register(owner) || !Get(handle) || !callback || !release || m_NextHook == (std::numeric_limits<uintptr_t>::max)())
        return 0;

    auto entry = std::make_shared<Change>();
    entry->owner = owner;
    entry->data = data;
    entry->release = release;
    entry->handle = handle;
    entry->call = callback;
    const auto id = m_NextHook++;
    m_Changes.emplace(id, std::move(entry));
    return id;
}

bool ConVarManager::Unhook(uintptr_t id)
{
    const auto found = m_Changes.find(id);
    if (found == m_Changes.end() || found->second->owner != rs_plugin_get_active())
        return false;

    auto entry = std::move(found->second);
    m_Changes.erase(found);
    entry->active = false;
    return true;
}

uintptr_t ConVarManager::HookGlobal(RSNativeConVarCallback callback, void* data, RSConVarDrop release)
{
    const auto owner = rs_plugin_get_active();
    if (!m_Initialized || !rs_plugin_can_register(owner) || !callback || !release || m_NextHook == (std::numeric_limits<uintptr_t>::max)())
        return 0;

    auto entry = std::make_shared<Change>();
    entry->owner = owner;
    entry->data = data;
    entry->release = nullptr;
    entry->handle = 0;
    entry->call = nullptr;
    entry->globalCall = callback;
    const auto id = m_NextHook++;
    m_Changes.emplace(id, entry);
    entry->release = release;
    return id;
}

void ConVarManager::OnChanged(ConVarRefAbstract* ref, CSplitScreenSlot slot, const char* value, const char* oldValue, ConVarUserInfoSet_t* userInfo)
{
    if (std::strcmp(ref->GetName(), "sv_logecho") == 0)
        logger::SetConsoleEcho(ref->GetBool());

    extensions::CallScope dispatch;
    const uint64_t handle = static_cast<uint64_t>(ref->GetAccessIndex()) + 1;
    std::vector<std::shared_ptr<Change>> callbacks;
    for (const auto& [id, entry] : g_ConVars.m_Changes)
        if (entry->handle == handle || entry->globalCall)
            callbacks.push_back(entry);

    for (const auto& entry : callbacks)
    {
        if (!entry->active)
            continue;
        ActivePluginScope scope(entry->owner);
        if (entry->globalCall)
            entry->globalCall(entry->data, ref, slot.Get(), value, oldValue, userInfo);
        else
            entry->call(handle, oldValue, value, entry->data);
    }
}

bool ConVarManager::Query(int32_t slot, const char* name, RSConVarQueryCallback callback, void* data, RSConVarDrop release)
{
    const auto owner = rs_plugin_get_active();
    return rs_plugin_can_register(owner) && StartQuery(slot, name, callback, data, release, owner);
}

bool ConVarManager::QueryClientLanguage(int32_t slot, RSConVarQueryCallback callback)
{
    return StartQuery(slot, "cl_language", callback, nullptr, [](void*) {}, 0);
}

// Adapted from ClientCvarValue, written by Phoenix (komashchenko), 2026.
// GPL-3.0-only; original notice in THIRD_PARTY_NOTICES.md.
bool ConVarManager::StartQuery(int32_t slot, const char* name, RSConVarQueryCallback callback, void* data, RSConVarDrop release, uintptr_t owner)
{
    if (!m_Initialized || m_CancellingQueries || !callback || !release || !name || !*name || slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT)
        return false;

    if (gPlugin.IsClientFake(slot))
    {
        callback(slot, -1, name, "", data);
        release(data);
        return true;
    }

    if (!g_pEngineServer->GetPlayerNetInfo(CPlayerSlot(slot)))
        return false;

    auto* messageType = g_pNetworkMessages->FindNetworkMessagePartial("CSVCMsg_GetCvarValue");
    if (!messageType)
        return false;

    if (m_NextCookie == 0x7fffffffu)
        return false;
    const auto cookie = static_cast<int32_t>(0x80000000u | m_NextCookie++);

    auto message = std::unique_ptr<CNetMessagePB<CSVCMsg_GetCvarValue>>(messageType->AllocateMessage()->ToPB<CSVCMsg_GetCvarValue>());
    message->set_cookie(cookie);
    message->set_cvar_name(name);

    auto entry = std::make_shared<QueryRequest>();
    entry->owner = owner;
    entry->data = data;
    entry->release = release;
    entry->slot = slot;
    entry->name = name;
    entry->call = callback;
    entry->deadline = std::chrono::steady_clock::now() + QueryTimeout;
    m_Queries.emplace(cookie, std::move(entry));

    CPlayerBitVec recipients;
    recipients.Set(slot);
    g_pGameEventSystem->PostEventAbstract(-1, false, ABSOLUTE_PLAYER_LIMIT, reinterpret_cast<const uint64*>(recipients.Base()), messageType, message.get(), 0, BUF_RELIABLE);
    return true;
}

// Adapted from ClientCvarValue, written by Phoenix (komashchenko), 2026.
// GPL-3.0-only; original notice in THIRD_PARTY_NOTICES.md.
KHook::Return<bool> ConVarManager::OnResponse(CServerSideClient* client, const CNetMessagePB<CCLCMsg_RespondCvarValue>& message)
{
    const int32_t slot = client->GetPlayerSlot().Get();
    const auto found = m_Queries.find(message.cookie());
    if (found == m_Queries.end() || found->second->slot != slot || V_stricmp(found->second->name.c_str(), message.name().c_str()) != 0)
        return {KHook::Action::Ignore};

    auto entry = std::move(found->second);
    m_Queries.erase(found);
    if (entry->deadline <= std::chrono::steady_clock::now())
        entry->Cancel();
    else
    {
        ActivePluginScope scope(entry->owner);
        entry->call(slot, message.status_code(), entry->name.c_str(), message.value().c_str(), entry->data);
    }
    return {KHook::Action::Ignore};
}

void ConVarManager::ClearPlugin(uintptr_t owner)
{
    std::vector<std::shared_ptr<Callback>> removed;
    const auto remove = [&](const auto& pair)
    {
        auto& entry = pair.second;
        if (owner && entry->owner != owner)
            return false;
        entry->active = false;
        entry->owner = 0;
        removed.push_back(entry);
        return true;
    };
    std::erase_if(m_Changes, remove);
    std::erase_if(m_Queries, remove);
    std::erase_if(m_PendingValues, [owner](const auto& entry) { return !owner || entry.owner == owner; });
}

void ConVarManager::QueryRequest::Cancel() const
{
    ActivePluginScope scope(owner);
    call(slot, -1, name.c_str(), "", data);
}

void ConVarManager::ClearClient(int32_t slot)
{
    const bool wasCancelling = m_CancellingQueries;
    m_CancellingQueries = true;
    std::vector<std::shared_ptr<QueryRequest>> removed;
    std::erase_if(m_Queries,
                  [&](const auto& pair)
                  {
                      if (slot >= 0 && pair.second->slot != slot)
                          return false;
                      removed.push_back(pair.second);
                      return true;
                  });
    for (const auto& entry : removed)
        entry->Cancel();
    removed.clear();
    m_CancellingQueries = wasCancelling;
}

void ConVarManager::ClearQueries()
{
    ClearClient(-1);
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
// The SDK's FindFirst/FindNext iterators skip hidden entries.
void ConVarManager::UnlockConVars()
{
    for (uint16_t index = 0; index < std::numeric_limits<uint16_t>::max(); ++index)
    {
        ConVarRefAbstract ref{ConVarRef(index)};
        if (!ref.IsValidRef())
            break;

        UnlockEntry(ref, m_UnlockedConVars);
    }

    logger::Write(LOG_INFO, ("Removed hidden flags from " + std::to_string(m_UnlockedConVars.size()) + " convars").c_str());
}

void ConVarManager::UnlockConCommands()
{
    const auto* invalid = g_pCVar->GetConCommandData(ConCommandRef());
    for (uint16_t index = 0; index < std::numeric_limits<uint16_t>::max(); ++index)
    {
        ConCommandRef ref(index);
        if (ref.GetRawData() == invalid)
            break;

        UnlockEntry(ref, m_UnlockedConCommands);
    }

    logger::Write(LOG_INFO, ("Removed hidden flags from " + std::to_string(m_UnlockedConCommands.size()) + " commands").c_str());
}

}  // namespace source2rust
