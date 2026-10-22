#include "listeners.hpp"
#include "engine.hpp"
#include "entities.hpp"
#include "entity_outputs.hpp"

#include "dispatch.hpp"
#include "gamedata.hpp"
#include "engine2/isource2server.h"
#include "sdk/damage_info.hpp"
#include "sdk/entity_io.hpp"
#include "gameentitysystem.h"
#include "sdk/schema.hpp"
#include "sdk/schema_access.hpp"
#include "sdk/schema_internal.hpp"
#include "sdk/vscript.hpp"
#include "utils/module.hpp"
#include "utils/utils.hpp"
#include "interfaces/interfaces.h"
#include "entity2/entitysystem.h"
#include "entity2/variant.h"

#include <algorithm>
#include <cstring>
#include <cmath>

namespace source2rust
{

ListenerHooks g_ListenerHooks;

namespace
{

int32_t Handle(CEntityInstance* entity)
{
    return entity ? entity->GetRefEHandle().ToInt() : INVALID_EHANDLE_INDEX;
}

int32_t DispatchOutput(int32_t listener, void* output, CEntityInstance* activator, CEntityInstance* caller, const void* value, float delay)
{
    const bool generic = s2r_listener_count(listener) != 0;
    if (!generic && g_EntityOutputs.Empty())
        return HOOK_CONTINUE;

    const char* name = static_cast<CEntityIOOutput*>(output)->m_pDesc->m_pName;
    const bool pre = listener == LISTENER_ON_ENTITY_OUTPUT_PRE;
    const S2REntityOutput context{
        output, caller ? caller->GetClassname() : "", name, Handle(activator), Handle(caller), const_cast<void*>(value), delay};
    const auto result = g_EntityOutputs.Dispatch(context, pre ? EVENT_HOOK_PRE : EVENT_HOOK_POST);
    if (!generic || result >= HOOK_STOP)
        return result;

    CBufferStringN<256> text;
    if (value)
        const_cast<CVariant*>(static_cast<const CVariant*>(value))->AssignTo(text);

    if (pre)
        return (std::max) (result, S2RDispatchHook<int32_t (*)(int32_t, int32_t, const char*, const char*, float)>(
                                       listener, context.caller, context.activator, name, text.Get(), delay));

    S2RDispatchListeners<void (*)(int32_t, int32_t, const char*, const char*, float)>(listener, context.caller, context.activator, name,
                                                                                      text.Get(), delay);
    return HOOK_CONTINUE;
}

S2RDamageInfo ReadDamage(const CTakeDamageInfo& info)
{
    S2RDamageInfo data{};
    data.inflictor = info.m_hInflictor.ToInt();
    data.attacker = info.m_hAttacker.ToInt();
    data.ability = info.m_hAbility.ToInt();
    data.damage = info.m_flDamage;
    data.damage_type = info.m_bitsDamageType;
    data.damage_custom = info.m_iDamageCustom;
    data.damage_flags = info.m_nDamageFlags;
    std::memcpy(data.damage_force, &info.m_vecDamageForce, sizeof(data.damage_force));
    std::memcpy(data.damage_position, &info.m_vecDamagePosition, sizeof(data.damage_position));
    std::memcpy(data.reported_position, &info.m_vecReportedPosition, sizeof(data.reported_position));
    std::memcpy(data.damage_direction, &info.m_vecDamageDirection, sizeof(data.damage_direction));
    data.hit_group = info.m_iHitGroupId;
    data.objects_penetrated = info.m_nNumObjectsPenetrated;
    data.friendly_fire_reduction = info.m_flFriendlyFireDamageReductionRatio;
    return data;
}

void WriteDamage(CTakeDamageInfo& info, const S2RDamageInfo& data)
{
    if (info.m_hAttacker.ToInt() != static_cast<uint32_t>(data.attacker))
        info.m_AttackerInfo.m_bNeedInit = true;
    info.m_hInflictor = CEntityHandle(static_cast<uint32_t>(data.inflictor));
    info.m_hAttacker = CEntityHandle(static_cast<uint32_t>(data.attacker));
    info.m_hAbility = CEntityHandle(static_cast<uint32_t>(data.ability));
    info.m_flDamage = data.damage;
    info.m_bitsDamageType = data.damage_type;
    info.m_iDamageCustom = data.damage_custom;
    info.m_nDamageFlags = static_cast<TakeDamageFlags_t>(data.damage_flags);
    std::memcpy(&info.m_vecDamageForce, data.damage_force, sizeof(data.damage_force));
    std::memcpy(&info.m_vecDamagePosition, data.damage_position, sizeof(data.damage_position));
    std::memcpy(&info.m_vecReportedPosition, data.reported_position, sizeof(data.reported_position));
    std::memcpy(&info.m_vecDamageDirection, data.damage_direction, sizeof(data.damage_direction));
    info.m_iHitGroupId = data.hit_group;
    info.m_nNumObjectsPenetrated = data.objects_penetrated;
    info.m_flFriendlyFireDamageReductionRatio = data.friendly_fire_reduction;
}

void AddResource(void* manifest, const char* resource)
{
    engine::AddManifestResource(static_cast<IEntityResourceManifest*>(manifest), resource);
}

}  // namespace

bool ListenerHooks::Initialize(char* error, std::size_t maxlen)
{
    Shutdown();

    void* damage = entities::GetTakeDamageAddress();
    void* output = g_GameData.ResolveSignature("CEntityIOOutput_FireOutputInternal", error, maxlen);
    if (!output)
        return false;

    void* acquire = g_GameData.ResolveSignature("CCSPlayer_ItemServices_CanAcquire", error, maxlen);
    if (!acquire)
        return false;

    void* round = engine::GetTerminateRoundAddress();
    void* commands = g_GameData.ResolveSignature("ProcessUsercmds", error, maxlen);
    if (!commands)
        return false;

    void* think = g_GameData.ResolveSignature("CCSPlayerPawnBase_PostThink", error, maxlen);
    if (!think)
        return false;

    auto** gameSystem = static_cast<void**>(utils::CModule::FindVirtualTable(damage, "CGameRulesGameSystem"));
    const int start = g_GameData.GetOffset("CBaseEntity::StartTouch");
    const int end = g_GameData.GetOffset("CBaseEntity::EndTouch");
    if (!gameSystem || start < 0 || end < 0)
    {
        utils::SetError(error, maxlen, "Source2Rust could not resolve listener virtual functions");
        return false;
    }

    m_StartTouch = std::make_unique<TouchHook>(start, this, &ListenerHooks::StartTouch, nullptr);
    m_EndTouch = std::make_unique<TouchHook>(end, this, &ListenerHooks::EndTouch, nullptr);

    m_PostThink = std::make_unique<KHook::Function<void, CEntityInstance*>>(reinterpret_cast<void (*)(CEntityInstance*)>(think), this,
                                                                            nullptr, &ListenerHooks::PostThink);

    m_TakeDamage =
        std::make_unique<DamageHook>(reinterpret_cast<int64_t (*)(CEntityInstance*, CTakeDamageInfo*, CTakeDamageResult*)>(damage), this,
                                     &ListenerHooks::TakeDamage, &ListenerHooks::TakeDamagePost);

    m_CanAcquire = std::make_unique<KHook::Function<int, void*, void*, int, uint64_t>>(
        reinterpret_cast<int (*)(void*, void*, int, uint64_t)>(acquire), this, nullptr, &ListenerHooks::CanAcquire);

    m_FireOutput =
        std::make_unique<OutputHook>(reinterpret_cast<void (*)(CEntityIOOutput*, CEntityInstance*, CEntityInstance*, CPulseArgumentPack*,
                                                               float, CPulseInputParamMap*, const CVariant*)>(output),
                                     this, &ListenerHooks::FireOutput, &ListenerHooks::FireOutputPost);

    m_TerminateRound = std::make_unique<KHook::Function<void, void*, float, int, int64_t>>(
        reinterpret_cast<void (*)(void*, float, int, int64_t)>(round), this, nullptr, &ListenerHooks::TerminateRound);

    m_ProcessUsercmds = std::make_unique<KHook::Function<void*, CEntityInstance*, CUserCmd*, int, bool, float>>(
        reinterpret_cast<void* (*) (CEntityInstance*, CUserCmd*, int, bool, float)>(commands), this, &ListenerHooks::ProcessUsercmds,
        nullptr);

    const auto manifestIndex = KHook::GetVtableIndex(&IGameSystem::OnBuildGameSessionManifest);
    m_BuildManifest = std::make_unique<KHook::Function<void, IGameSystem*, const EventBuildGameSessionManifest_t*>>(
        reinterpret_cast<void (*)(IGameSystem*, const EventBuildGameSessionManifest_t*)>(gameSystem[manifestIndex]), this,
        &ListenerHooks::BuildManifest, nullptr);

    m_CheckTransmit = std::make_unique<KHook::Virtual<ISource2GameEntities, void, CCheckTransmitInfo**, int, CBitVec<16384>&,
                                                      CBitVec<16384>&, const Entity2Networkable_t**, const uint16*, int>>(
        &ISource2GameEntities::CheckTransmit, this, nullptr, &ListenerHooks::CheckTransmit);
    m_CheckTransmit->Add(g_pSource2GameEntities);

    return true;
}

void ListenerHooks::Shutdown()
{
    if (m_CheckTransmit)
        m_CheckTransmit->Remove(g_pSource2GameEntities);
    m_CheckTransmit.reset();
    m_BuildManifest.reset();
    m_ProcessUsercmds.reset();
    m_TerminateRound.reset();
    m_FireOutput.reset();
    g_EntityOutputs.Clear();
    m_CanAcquire.reset();
    m_TakeDamage.reset();
    m_PostThink.reset();
    m_EndTouch.reset();
    m_StartTouch.reset();
    m_EntityTables.clear();
}

void ListenerHooks::AddEntity(CEntityInstance* entity)
{
    if (!m_StartTouch || (!s2r_listener_count(LISTENER_ON_ENTITY_START_TOUCH) && !s2r_listener_count(LISTENER_ON_ENTITY_END_TOUCH)))
        return;

    auto* table = *reinterpret_cast<void**>(entity);
    if (m_EntityTables.contains(table))
        return;
    const auto* info = entity->Schema_DynamicBinding().Get();
    if (!info)
        return;
    m_EntityTables.insert(table);
    if (!schema_access::detail::IsClass(info, "CBaseEntity"))
        return;

    m_StartTouch->AddGlobal(entity);
    m_EndTouch->AddGlobal(entity);
}

void ListenerHooks::RefreshEntities()
{
    if (!m_StartTouch || !g_pGameResourceServiceServer || !GameEntitySystem())
        return;
    if (!s2r_listener_count(LISTENER_ON_ENTITY_START_TOUCH) && !s2r_listener_count(LISTENER_ON_ENTITY_END_TOUCH))
        return;

    EntityInstanceIter_t iterator;
    for (auto* entity = iterator.First(); entity; entity = iterator.Next())
        AddEntity(entity);
}

KHook::Return<void> ListenerHooks::StartTouch(CEntityInstance* entity, CEntityInstance* other)
{
    if (s2r_listener_count(LISTENER_ON_ENTITY_START_TOUCH))
        S2RDispatchListeners<void (*)(int32_t, int32_t)>(LISTENER_ON_ENTITY_START_TOUCH, Handle(entity), Handle(other));
    return {KHook::Action::Ignore};
}

KHook::Return<void> ListenerHooks::EndTouch(CEntityInstance* entity, CEntityInstance* other)
{
    if (s2r_listener_count(LISTENER_ON_ENTITY_END_TOUCH))
        S2RDispatchListeners<void (*)(int32_t, int32_t)>(LISTENER_ON_ENTITY_END_TOUCH, Handle(entity), Handle(other));
    return {KHook::Action::Ignore};
}

KHook::Return<void> ListenerHooks::PostThink(CEntityInstance* pawn)
{
    if (s2r_listener_count(LISTENER_ON_POST_THINK))
        S2RDispatchListeners<void (*)(int32_t)>(LISTENER_ON_POST_THINK, Handle(pawn));
    return {KHook::Action::Ignore};
}

// Adapted from CounterStrikeSharp: src/core/managers/entity_manager.cpp.
// GPL-3.0-or-later; see THIRD_PARTY_NOTICES.md.
KHook::Return<int64_t> ListenerHooks::TakeDamage(CEntityInstance* entity, CTakeDamageInfo* info, CTakeDamageResult* result)
{
    if (s2r_listener_count(LISTENER_ON_ENTITY_TAKE_DAMAGE_PRE) || s2r_listener_count(LISTENER_ON_PLAYER_TAKE_DAMAGE_PRE))
    {
        auto data = ReadDamage(*info);
        int32_t action = S2RDispatchHook<int32_t (*)(int32_t, S2RDamageInfo*)>(LISTENER_ON_ENTITY_TAKE_DAMAGE_PRE, Handle(entity), &data);

        if (action != HOOK_STOP && s2r_listener_count(LISTENER_ON_PLAYER_TAKE_DAMAGE_PRE) && vscript::IsPlayerPawn(entity))
            action = (std::max) (action, S2RDispatchHook<int32_t (*)(int32_t, S2RDamageInfo*)>(LISTENER_ON_PLAYER_TAKE_DAMAGE_PRE,
                                                                                               Handle(entity), &data));

        WriteDamage(*info, data);
        if (action >= HOOK_HANDLED)
            return {KHook::Action::Supersede, 1};
    }

    // Adapted from CS2Fixes' TakeDamageOld detour. Copyright (C) 2023-2026 Source2ZE.
    // GPL-3.0-only; see LICENSE. Recall keeps the result alive through the engine call and Post hooks.
    if (!result)
    {
        // Pre hooks can change the amount after the public API has validated it.
        if (!std::isfinite(info->m_flDamage) || info->m_flDamage < -2147483648.0f || info->m_flDamage >= 2147483648.0f)
            return {KHook::Action::Supersede, 1};

        CTakeDamageResult damageResult(info);
        return KHook::Recall<int64_t (*)(CEntityInstance*, CTakeDamageInfo*, CTakeDamageResult*)>(nullptr, {KHook::Action::Ignore}, entity,
                                                                                                  info, &damageResult);
    }

    return {KHook::Action::Ignore};
}

KHook::Return<int64_t> ListenerHooks::TakeDamagePost(CEntityInstance* entity, CTakeDamageInfo* info, CTakeDamageResult* result)
{
    if (!s2r_listener_count(LISTENER_ON_ENTITY_TAKE_DAMAGE_POST) && !s2r_listener_count(LISTENER_ON_PLAYER_TAKE_DAMAGE_POST))
        return {KHook::Action::Ignore};
    if (KHook::WasOriginalFunctionSkipped())
        return {KHook::Action::Ignore};

    const auto data = ReadDamage(*info);
    const S2RDamageResult outcome{result->m_nHealthLost,         result->m_nHealthBefore,       result->m_flDamageDealt,
                                  result->m_flPreModifiedDamage, result->m_nTotalledHealthLost, result->m_flTotalledDamageDealt,
                                  result->m_bWasDamageSuppressed};
    S2RDispatchListeners<void (*)(int32_t, const S2RDamageInfo*, const S2RDamageResult*)>(LISTENER_ON_ENTITY_TAKE_DAMAGE_POST,
                                                                                          Handle(entity), &data, &outcome);
    if (s2r_listener_count(LISTENER_ON_PLAYER_TAKE_DAMAGE_POST) && vscript::IsPlayerPawn(entity))
        S2RDispatchListeners<void (*)(int32_t, const S2RDamageInfo*, const S2RDamageResult*)>(LISTENER_ON_PLAYER_TAKE_DAMAGE_POST,
                                                                                              Handle(entity), &data, &outcome);
    return {KHook::Action::Ignore};
}

KHook::Return<int> ListenerHooks::CanAcquire(void* services, void* item, int method, uint64_t)
{
    if (!s2r_listener_count(LISTENER_ON_CAN_ACQUIRE))
        return {KHook::Action::Ignore};

    static const auto chain = schema::GetOffset("CPlayerPawnComponent", hash_32_fnv1a_const("CPlayerPawnComponent"), "__m_pChainEntity",
                                                hash_32_fnv1a_const("__m_pChainEntity"));
    static const auto definition = schema::GetOffset("CEconItemView", hash_32_fnv1a_const("CEconItemView"), "m_iItemDefinitionIndex",
                                                     hash_32_fnv1a_const("m_iItemDefinitionIndex"));
    if (!chain.field || !definition.field)
        return {KHook::Action::Ignore};

    auto* pawn = reinterpret_cast<CNetworkVarChainer*>(static_cast<char*>(services) + chain.offset)->GetObject();
    const uint16_t itemDefinition = *reinterpret_cast<uint16_t*>(static_cast<char*>(item) + definition.offset);
    int32_t result = KHook::GetCurrentReturn<int>();
    const auto action = S2RDispatchHook<int32_t (*)(int32_t, uint16_t, int32_t, int32_t*)>(LISTENER_ON_CAN_ACQUIRE, Handle(pawn),
                                                                                           itemDefinition, method, &result);
    if (action >= HOOK_CHANGED)
        return {KHook::Action::Override, result};
    return {KHook::Action::Ignore};
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
// FireOutputInternal passes Pulse arguments fourth and the optional variant last.
KHook::Return<void> ListenerHooks::FireOutput(CEntityIOOutput* output, CEntityInstance* activator, CEntityInstance* caller,
                                              CPulseArgumentPack*, float delay, CPulseInputParamMap*, const CVariant* value)
{
    if (DispatchOutput(LISTENER_ON_ENTITY_OUTPUT_PRE, output, activator, caller, value, delay) >= HOOK_HANDLED)
        return {KHook::Action::Supersede};
    return {KHook::Action::Ignore};
}

KHook::Return<void> ListenerHooks::FireOutputPost(CEntityIOOutput* output, CEntityInstance* activator, CEntityInstance* caller,
                                                  CPulseArgumentPack*, float delay, CPulseInputParamMap*, const CVariant* value)
{
    if (!KHook::WasOriginalFunctionSkipped())
        DispatchOutput(LISTENER_ON_ENTITY_OUTPUT_POST, output, activator, caller, value, delay);
    return {KHook::Action::Ignore};
}

KHook::Return<void> ListenerHooks::TerminateRound(void*, float delay, int reason, int64_t)
{
    S2RDispatchListeners<void (*)(float, int32_t)>(LISTENER_ON_ROUND_TERMINATED, delay, reason);
    return {KHook::Action::Ignore};
}

KHook::Return<void> ListenerHooks::BuildManifest(IGameSystem*, const EventBuildGameSessionManifest_t* message)
{
    engine::PrecacheRegisteredResources(message->m_pResourceManifest);

    if (s2r_listener_count(LISTENER_ON_BUILD_GAME_SESSION_MANIFEST))
    {
        auto* previous = engine::SetResourceManifest(message->m_pResourceManifest);
        const S2RResourceManifest manifest{message->m_pResourceManifest, &AddResource};
        S2RDispatchListeners<void (*)(const S2RResourceManifest*)>(LISTENER_ON_BUILD_GAME_SESSION_MANIFEST, &manifest);
        engine::SetResourceManifest(previous);
    }

    return {KHook::Action::Ignore};
}

KHook::Return<void> ListenerHooks::CheckTransmit(ISource2GameEntities*, CCheckTransmitInfo** infos, int count, CBitVec<16384>&,
                                                 CBitVec<16384>&, const Entity2Networkable_t**, const uint16*, int)
{
    if (!s2r_listener_count(LISTENER_ON_CHECK_TRANSMIT))
        return {KHook::Action::Ignore};

    ListenerCollector listeners(LISTENER_ON_CHECK_TRANSMIT);
    for (int i = 0; i < count; ++i)
    {
        auto* info = infos[i];
        S2RTransmitInfo data{reinterpret_cast<uint64_t>(info)};
        for (std::size_t j = 0; j < listeners.total; ++j)
        {
            ActivePluginScope scope(listeners.owners[j]);
            reinterpret_cast<void (*)(int32_t, S2RTransmitInfo*)>(listeners.callbacks[j])(info->m_nPlayerSlot.Get(), &data);
        }
    }
    return {KHook::Action::Ignore};
}

}  // namespace source2rust
