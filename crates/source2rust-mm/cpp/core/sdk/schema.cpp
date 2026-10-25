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

#include <map>
#include <algorithm>
#include <string_view>
#include <string>

#include "tier0/memdbgon.h"

using SchemaKeyValueMap_t = std::map<uint32_t, SchemaKey>;
using SchemaTableMap_t = std::map<uint32_t, SchemaKeyValueMap_t>;

static constexpr uint32_t g_ChainKey = hash_32_fnv1a_const("__m_pChainEntity");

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

    source2rust::logger::Write(LOG_WARN, (std::string("Schema access to '") + key.owner->m_pName + "::" + key.field->m_pName +
                                        "' is blocked by follow_cs2_server_guidelines").c_str());
    return false;
}

static bool IsFieldNetworked(const char* cppName, SchemaClassFieldData_t& field)
{
    if (!GameEntitySystem())
        return false;

    // Just use a random class to get access to the full database, as some schema classes don't have entity representations
    CNetworkSerializerCodeGenDatabase* pDatabase = GameEntitySystem()->FindClassByName("CBaseEntity")->m_NetworkSerializerInfo->m_pDatabase;
    int index = pDatabase->m_ClassInfos.Find(cppName);

    if (index == pDatabase->m_ClassInfos.InvalidIndex())
        return false;

    if (pDatabase->m_ClassInfos[index]->FindField(field.m_pName))
        return true;

    return false;
}

// Try to recursively find __m_pChainEntity in base classes
// (e.g. CCSGameRules -> CTeamplayRules -> CMultiplayRules -> CGameRules, in this case it's in CGameRules)
static void InitChainOffset(SchemaClassInfoData_t* pClassInfo, SchemaKeyValueMap_t& keyValueMap)
{
    short fieldsSize = pClassInfo->m_nNumFields;
    SchemaClassFieldData_t* pFields = pClassInfo->m_pFields;

    for (int i = 0; i < fieldsSize; ++i)
    {
        SchemaClassFieldData_t& field = pFields[i];

        if (hash_32_fnv1a_const(field.m_pName) != g_ChainKey)
            continue;

        std::pair<uint32_t, SchemaKey> keyValuePair;
        keyValuePair.first = g_ChainKey;
        keyValuePair.second.offset = field.m_nSingleInheritanceOffset;
        keyValuePair.second.networked = IsFieldNetworked(pClassInfo->m_pName, field);
        keyValuePair.second.restricted = schema::IsFieldRestricted(field.m_pName);
        keyValuePair.second.field = &field;
        keyValuePair.second.owner = pClassInfo;

        int size = 0;
        uint8 alignment = 0;
        if (field.m_pType && field.m_pType->GetSizeAndAlignment(size, alignment))
            keyValuePair.second.size = size;

        keyValueMap.insert(keyValuePair);
        return;
    }

    // Not the base class yet, keep looking
    if (pClassInfo->m_nNumBaseClasses)
        return InitChainOffset(pClassInfo->m_pBaseClasses[0].m_pClass, keyValueMap);
}

static void InitSchemaKeyValueMap(SchemaClassInfoData_t* pClassInfo, SchemaKeyValueMap_t& keyValueMap)
{
    short fieldsSize = pClassInfo->m_nNumFields;
    SchemaClassFieldData_t* pFields = pClassInfo->m_pFields;

    for (int i = 0; i < fieldsSize; ++i)
    {
        SchemaClassFieldData_t& field = pFields[i];

#ifdef _DEBUG
        Message("%s::%s found at -> 0x%X - %p\n", pClassInfo->m_pName, field.m_pName, field.m_nSingleInheritanceOffset,
                static_cast<void*>(&field));
#endif

        std::pair<uint32_t, SchemaKey> keyValuePair;
        keyValuePair.first = hash_32_fnv1a_const(field.m_pName);
        keyValuePair.second.offset = field.m_nSingleInheritanceOffset;
        keyValuePair.second.networked = IsFieldNetworked(pClassInfo->m_pName, field);
        keyValuePair.second.restricted = schema::IsFieldRestricted(field.m_pName);
        keyValuePair.second.field = &field;
        keyValuePair.second.owner = pClassInfo;

        int size = 0;
        uint8 alignment = 0;
        if (field.m_pType && field.m_pType->GetSizeAndAlignment(size, alignment))
            keyValuePair.second.size = size;

        keyValueMap.insert(keyValuePair);
    }

    // If this is a child class there might be a parent class with __m_pChainEntity
    if (!keyValueMap.contains(g_ChainKey) && pClassInfo->m_nNumBaseClasses)
        InitChainOffset(pClassInfo->m_pBaseClasses[0].m_pClass, keyValueMap);
}

static bool InitSchemaFieldsForClass(SchemaTableMap_t& tableMap, const char* className, uint32_t classKey)
{
    if (!g_pSchemaSystem || !g_pGameResourceServiceServer || !GameEntitySystem())
        return false;

    auto* entityClass = GameEntitySystem()->FindClassByName("CBaseEntity");
    if (!entityClass || !entityClass->m_NetworkSerializerInfo || !entityClass->m_NetworkSerializerInfo->m_pDatabase)
        return false;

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

    InitSchemaKeyValueMap(pClassInfo, keyValueMap);

    return true;
}

int16_t schema::FindChainOffset(const char* className, uint32_t classNameHash)
{
    return schema::GetOffset(className, classNameHash, "__m_pChainEntity", g_ChainKey).offset;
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
        if (memberKey != g_ChainKey)
            source2rust::logger::Write(LOG_WARN,
                                      (std::string("schema::GetOffset(): '") + memberName + "' was not found in '" + className + "'!").c_str());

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
