/**
 * =============================================================================
 * CS2Fixes
 * Copyright (C) 2023-2026 Source2ZE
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
 */

#include "schema.hpp"

#include "../core_config.hpp"
#include "../logger.hpp"
#include "../memory.hpp"
#include "entity2/entitysystem.h"
#include "entity2/entityclass.h"
#include "schemasystem/schemasystem.h"
#include "interfaces/interfaces.h"
#include "source2rust_ffi.hpp"

#include <algorithm>
#include <chrono>
#include <map>
#include <set>
#include <string>
#include <string_view>
#include <tuple>

#include "tier0/memdbgon.h"

using SchemaKeyValueMap_t = std::map<uint32_t, SchemaKey>;
using SchemaTableMap_t = std::map<uint32_t, SchemaKeyValueMap_t>;

static constexpr uint32_t g_ChainKey = hash_32_fnv1a_const("__m_pChainEntity");

static bool ShouldWarnAboutField(uint32_t classKey, uint32_t memberKey)
{
    // A plugin can hit the same missing or restricted field on every tick.
    using Clock = std::chrono::steady_clock;
    static std::set<std::tuple<uintptr_t, uint32_t, uint32_t>> warned;
    static auto reset = Clock::now() + std::chrono::minutes(1);
    const auto now = Clock::now();

    if (now >= reset)
    {
        warned.clear();
        reset = now + std::chrono::minutes(1);
    }

    return warned.insert({rs_plugin_get_active(), classKey, memberKey}).second;
}

bool schema::IsFieldRestricted(const char* fieldName)
{
    // Field list adapted from CounterStrikeSharp's managed Schema.cs.
    // GPL-3.0-only; see THIRD_PARTY_NOTICES.md.
    static constexpr std::string_view fields[] = {
        "m_bIsValveDS",
        "m_bIsQuestEligible",
        "m_iEntityLevel",
        "m_iItemIDHigh",
        "m_iItemIDLow",
        "m_iAccountID",
        "m_iEntityQuality",
        "m_bInitialized",
        "m_szCustomName",
        "m_iAttributeDefinitionIndex",
        "m_iRawValue32",
        "m_iRawInitialValue32",
        "m_flValue",
        "m_flInitialValue",
        "m_bSetBonus",
        "m_nRefundableCurrency",
        "m_OriginalOwnerXuidLow",
        "m_OriginalOwnerXuidHigh",
        "m_nFallbackPaintKit",
        "m_nFallbackSeed",
        "m_flFallbackWear",
        "m_nFallbackStatTrak",
        "m_iCompetitiveWins",
        "m_iCompetitiveRanking",
        "m_iCompetitiveRankType",
        "m_iCompetitiveRankingPredicted_Win",
        "m_iCompetitiveRankingPredicted_Loss",
        "m_iCompetitiveRankingPredicted_Tie",
        "m_nActiveCoinRank",
        "m_nMusicID",
    };
    return std::find(std::begin(fields), std::end(fields), fieldName) != std::end(fields);
}

bool schema::CanAccessField(const SchemaKey& key)
{
    if (!key.restricted || !source2rust::g_CoreConfig.FollowCS2ServerGuidelines())
        return true;

    if (ShouldWarnAboutField(hash_32_fnv1a_const(key.owner->m_pName), hash_32_fnv1a_const(key.field->m_pName)))
        source2rust::logger::Write(LOG_WARN,
                                   (std::string("Schema access to '") + key.owner->m_pName + "::" + key.field->m_pName + "' is blocked by follow_cs2_server_guidelines").c_str());
    return false;
}

