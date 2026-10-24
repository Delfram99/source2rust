// SPDX-License-Identifier: GPL-3.0-only
// AcceptInput and weapon detour prototypes/forwarding adapted from CS2Fixes,
// src/detours.cpp. Copyright (C) 2023-2026 Source2ZE. Modified for Source2Rust.
// See LICENSE and THIRD_PARTY_NOTICES.md.

#include "typed_hooks.hpp"

#include "dispatch.hpp"
#include "gamedata.hpp"
#include "logger.hpp"
#include "memory.hpp"
#include "sdk/schema_internal.hpp"
#include "entity2/entityidentity.h"
#include "entity2/variant.h"
#include "interfaces/interfaces.h"
#include "schemasystem/schemasystem.h"

#include <khook.hpp>
#include <algorithm>
#include <array>
#include <memory>
#include <string>
#include <thread>
#include <vector>

namespace source2rust::typed_hooks
{
namespace
{
constexpr size_t PointCount = 3;
std::thread::id g_GameThread;
uint64_t g_NextId = 0;
uintptr_t g_Unloading = 0;
int32_t g_Deleting = -1;
bool g_MapEnding = false;
bool g_ShuttingDown = false;
int g_ChainOffset = -1;

bool GameThread()
{
    return std::this_thread::get_id() == g_GameThread;
}

struct Subscription
{
    uint64_t id;
    uintptr_t owner;
    uint32_t target;
    int32_t entity;
    std::string classname;
    const SchemaClassInfoData_t* type = nullptr;
    bool post;
    bool enabled = true;
    void* data;
    S2RTypedHookCallback callback;
    S2RTypedHookDrop release = nullptr;

    ~Subscription()
    {
        if (release)
        {
            ActivePluginScope active(owner);
            release(data);
        }
    }
};

using Subscribers = std::vector<std::shared_ptr<Subscription>>;
std::array<std::shared_ptr<const Subscribers>, PointCount> g_Subscribers;

bool IsA(const SchemaClassInfoData_t* actual, const SchemaClassInfoData_t* expected)
{
    if (!actual)
        return false;
    if (actual == expected)
        return true;
    for (uint8_t i = 0; i < actual->m_nNumBaseClasses; ++i)
        if (IsA(actual->m_pBaseClasses[i].m_pClass, expected))
            return true;
    return false;
}

int32_t Handle(CEntityInstance* entity)
{
    return entity && entity->m_pEntity ? entity->GetRefEHandle().ToInt() : -1;
}

bool Resolve(int32_t handle, schema_access::detail::Object& object)
{
    return !g_MapEnding && handle != g_Deleting && schema_access::detail::ResolveEntity(handle, object);
}

bool Live(int32_t handle)
{
    schema_access::detail::Object object{};
    return Resolve(handle, object);
}

int32_t LiveHandle(CEntityInstance* entity)
{
    const auto handle = Handle(entity);
    return handle != -1 && Live(handle) ? handle : -1;
}

struct Frame;
std::array<Frame*, PointCount> g_Frames{};

struct Frame
{
    uint32_t point;
    Frame* previous;
    S2RTypedHookCall call;
    bool dispatched = false;

    Frame(uint32_t point, int32_t entity, int32_t other = -1)
        : point(point),
          previous(g_Frames[point]),
          call{entity, other, -1, -1, nullptr, nullptr, false, false, false}
    {
        g_Frames[point] = this;
    }

