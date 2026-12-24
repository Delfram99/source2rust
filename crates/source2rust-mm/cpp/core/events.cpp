/**
 * =============================================================================
 * SourceMod
 * Copyright (C) 2004-2016 AlliedModders LLC.  All rights reserved.
 * =============================================================================
 *
 * This program is free software; you can redistribute it and/or modify it under
 * the terms of the GNU General Public License, version 3.0, as published by the
 * Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
 * FOR A PARTICULAR PURPOSE.  See the GNU General Public License for more
 * details.
 *
 * You should have received a copy of the GNU General Public License along with
 * this program.  If not, see <http://www.gnu.org/licenses/>.
 *
 * As a special exception, AlliedModders LLC gives you permission to link the
 * code of this program (as well as its derivative works) to "Half-Life 2," the
 * "Source Engine," the "SourcePawn JIT," and any Game MODs that run on software
 * by the Valve Corporation.  You must obey the GNU General Public License in
 * all respects for all other code used.  Additionally, AlliedModders LLC grants
 * this exception to all derivative works.  AlliedModders LLC defines further
 * exceptions, found in LICENSE.txt (as of this writing, version JULY-31-2007),
 * or <http://www.sourcemod.net/license.php>.
 *
 * This file has been modified from its original form, under the GNU General
 * Public License, version 3.0.
 */
// Adapted from CounterStrikeSharp for Source2Rust.

#include "events.hpp"

#include "dispatch.hpp"
#include "gamedata.hpp"
#include "logger.hpp"
#include "utils/module.hpp"
#include "utils/utils.hpp"
#include "../natives/console.hpp"

#include <algorithm>
#include <array>
#include <cstdint>
#include <cstring>