static void InitSchemaKeyValueMap(const SchemaClassInfoData_t* info, SchemaKeyValueMap_t& fields, const CNetworkSerializerCodeGenDatabase& database, bool chainOnly = false)
{
    const auto& classes = database.m_ClassInfos;
    const auto index = classes.Find(info->m_pName);
    const auto* serializer = index != classes.InvalidIndex() ? classes[index] : nullptr;

    for (int i = 0; i < info->m_nNumFields; ++i)
    {
        const auto& field = info->m_pFields[i];
        const auto hash = hash_32_fnv1a_const(field.m_pName);
        if (chainOnly && hash != g_ChainKey)
            continue;

#ifdef _DEBUG
        Message("%s::%s found at -> 0x%X - %p\n", info->m_pName, field.m_pName, field.m_nSingleInheritanceOffset, static_cast<const void*>(&field));
#endif

        SchemaKey key{};
        key.offset = field.m_nSingleInheritanceOffset;
        key.networked = serializer && serializer->FindField(field.m_pName);
        key.restricted = schema::IsFieldRestricted(field.m_pName);
        key.field = &field;
        key.owner = info;

        int size = 0;
        uint8 alignment = 0;
        if (field.m_pType && field.m_pType->GetSizeAndAlignment(size, alignment))
            key.size = size;

        fields.emplace(hash, key);
        if (chainOnly)
            return;
    }

    // Only __m_pChainEntity is inherited in this lookup table.
    if (!fields.contains(g_ChainKey) && info->m_nNumBaseClasses)
        InitSchemaKeyValueMap(info->m_pBaseClasses[0].m_pClass, fields, database, true);
}

static bool InitSchemaFieldsForClass(SchemaTableMap_t& tableMap, const char* className, uint32_t classKey)
{
    auto* system = GameEntitySystem();
    if (!g_pSchemaSystem || !system)
        return false;

    // CBaseEntity gives access to the shared serializer database, even for non-entity classes.
    auto* entityClass = system->FindClassByName("CBaseEntity");
    if (!entityClass || !entityClass->m_NetworkSerializerInfo || !entityClass->m_NetworkSerializerInfo->m_pDatabase)
        return false;
    const auto& database = *entityClass->m_NetworkSerializerInfo->m_pDatabase;

    CSchemaSystemTypeScope* pType = g_pSchemaSystem->FindTypeScopeForModule(MODULE_PREFIX "server" MODULE_EXT);

    if (!pType)
        return false;

    SchemaClassInfoData_t* pClassInfo = pType->FindDeclaredClass(className).Get();

    if (!pClassInfo)
    {
        SchemaKeyValueMap_t map;
        tableMap.insert(std::make_pair(classKey, map));

        source2rust::logger::Write(LOG_WARN, (std::string("InitSchemaFieldsForClass(): '") + className + "' was not found!").c_str());
        return false;
    }

    SchemaKeyValueMap_t& keyValueMap = tableMap.insert(std::make_pair(classKey, SchemaKeyValueMap_t())).first->second;

    InitSchemaKeyValueMap(pClassInfo, keyValueMap, database);

    return true;
}

SchemaKey schema::GetOffset(const char* className, uint32_t classKey, const char* memberName, uint32_t memberKey)
{
    static SchemaTableMap_t schemaTableMap;

    auto classEntry = schemaTableMap.find(classKey);
    if (classEntry == schemaTableMap.end())
    {
        if (!InitSchemaFieldsForClass(schemaTableMap, className, classKey))
            return {0, 0};

        classEntry = schemaTableMap.find(classKey);
    }

    const SchemaKeyValueMap_t& tableMap = classEntry->second;

    auto memberEntry = tableMap.find(memberKey);
    if (memberEntry == tableMap.end())
    {
        if (memberKey != g_ChainKey && ShouldWarnAboutField(classKey, memberKey))
            source2rust::logger::Write(LOG_WARN, (std::string("schema::GetOffset(): '") + memberName + "' was not found in '" + className + "'!").c_str());

        return {0, 0};
    }

    return memberEntry->second;
}

void NetworkVarStateChanged(uintptr_t pNetworkVar, uint32_t nOffset, uint32 nNetworkStateChangedOffset)
{
    NetworkStateChangedData data(nOffset);
    CALL_VIRTUAL(void, nNetworkStateChangedOffset, (void*) pNetworkVar, &data);
}

void EntityNetworkStateChanged(uintptr_t pEntity, uint nOffset)
{
    NetworkStateChangedData data(nOffset);
    reinterpret_cast<CEntityInstance*>(pEntity)->NetworkStateChanged(data);
}

void ChainNetworkStateChanged(uintptr_t pNetworkVarChainer, uint nLocalOffset)
{
    auto* chainer = reinterpret_cast<CNetworkVarChainer*>(pNetworkVarChainer);
    NetworkStateChangedData data(nLocalOffset);
    chainer->NetworkStateChanged(data);
}