    ~Frame()
    {
        g_Frames[point] = previous;
    }
};

bool Matches(const Subscription& subscription, const schema_access::detail::Object& object)
{
    switch (subscription.target)
    {
        case HOOK_TARGET_ALL:
        case HOOK_TARGET_ENTITY:
            return true;
        case HOOK_TARGET_CLASS:
            return IsA(object.info, subscription.type);
        case HOOK_TARGET_CLASSNAME:
        {
            const char* name = reinterpret_cast<CEntityInstance*>(object.pointer)->GetClassname();
            return name && subscription.classname == name;
        }
        default:
            return false;
    }
}

int32_t Dispatch(Frame& frame)
{
    const auto snapshot = g_Subscribers[frame.point];
    if (!snapshot)
        return HOOK_CONTINUE;
    int32_t action = HOOK_CONTINUE;
    for (const auto& subscription : *snapshot)
    {
        if (!subscription->enabled || subscription->post != frame.call.post)
            continue;
        if (subscription->target == HOOK_TARGET_ENTITY && subscription->entity != frame.call.entity)
            continue;
        schema_access::detail::Object object{};
        if (!Resolve(frame.call.entity, object) || (frame.point != TYPED_HOOK_ACCEPT_INPUT && !Live(frame.call.other)))
            break;
        if (!Matches(*subscription, object))
            continue;
        ActivePluginScope active(subscription->owner);
        frame.dispatched = true;
        action = (std::max) (action, subscription->callback(subscription->data, &frame.call));
        if (action >= HOOK_STOP)
            break;
    }
    return action;
}

KHook::Action PreAction(Frame& frame, int32_t action)
{
    if (frame.dispatched &&
        (!Live(frame.call.entity) || (frame.call.other != -1 && !Live(frame.call.other)) ||
         (frame.call.activator != -1 && !Live(frame.call.activator)) || (frame.call.caller != -1 && !Live(frame.call.caller))))
    {
        frame.call.result = false;
        return KHook::Action::Supersede;
    }
    if (action >= HOOK_HANDLED)
        return KHook::Action::Supersede;
    return frame.call.result_changed ? KHook::Action::Override : KHook::Action::Ignore;
}

Frame* PostFrame(uint32_t point)
{
    if (!GameThread() || !g_Frames[point] || KHook::WasOriginalFunctionSkipped())
        return nullptr;
    auto* frame = g_Frames[point];
    frame->call.post = true;
    frame->call.result_changed = false;
    return frame;
}

using InputFunction = bool (*)(CEntityIdentity*, CUtlSymbolLarge*, CEntityInstance*, CEntityInstance*, variant_t*, CPulseArgumentPack*,
                               CPulseInputParamMap*);

KHook::Return<bool> AcceptInput(CEntityIdentity* identity, CUtlSymbolLarge* name, CEntityInstance* activator, CEntityInstance* caller,
                                variant_t* value, CPulseArgumentPack* arguments, CPulseInputParamMap* map)
{
    if (!GameThread())
        return {KHook::Action::Ignore, false};
    Frame frame(TYPED_HOOK_ACCEPT_INPUT, identity ? Handle(identity->m_pInstance) : -1);
    frame.call.activator = LiveHandle(activator);
    frame.call.caller = caller == activator ? frame.call.activator : LiveHandle(caller);
    frame.call.input = name ? name->String() : nullptr;
    frame.call.value = value;
    const auto action = PreAction(frame, Dispatch(frame));
    // Recall keeps the handle snapshot on the stack until Post, even if the input deletes its target.
    return KHook::Recall<InputFunction>(nullptr, {action, frame.call.result}, identity, name, activator, caller, value, arguments, map);
}

KHook::Return<bool> AcceptInputPost(CEntityIdentity*, CUtlSymbolLarge*, CEntityInstance*, CEntityInstance*, variant_t*, CPulseArgumentPack*,
                                    CPulseInputParamMap*)
{
    auto* frame = PostFrame(TYPED_HOOK_ACCEPT_INPUT);
    if (!frame)
        return {KHook::Action::Ignore, false};
    frame->call.result = KHook::GetCurrentReturn<bool>();
    Dispatch(*frame);
    return {frame->call.result_changed ? KHook::Action::Override : KHook::Action::Ignore, frame->call.result};
}

int32_t Pawn(void* services)
{
    if (!services || g_ChainOffset < 0)
        return -1;
    auto* pawn = reinterpret_cast<CNetworkVarChainer*>(static_cast<char*>(services) + g_ChainOffset)->GetObject();
    return Handle(pawn);
}

KHook::Return<bool> WeaponCanUse(void* services, CEntityInstance* weapon)
{
    if (!GameThread())
        return {KHook::Action::Ignore, false};
    Frame frame(TYPED_HOOK_WEAPON_CAN_USE, Pawn(services), Handle(weapon));
    const auto action = PreAction(frame, Dispatch(frame));
    return KHook::Recall<bool (*)(void*, CEntityInstance*)>(nullptr, {action, frame.call.result}, services, weapon);
}

KHook::Return<bool> WeaponCanUsePost(void*, CEntityInstance*)
{
    auto* frame = PostFrame(TYPED_HOOK_WEAPON_CAN_USE);
    if (!frame)
        return {KHook::Action::Ignore, false};
    frame->call.result = KHook::GetCurrentReturn<bool>();
    Dispatch(*frame);
    return {frame->call.result_changed ? KHook::Action::Override : KHook::Action::Ignore, frame->call.result};
}

KHook::Return<void> WeaponEquip(void* services, CEntityInstance* weapon)
{
    if (!GameThread())
        return {KHook::Action::Ignore};
    Frame frame(TYPED_HOOK_WEAPON_EQUIP, Pawn(services), Handle(weapon));
    const auto action = PreAction(frame, Dispatch(frame));
    return KHook::Recall<void (*)(void*, CEntityInstance*)>(nullptr, {action}, services, weapon);
}

KHook::Return<void> WeaponEquipPost(void*, CEntityInstance*)
{
    if (auto* frame = PostFrame(TYPED_HOOK_WEAPON_EQUIP))
        Dispatch(*frame);
    return {KHook::Action::Ignore};
}

template <typename R, typename... Args>
struct CheckedHook : KHook::Function<R, Args...>
{
    using KHook::Function<R, Args...>::Function;

