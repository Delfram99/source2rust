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
// Modified for Source2Rust.

#include "entities.hpp"

#include "gamedata.hpp"
#include "memory.hpp"
#include "sdk/schema.hpp"
#include "sdk/entity_io.hpp"
#include "sdk/damage_info.hpp"
#include "schemasystem/schemasystem.h"
#include "rust_abi.hpp"
#include "utils/utils.hpp"
#include "utils/virtual.hpp"
#include "entity2/entityclass.h"
#include "entity2/entitysystem.h"
#include "interfaces/interfaces.h"
#include "entity2/variant.h"

namespace source2rust::entities
{
namespace
{
CEntityInstance* (*g_FindByClassname)(CGameEntitySystem*, CEntityInstance*, const char*) = nullptr;
CEntityInstance* (*g_FindByName)(CGameEntitySystem*, CEntityInstance*, const char*, CEntityInstance*, CEntityInstance*, CEntityInstance*,
                                 IEntityFindFilter*) = nullptr;
CEntityInstance* (*g_Create)(const char*, int) = nullptr;
void (*g_DispatchSpawn)(CEntityInstance*, CEntityKeyValues*) = nullptr;
void (*g_AcceptInput)(CEntityInstance*, const char*, CEntityInstance*, CEntityInstance*, variant_t*) = nullptr;
void (*g_AddIOEvent)(CGameEntitySystem*, CEntityInstance*, const char*, CEntityInstance*, CEntityInstance*, variant_t*, float, void*,
                     void*) = nullptr;
void (*g_SetGroundEntity)(CEntityInstance*, CEntityInstance*, CEntityInstance*) = nullptr;
void (*g_SetMoveType)(CEntityInstance*, uint8_t, uint8_t) = nullptr;
void* (*g_WeaponVDataFromKey)(int, const char*) = nullptr;
int64_t (*g_TakeDamage)(CEntityInstance*, CTakeDamageInfo*, CTakeDamageResult*) = nullptr;
SchemaClassManipulatorFn_t g_DamageInfoManipulator = nullptr;
}  // namespace

bool Initialize(char* error, std::size_t maxlen)
{
    g_TakeDamage = reinterpret_cast<decltype(g_TakeDamage)>(g_GameData.ResolveSignature("CBaseEntity_TakeDamageOld", error, maxlen));
    if (!g_TakeDamage)
        return false;

    auto* scope = g_pSchemaSystem->FindTypeScopeForModule(MODULE_PREFIX "server" MODULE_EXT);
    auto* damageInfo = scope ? scope->FindDeclaredClass("CTakeDamageInfo").Get() : nullptr;
    if (!damageInfo || damageInfo->m_nSize != sizeof(CTakeDamageInfo) || damageInfo->m_nAlignment > alignof(CTakeDamageInfo) ||
        !damageInfo->m_pfnManipulator)
    {
        utils::SetError(error, maxlen, "Source2Rust could not resolve a compatible CTakeDamageInfo constructor");
        return false;
    }
    g_DamageInfoManipulator = damageInfo->m_pfnManipulator;

    g_FindByClassname = reinterpret_cast<decltype(g_FindByClassname)>(
        g_GameData.ResolveSignature("CGameEntitySystem_FindEntityByClassName", error, maxlen));
    if (!g_FindByClassname)
        return false;

    g_FindByName =
        reinterpret_cast<decltype(g_FindByName)>(g_GameData.ResolveSignature("CGameEntitySystem_FindEntityByName", error, maxlen));
    if (!g_FindByName)
        return false;

    g_Create = reinterpret_cast<decltype(g_Create)>(g_GameData.ResolveSignature("CreateEntityByName", error, maxlen));
    if (!g_Create)
        return false;

    g_DispatchSpawn = reinterpret_cast<decltype(g_DispatchSpawn)>(g_GameData.ResolveSignature("DispatchSpawn", error, maxlen));
    if (!g_DispatchSpawn)
        return false;

    g_AcceptInput = reinterpret_cast<decltype(g_AcceptInput)>(g_GameData.ResolveSignature("CEntityInstance_AcceptInput", error, maxlen));
    if (!g_AcceptInput)
        return false;

    g_AddIOEvent = reinterpret_cast<decltype(g_AddIOEvent)>(g_GameData.ResolveSignature("CEntitySystem_AddEntityIOEvent", error, maxlen));
    if (!g_AddIOEvent)
        return false;

    g_SetGroundEntity = reinterpret_cast<decltype(g_SetGroundEntity)>(g_GameData.ResolveSignature("SetGroundEntity", error, maxlen));
    if (!g_SetGroundEntity)
        return false;

    g_SetMoveType = reinterpret_cast<decltype(g_SetMoveType)>(g_GameData.ResolveSignature("CBaseEntity_SetMoveType", error, maxlen));
    if (!g_SetMoveType)
        return false;

    g_WeaponVDataFromKey =
        reinterpret_cast<decltype(g_WeaponVDataFromKey)>(g_GameData.ResolveSignature("GetCSWeaponDataFromKey", error, maxlen));
    if (!g_WeaponVDataFromKey)
        return false;

    for (const char* name : {"CBaseEntity::SetOwner", "CBaseEntity::Use", "CBaseEntity::StartTouch", "CBaseEntity::Touch",
                             "CBaseEntity::EndTouch", "PassesTriggerFilters"})
    {
        if (g_GameData.GetOffset(name) < 0)
        {
            utils::SetError(error, maxlen, "Source2Rust gamedata is missing an entity operation offset");
            return false;
        }
    }

    return true;
}

CGameEntitySystem* System()
{
    return g_pGameResourceServiceServer ? GameEntitySystem() : nullptr;
}

CEntityInstance* FromHandle(int handle)
{
    auto* system = System();
    return system ? system->GetEntityInstance(CEntityHandle(static_cast<uint32_t>(handle))) : nullptr;
}

int Handle(CEntityInstance* entity)
{
    return entity ? entity->GetRefEHandle().ToInt() : INVALID_EHANDLE_INDEX;
}

CEntityInstance* FindByClassname(CGameEntitySystem* system, CEntityInstance* start, const char* name)
{
    return g_FindByClassname(system, start, name);
}

CEntityInstance* FindByName(CGameEntitySystem* system, CEntityInstance* start, const char* name)
{
    return g_FindByName(system, start, name, nullptr, nullptr, nullptr, nullptr);
}

CEntityInstance* Create(const char* classname)
{
    return g_Create(classname, -1);
}

void DispatchSpawn(CEntityInstance* entity, CEntityKeyValues* keyValues)
{
    g_DispatchSpawn(entity, keyValues);
}

void* GetTakeDamageAddress()
{
    return reinterpret_cast<void*>(g_TakeDamage);
}

void TakeDamage(CEntityInstance* entity, CEntityInstance* inflictor, CEntityInstance* attacker, CEntityInstance* ability,
                const S2RDamageParams& params)
{
    // CS2Fixes constructs CTakeDamageInfo through its schema manipulator, then calls TakeDamageOld.
    // Keep the engine-owned object on the stack and use its destructor for any internal allocations.
    alignas(CTakeDamageInfo) std::byte storage[sizeof(CTakeDamageInfo)];
    auto* info = reinterpret_cast<CTakeDamageInfo*>(storage);
    g_DamageInfoManipulator(SCHEMA_CLASS_MANIPULATOR_ACTION_CONSTRUCT_IN_PLACE, info);

    info->m_hInflictor = CEntityHandle(static_cast<uint32_t>(Handle(inflictor)));
    info->m_hAttacker = CEntityHandle(static_cast<uint32_t>(Handle(attacker)));
    info->m_hAbility = CEntityHandle(static_cast<uint32_t>(Handle(ability)));

    info->m_flDamage = params.damage;
    info->m_bitsDamageType = params.damage_type;
    info->m_nDamageFlags = static_cast<TakeDamageFlags_t>(params.damage_flags);
    info->m_vecDamageForce.Init(params.force[0], params.force[1], params.force[2]);
    info->m_vecDamagePosition.Init(params.position[0], params.position[1], params.position[2]);

    // The damage hook supplies the result after Pre listeners have modified the input.
    g_TakeDamage(entity, info, nullptr);
    g_DamageInfoManipulator(SCHEMA_CLASS_MANIPULATOR_ACTION_DESCTRUCT_IN_PLACE, info);
}

bool Remove(CEntityInstance* entity)
{
    static auto remove = entity->m_pEntity->m_pClass->m_NameToThinkFunc("CBaseEntitySUB_Remove");
    if (!remove)
        return false;

    (entity->*remove)();
    return true;
}

void AcceptInput(CEntityInstance* entity, const char* input, CEntityInstance* activator, CEntityInstance* caller, const char* value)
{
    variant_t parameter(value, false);
    g_AcceptInput(entity, input, activator, caller, &parameter);
}

void QueueInput(CGameEntitySystem* system, CEntityInstance* entity, const char* input, CEntityInstance* activator, CEntityInstance* caller,
                const char* value, float delay)
{
    variant_t parameter(value);
    g_AddIOEvent(system, entity, input, activator, caller, &parameter, delay, nullptr, nullptr);
}

void SetOwner(CEntityInstance* entity, CEntityInstance* owner)
{
    static const int offset = g_GameData.GetOffset("CBaseEntity::SetOwner");
    CALL_VIRTUAL(void, offset, entity, owner);
}

void SetGroundEntity(CEntityInstance* entity, CEntityInstance* ground)
{
    g_SetGroundEntity(entity, ground, nullptr);
}

bool PassesTriggerFilters(CEntityInstance* trigger, CEntityInstance* other)
{
    static const int offset = g_GameData.GetOffset("PassesTriggerFilters");
    return CALL_VIRTUAL(bool, offset, trigger, other);
}

void Use(CEntityInstance* entity, CEntityInstance* activator, CEntityInstance* caller, const char* value, int outputId)
{
    InputData_t input{activator, caller, variant_t(value, false), outputId};
    static const int offset = g_GameData.GetOffset("CBaseEntity::Use");
    CALL_VIRTUAL(void, offset, entity, &input);
}

void StartTouch(CEntityInstance* entity, CEntityInstance* other)
{
    static const int offset = g_GameData.GetOffset("CBaseEntity::StartTouch");
    CALL_VIRTUAL(void, offset, entity, other);
}

void Touch(CEntityInstance* entity, CEntityInstance* other)
{
    static const int offset = g_GameData.GetOffset("CBaseEntity::Touch");
    CALL_VIRTUAL(void, offset, entity, other);
}

void EndTouch(CEntityInstance* entity, CEntityInstance* other)
{
    static const int offset = g_GameData.GetOffset("CBaseEntity::EndTouch");
    CALL_VIRTUAL(void, offset, entity, other);
}

bool SetMoveType(CEntityInstance* entity, int moveType)
{
    static const auto collide = schema::GetOffset("CBaseEntity", hash_32_fnv1a_const("CBaseEntity"), "m_MoveCollide",
                                                  hash_32_fnv1a_const("m_MoveCollide"));
    if (!collide.field)
        return false;

    const auto moveCollide = *reinterpret_cast<uint8_t*>(reinterpret_cast<char*>(entity) + collide.offset);
    g_SetMoveType(entity, static_cast<uint8_t>(moveType), moveCollide);
    return true;
}

void Teleport(CEntityInstance* entity, const Vector* position, const QAngle* angles, const Vector* velocity)
{
    static const int offset = g_GameData.GetOffset("Teleport");
    CALL_VIRTUAL(void, offset, entity, position, angles, velocity);
}

void* WeaponVDataFromKey(const char* name)
{
    return g_WeaponVDataFromKey(-1, name);
}
}  // namespace source2rust::entities