namespace source2rust
{

EventManager g_Events;

namespace
{
IGameEventManager2* ActiveManager(const void* reference, const void* init)
{
    // Both signatures start with a 7-byte RIP-relative load of the manager slot.
    // Linux additionally loads the pointer from the slot before calling Init.
    constexpr std::size_t slotInstructionSize = 7;
#ifdef _WIN32
    constexpr std::size_t callOffset = slotInstructionSize;
#else
    constexpr std::size_t callOffset = slotInstructionSize + 3;
#endif
    std::array<std::uint8_t, callOffset + 5> code{};
    if (!utils::CModule::TryRead(reference, code.data(), code.size()) || code[callOffset] != 0xe8)
        return nullptr;

    const auto relativeTarget = [&](std::size_t end)
    {
        std::int32_t displacement{};
        std::memcpy(&displacement, code.data() + end - sizeof(displacement), sizeof(displacement));
        return reinterpret_cast<const void*>(reinterpret_cast<std::uintptr_t>(reference) + end + displacement);
    };
    if (relativeTarget(code.size()) != init)
        return nullptr;

    IGameEventManager2* manager = nullptr;
    if (!utils::CModule::TryRead(relativeTarget(slotInstructionSize), &manager, sizeof(manager)) || !manager)
        return nullptr;

    void* table = nullptr;
    if (!utils::CModule::TryRead(manager, &table, sizeof(table)) || !table || table != utils::CModule::FindVirtualTable(init, "CGameEventManager"))
        return nullptr;
    return manager;
}
}  // namespace

EventManager::EventManager()
    : m_FireHook(&IGameEventManager2::FireEvent, this, &EventManager::Hook_FireEvent, &EventManager::Hook_FireEventPost),
      m_LoadEventsHook(&IGameEventManager2::LoadEventsFromFile, this, nullptr, &EventManager::Hook_LoadEventsFromFilePost)
{
}

bool EventManager::Initialize(bool late, char* error, std::size_t maxlen)
{
    auto* init = g_GameData.ResolveSignature("CGameEventManager_Init", error, maxlen);
    if (!init)
        return false;

    auto* listener = g_GameData.ResolveSignature("LegacyGameEventListener", error, maxlen);
    if (!listener)
        return false;

    if (late)
    {
        // Init already ran. Plugins can create events in on_load, before the next FireEvent.
        const auto* reference = g_GameData.ResolveSignature("CGameEventManager_Instance", error, maxlen);
        if (!reference)
            return false;

        auto* manager = ActiveManager(reference, init);
        if (!manager)
        {
            utils::SetError(error, maxlen, "Source2Rust could not validate the active CGameEventManager");
            return false;
        }

        m_LoadEventsHook.AddGlobal(manager);
        BindManager(manager);
    }
    else
    {
        // Other Metamod plugins may load files after Init but before Rust plugins start.
        m_StartupFiles.emplace();
    }

    m_GetClientListener = reinterpret_cast<decltype(m_GetClientListener)>(listener);
    m_InitHook = std::make_unique<KHook::Function<bool, IGameEventManager2*>>(this, &EventManager::Hook_InitPre, &EventManager::Hook_Init);
    m_InitHook->Configure(reinterpret_cast<bool (*)(IGameEventManager2*)>(init));
    return true;
}

KHook::Return<bool> EventManager::Hook_InitPre(IGameEventManager2* manager)
{
    m_LoadEventsHook.AddGlobal(manager);
    return {KHook::Action::Ignore, false};
}

KHook::Return<bool> EventManager::Hook_Init(IGameEventManager2* manager)
{
    if (!KHook::WasOriginalFunctionSkipped() && KHook::GetOriginalReturn<bool>())
        BindManager(manager);
    return {KHook::Action::Ignore, true};
}

KHook::Return<int> EventManager::Hook_LoadEventsFromFilePost(IGameEventManager2*, const char* filename, bool searchAll)
{
    if (KHook::WasOriginalFunctionSkipped() || !filename)
        return {KHook::Action::Ignore, 0};

    if (m_StartupFiles)
        m_StartupFiles->emplace_back(filename, searchAll);
    else
        RSDispatchListeners<void (*)(const char*, bool)>(LISTENER_ON_LOAD_EVENTS_FROM_FILE, filename, searchAll);
    return {KHook::Action::Ignore, 0};
}

EventManager::StartupFiles EventManager::TakeStartupFiles()
{
    return std::exchange(m_StartupFiles, std::nullopt).value_or(StartupFiles{});
}

void EventManager::BindManager(IGameEventManager2* manager)
{
    if (m_Manager != manager)
    {
        if (m_Manager)
            m_Manager->RemoveListener(this);

        m_FireHook.ClearHooks();
        m_Manager = manager;
        m_FireHook.Add(manager);
    }
    RegisterListeners();
}

bool EventManager::AddListener(const char* name)
{
    if (!m_Manager || m_Manager->FindListener(this, name))
        return true;

    m_Manager->AddListener(this, name, true);
    return m_Manager->FindListener(this, name);
}

void EventManager::RegisterListeners()
{
    for (const auto& [name, subscriptions] : m_Subscriptions)
        if (!subscriptions->empty() && !AddListener(name.c_str()))
            logger::Write(LOG_WARN, ("Unknown game event '" + name + "'").c_str());
}

EventManager::Subscriptions& EventManager::EditSubscriptions(std::shared_ptr<Subscriptions>& subscriptions)
{
    if (!subscriptions)
        subscriptions = std::make_shared<Subscriptions>();
    else if (subscriptions.use_count() > 1)
    {
        // A callback is editing a list still being dispatched on the game thread.
        subscriptions = std::make_shared<Subscriptions>(*subscriptions);
        ++m_SubscriptionRevision;
    }

    return *subscriptions;
}

bool EventManager::Hook(const char* name, int32_t mode, RSEventCallback callback)
{
    const auto owner = rs_plugin_get_active();
    if (!name || !*name || !callback || !rs_plugin_can_register(owner) || (mode != EVENT_HOOK_PRE && mode != EVENT_HOOK_POST) || !AddListener(name))
        return false;

    auto& subscriptions = EditSubscriptions(m_Subscriptions[name]);
    const Subscription entry{owner, mode, callback};
    if (std::find(subscriptions.begin(), subscriptions.end(), entry) != subscriptions.end())
        return false;
    subscriptions.push_back(entry);
    return true;
}

bool EventManager::Unhook(const char* name, int32_t mode, RSEventCallback callback)
{
    if (!name)
        return false;
    const auto found = m_Subscriptions.find(name);
    if (found == m_Subscriptions.end())
        return false;
    auto& subscriptions = EditSubscriptions(found->second);
    const bool removed = std::erase(subscriptions, Subscription{rs_plugin_get_active(), mode, callback}) != 0;
    if (subscriptions.empty())
        m_Subscriptions.erase(found);
    return removed;
}

int32_t EventManager::Dispatch(IGameEvent* event, RSEventContext& context, int32_t mode)
{
    const auto found = m_Subscriptions.find(event->GetName());
    if (found == m_Subscriptions.end())
        return HOOK_CONTINUE;

    const auto snapshot = found->second;
    const auto revision = m_SubscriptionRevision;
    int32_t result = HOOK_CONTINUE;
    for (const auto& subscription : *snapshot)
    {
        if (subscription.mode != mode)
            continue;

        if (revision != m_SubscriptionRevision)
        {
            const auto current = m_Subscriptions.find(event->GetName());
            if (current == m_Subscriptions.end())
                break;
            if (std::find(current->second->begin(), current->second->end(), subscription) == current->second->end())
                continue;
        }

        ActivePluginScope scope(subscription.owner);
        const auto action = subscription.callback(event, &context);
        result = (std::max) (result, action);
        if (mode == EVENT_HOOK_PRE && action >= HOOK_STOP)
            break;
    }
    return result;
}

KHook::Return<bool> EventManager::Hook_FireEvent(IGameEventManager2* manager, IGameEvent* event, bool dontBroadcast)
{
    if (!event)
    {
        m_Pending.push_back({nullptr, {dontBroadcast}});
        return {KHook::Action::Ignore, false};
    }

    OnHtmlHudGameEvent(event->GetName());

    RSEventContext context{dontBroadcast};
    const auto result = Dispatch(event, context, EVENT_HOOK_PRE);
    const auto found = m_Subscriptions.find(event->GetName());
    const bool hasPost = found != m_Subscriptions.end() &&
                         std::any_of(found->second->begin(), found->second->end(), [](const auto& subscription) { return subscription.mode == EVENT_HOOK_POST; });
    m_Pending.push_back({hasPost ? manager->DuplicateEvent(event) : nullptr, context});

    if (result >= HOOK_HANDLED)
    {
        manager->FreeEvent(event);
        return {KHook::Action::Supersede, false};
    }
    if (context.dont_broadcast != dontBroadcast)
        return KHook::Recall(&IGameEventManager2::FireEvent, KHook::Return<bool>{KHook::Action::Ignore, true}, manager, event, context.dont_broadcast);
    return {KHook::Action::Ignore, true};
}

KHook::Return<bool> EventManager::Hook_FireEventPost(IGameEventManager2* manager, IGameEvent*, bool dontBroadcast)
{
    if (m_Pending.empty())
        return {KHook::Action::Ignore, true};
    auto pending = m_Pending.back();
    m_Pending.pop_back();
    if (pending.copy)
    {
        pending.context.dont_broadcast = dontBroadcast;
        Dispatch(pending.copy, pending.context, EVENT_HOOK_POST);
        manager->FreeEvent(pending.copy);
    }
    return {KHook::Action::Ignore, true};
}

IGameEvent* EventManager::Create(const char* name, bool force)
{
    if (!m_Manager || !name || !rs_plugin_can_register(rs_plugin_get_active()))
        return nullptr;
    auto* event = m_Manager->CreateEvent(name, force);
    if (event)
        m_OwnedEvents.emplace(event, rs_plugin_get_active());
    return event;
}

bool EventManager::TakeOwned(IGameEvent* event)
{
    const auto found = m_OwnedEvents.find(event);
    if (found == m_OwnedEvents.end() || found->second != rs_plugin_get_active())
        return false;
    m_OwnedEvents.erase(found);
    return true;
}

bool EventManager::Fire(IGameEvent* event, bool dontBroadcast)
{
    return m_Manager && TakeOwned(event) && m_Manager->FireEvent(event, dontBroadcast);
}

bool EventManager::Cancel(IGameEvent* event)
{
    if (!m_Manager || !TakeOwned(event))
        return false;
    m_Manager->FreeEvent(event);
    return true;
}

bool EventManager::FireToClient(IGameEvent* event, int32_t slot)
{
    if (!event || !m_GetClientListener || slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT)
        return false;
    auto* listener = m_GetClientListener(CPlayerSlot(slot));
    if (!listener)
        return false;
    listener->FireGameEvent(event);
    return true;
}

int EventManager::LoadFromFile(const char* path, bool searchAll)
{
    if (!m_Manager || !path)
        return 0;
    const int result = m_Manager->LoadEventsFromFile(path, searchAll);
    RegisterListeners();
    return result;
}

void EventManager::ClearPlugin(uintptr_t pluginId)
{
    for (auto& [name, subscriptions] : m_Subscriptions)
        std::erase_if(EditSubscriptions(subscriptions), [pluginId](const auto& subscription) { return subscription.owner == pluginId; });
    std::erase_if(m_Subscriptions, [](const auto& entry) { return entry.second->empty(); });

    for (auto it = m_OwnedEvents.begin(); it != m_OwnedEvents.end();)
        if (it->second == pluginId)
        {
            m_Manager->FreeEvent(it->first);
            it = m_OwnedEvents.erase(it);
        }
        else
            ++it;
}

void EventManager::Shutdown()
{
    m_InitHook.reset();
    m_LoadEventsHook.Detach();
    m_FireHook.Detach();
    if (m_Manager)
    {
        m_Manager->RemoveListener(this);
        for (auto& [event, owner] : m_OwnedEvents)
            m_Manager->FreeEvent(event);
        for (auto& pending : m_Pending)
            if (pending.copy)
                m_Manager->FreeEvent(pending.copy);
    }
    m_Subscriptions.clear();
    ++m_SubscriptionRevision;
    m_OwnedEvents.clear();
    m_Pending.clear();
    m_StartupFiles.reset();
    m_Manager = nullptr;
    m_GetClientListener = nullptr;
}

}  // namespace source2rust