    bool Valid() const
    {
        return this->_associated_hook_id != KHook::INVALID_HOOK;
    }
};

using InputHook = CheckedHook<bool, CEntityIdentity*, CUtlSymbolLarge*, CEntityInstance*, CEntityInstance*, variant_t*, CPulseArgumentPack*,
                              CPulseInputParamMap*>;
std::unique_ptr<InputHook> g_Input;
std::unique_ptr<CheckedHook<bool, void*, CEntityInstance*>> g_CanUse;
std::unique_ptr<CheckedHook<void, void*, CEntityInstance*>> g_Equip;

bool EnsureHook(uint32_t point)
{
    if ((point == 0 && g_Input) || (point == 1 && g_CanUse) || (point == 2 && g_Equip))
        return true;
    if (point != TYPED_HOOK_ACCEPT_INPUT && g_ChainOffset < 0)
    {
        const auto chain = schema::GetOffset("CPlayerPawnComponent", hash_32_fnv1a_const("CPlayerPawnComponent"), "__m_pChainEntity",
                                             hash_32_fnv1a_const("__m_pChainEntity"));
        if (!chain.field)
            return false;
        g_ChainOffset = chain.offset;
    }
    constexpr const char* names[] = {"CEntityIdentity_AcceptInput", "CCSPlayer_WeaponServices_CanUse",
                                     "CCSPlayer_WeaponServices_EquipWeapon"};
    char error[256]{};
    void* address = g_GameData.ResolveSignature(names[point], error, sizeof(error));
    if (!address)
    {
        logger::Write(LOG_ERROR, error);
        return false;
    }
    switch (point)
    {
        case TYPED_HOOK_ACCEPT_INPUT:
            g_Input = std::make_unique<InputHook>(reinterpret_cast<InputFunction>(address), &AcceptInput, &AcceptInputPost);
            if (g_Input->Valid())
                return true;
            g_Input.reset();
            break;
        case TYPED_HOOK_WEAPON_CAN_USE:
            g_CanUse = std::make_unique<CheckedHook<bool, void*, CEntityInstance*>>(
                reinterpret_cast<bool (*)(void*, CEntityInstance*)>(address), &WeaponCanUse, &WeaponCanUsePost);
            if (g_CanUse->Valid())
                return true;
            g_CanUse.reset();
            break;
        case TYPED_HOOK_WEAPON_EQUIP:
            g_Equip = std::make_unique<CheckedHook<void, void*, CEntityInstance*>>(
                reinterpret_cast<void (*)(void*, CEntityInstance*)>(address), &WeaponEquip, &WeaponEquipPost);
            if (g_Equip->Valid())
                return true;
            g_Equip.reset();
            break;
    }
    return false;
}

uint64_t Hook(uint32_t point, uint32_t target, int32_t entity, const char* classname, bool post, void* data, S2RTypedHookCallback callback,
              S2RTypedHookDrop release)
{
    if (!GameThread() || g_ShuttingDown || point >= PointCount || target > HOOK_TARGET_CLASSNAME || !callback || !release)
        return 0;
    const auto owner = s2r_plugin_get_active();
    if (!s2r_plugin_can_register(owner) || owner == g_Unloading)
        return 0;
    const SchemaClassInfoData_t* type = nullptr;
    if (target == HOOK_TARGET_ENTITY)
    {
        schema_access::detail::Object object{};
        if (!Resolve(entity, object) || (point != TYPED_HOOK_ACCEPT_INPUT && !schema_access::detail::IsClass(object.info, "CCSPlayerPawn")))
            return 0;
    }
    if (target == HOOK_TARGET_CLASS || target == HOOK_TARGET_CLASSNAME)
    {
        if (!classname || !*classname || std::string_view(classname).find('*') != std::string_view::npos)
            return 0;
        if (target == HOOK_TARGET_CLASS)
        {
            auto* scope = g_pSchemaSystem ? g_pSchemaSystem->FindTypeScopeForModule(MODULE_PREFIX "server" MODULE_EXT) : nullptr;
            type = scope ? scope->FindDeclaredClass(classname).Get() : nullptr;
            if (!schema_access::detail::IsClass(type, "CEntityInstance"))
                return 0;
        }
    }
    try
    {
        auto subscription = std::make_shared<Subscription>();
        subscription->id = ++g_NextId;
        subscription->owner = owner;
        subscription->target = target;
        subscription->entity = entity;
        subscription->type = type;
        subscription->post = post;
        subscription->data = data;
        subscription->callback = callback;
        if (target == HOOK_TARGET_CLASSNAME)
            subscription->classname = classname;
        auto next = g_Subscribers[point] ? std::make_shared<Subscribers>(*g_Subscribers[point]) : std::make_shared<Subscribers>();
        next->push_back(subscription);
        if (!EnsureHook(point))
            return 0;
        subscription->release = release;
        g_Subscribers[point] = std::move(next);
        return subscription->id;
    }
    catch (const std::exception& error)
    {
        logger::Write(LOG_ERROR, error.what());
        return 0;
    }
}

template <typename Predicate>
bool Remove(Predicate predicate)
{
    bool removed = false;
    for (auto& current : g_Subscribers)
    {
        const auto snapshot = current;
        if (!snapshot || std::none_of(snapshot->begin(), snapshot->end(), predicate))
            continue;
        auto next = std::make_shared<Subscribers>();
        next->reserve(snapshot->size());
        for (const auto& subscription : *snapshot)
            if (predicate(subscription))
            {
                subscription->enabled = false;
                removed = true;
            }
            else
                next->push_back(subscription);
        current = std::move(next);
    }
    return removed;
}

bool Unhook(uint64_t id)
{
    if (!GameThread())
        return false;
    const auto owner = s2r_plugin_get_active();
    return Remove(
        [=](const auto& subscription)
        {
            return subscription->id == id && subscription->owner == owner;
        });
}

void ClearPlugin(uintptr_t owner)
{
    if (!GameThread() || (s2r_plugin_get_active() && s2r_plugin_get_active() != owner))
        return;
    const auto previous = g_Unloading;
    g_Unloading = owner;
    Remove(
        [=](const auto& subscription)
        {
            return subscription->owner == owner;
        });
    g_Unloading = previous;
}
}  // namespace

void Initialize(S2RTypedHookApi& api)
{
    g_GameThread = std::this_thread::get_id();
    g_MapEnding = false;
    g_ShuttingDown = false;
    api.hook = &Hook;
    api.unhook = &Unhook;
    api.clear_plugin = &ClearPlugin;
}

bool Dispatching()
{
    return std::any_of(g_Frames.begin(), g_Frames.end(),
                       [](const auto* frame)
                       {
                           return frame != nullptr;
                       });
}

void Collect()
{
    if (Dispatching())
        return;
    if (!g_Subscribers[0] || g_Subscribers[0]->empty())
        g_Input.reset();
    if (!g_Subscribers[1] || g_Subscribers[1]->empty())
        g_CanUse.reset();
    if (!g_Subscribers[2] || g_Subscribers[2]->empty())
        g_Equip.reset();
}

void EntityDeleted(int32_t handle)
{
    const auto previous = g_Deleting;
    g_Deleting = handle;
    Remove(
        [=](const auto& subscription)
        {
            return subscription->target == HOOK_TARGET_ENTITY && subscription->entity == handle;
        });
    g_Deleting = previous;
}

void MapEnd()
{
    g_MapEnding = true;
    Remove(
        [](const auto& subscription)
        {
            return subscription->target == HOOK_TARGET_ENTITY;
        });
}

void MapStart()
{
    g_MapEnding = false;
}

void Shutdown()
{
    g_ShuttingDown = true;
    MapEnd();
    Remove(
        [](const auto&)
        {
            return true;
        });
    Collect();
    g_Subscribers = {};
    g_ChainOffset = -1;
}
}  // namespace source2rust::typed_hooks
