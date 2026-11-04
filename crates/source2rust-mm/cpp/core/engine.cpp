#include "engine.hpp"

#include "gamedata.hpp"
#include "sdk/schema_access.hpp"
#include "gameentitysystem.h"
#include "recipientfilter.h"
#include "sdk/sound.hpp"
#include "entity2/entitysystem.h"
#include "entity2/entityinstance.h"
#include "interfaces/interfaces.h"
#include "engine2/ivengineserver2.h"
#include "tier0/utlsymbollarge.h"

#include <array>
#include <bit>
#include <limits>
#include <map>
#include <string>
#include <set>
#include <utility>

namespace source2rust::engine
{
namespace
{
IEntityResourceManifest* g_Manifest = nullptr;
std::set<std::string, std::less<>> g_Resources;
std::map<std::string, std::set<uintptr_t>, std::less<>> g_RegisteredResources;
int32_t g_RulesProxy = INVALID_EHANDLE_INDEX;
std::array<int32_t, 4> g_Teams{-1, -1, -1, -1};
void (*g_TerminateRound)(void*, float, unsigned int, int64_t) = nullptr;

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
int (*g_DispatchParticle)(const char*, int, CEntityInstance*, char, CUtlSymbolLarge, bool, int, IRecipientFilter*, uint8_t*) = nullptr;

StartSoundEventInfo (*g_EmitSoundFilter)(IRecipientFilter&, CEntityIndex, const EmitSound_t&) = nullptr;

int32_t FindEntity(int32_t& cached, const char* classname, int team = -1)
{
    if (!g_pGameResourceServiceServer)
        return INVALID_EHANDLE_INDEX;
    auto* system = GameEntitySystem();
    if (!system)
        return INVALID_EHANDLE_INDEX;
    if (system->GetEntityInstance(CEntityHandle(static_cast<uint32_t>(cached))))
        return cached;

    EntityInstanceByClassIter_t iterator(classname);
    for (auto* entity = iterator.First(); entity; entity = iterator.Next())
    {
        const auto handle = static_cast<int32_t>(entity->GetRefEHandle().ToInt());
        if (team >= 0)
        {
            const S2RSchemaField path[]{
                {"CBaseEntity", "m_iTeamNum", -1}
            };
            const S2RSchemaObject object{handle, path, 1};
            uint8_t number = 0;
            if (!schema_access::ReadValue(&object, S2RSchemaValueType::UInt8, &number, sizeof(number)) || number != team)
                continue;
        }
        cached = handle;
        return cached;
    }
    cached = INVALID_EHANDLE_INDEX;
    return cached;
}
}  // namespace

bool Initialize(char* error, std::size_t maxlen)
{
    g_TerminateRound = reinterpret_cast<decltype(g_TerminateRound)>(g_GameData.ResolveSignature("CGameRules_TerminateRound", error, maxlen));
    if (!g_TerminateRound)
        return false;
    g_EmitSoundFilter = reinterpret_cast<decltype(g_EmitSoundFilter)>(g_GameData.ResolveSignature("CBaseEntity_EmitSoundFilter", error, maxlen));
    if (!g_EmitSoundFilter)
        return false;
    g_DispatchParticle = reinterpret_cast<decltype(g_DispatchParticle)>(g_GameData.ResolveSignature("DispatchParticleEffect", error, maxlen));
    return g_DispatchParticle != nullptr;
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
void DispatchParticle(CEntityInstance* entity, const char* name, int attachment, int8_t attachmentPoint, const char* attachmentName, uint64_t recipients)
{
    CRecipientFilter filter;
    filter.MakeReliable();
    while (recipients)
    {
        filter.AddRecipient(CPlayerSlot(std::countr_zero(recipients)));
        recipients &= recipients - 1;
    }
    g_DispatchParticle(name, attachment, entity, static_cast<char>(attachmentPoint), CUtlSymbolLarge(attachmentName), false, 0, &filter, nullptr);
}

void* GetTerminateRoundAddress()
{
    return reinterpret_cast<void*>(g_TerminateRound);
}

void Shutdown()
{
    OnMapEnd();
    g_RegisteredResources.clear();
    g_TerminateRound = nullptr;
    g_DispatchParticle = nullptr;
    g_EmitSoundFilter = nullptr;
}

void OnMapEnd()
{
    g_Manifest = nullptr;
    g_Resources.clear();
    g_RulesProxy = INVALID_EHANDLE_INDEX;
    g_Teams.fill(INVALID_EHANDLE_INDEX);
}

IEntityResourceManifest* SetResourceManifest(IEntityResourceManifest* manifest)
{
    return std::exchange(g_Manifest, manifest);
}

void AddManifestResource(IEntityResourceManifest* manifest, const char* resource)
{
    manifest->AddResource(resource);
    g_Resources.emplace(resource);
}

void PrecacheRegisteredResources(IEntityResourceManifest* manifest)
{
    for (const auto& [resource, owners] : g_RegisteredResources)
        AddManifestResource(manifest, resource.c_str());
}

bool PrecacheResource(const char* resource, uintptr_t owner)
{
    if (!owner || !resource || !*resource)
        return false;
    g_RegisteredResources[resource].insert(owner);
    if (g_Manifest)
        AddManifestResource(g_Manifest, resource);
    return true;
}

void ClearPluginResources(uintptr_t owner)
{
    for (auto it = g_RegisteredResources.begin(); it != g_RegisteredResources.end();)
    {
        it->second.erase(owner);
        if (it->second.empty())
            it = g_RegisteredResources.erase(it);
        else
            ++it;
    }
}

bool IsResourcePrecached(const char* resource)
{
    return resource && (g_Resources.contains(resource) || g_pEngineServer->IsGenericPrecached(resource));
}

int32_t GameRulesProxy()
{
    return FindEntity(g_RulesProxy, "cs_gamerules");
}

S2RSchemaObject GameRulesObject()
{
    static const S2RSchemaField path[]{
        {"CCSGameRulesProxy", "m_pGameRules", -1}
    };
    return {GameRulesProxy(), path, 1};
}

int32_t TeamManager(int32_t team)
{
    if (team < 0 || team >= static_cast<int>(g_Teams.size()))
        return INVALID_EHANDLE_INDEX;
    return FindEntity(g_Teams[team], "cs_team_manager", team);
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
bool TerminateRound(float delay, int32_t reason)
{
    auto object = GameRulesObject();
    void* rules = schema_access::ResolveObjectPointer(&object, "CCSGameRules");
    if (!rules)
        return false;
    g_TerminateRound(rules, delay, reason, 0);
    return true;
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
bool EmitSoundToClient(int32_t slot, const char* name, float volume, int32_t flags, int32_t pitch, float x, float y, float z, float time)
{
    if (slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT || !name || !*name || pitch < (std::numeric_limits<int16_t>::min)() || pitch > (std::numeric_limits<int16_t>::max)() ||
        flags < 0 || flags > 255)
        return false;
    CReliableSingleUserRecipientFilter filter{CPlayerSlot(slot)};
    EmitSound_t params;
    params.m_pSoundName = name;
    params.m_flVolume = volume;
    params.m_nPitch = static_cast<int16_t>(pitch);
    params.m_unk101 = (flags & 1) != 0;
    params.m_unk102 = (flags & 2) != 0;
    params.m_unk103 = (flags & 4) != 0;
    params.m_bFindSourceSoundscape = (flags & 8) != 0;
    params.m_bUseOrigin = (flags & 16) != 0;
    params.m_vecOrigin = Vector(x, y, z);
    params.m_flSoundTime = time;
    g_EmitSoundFilter(filter, CEntityIndex(slot + 1), params);
    return true;
}
}  // namespace source2rust::engine
