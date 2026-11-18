#include "entities.hpp"

#include "../core/sdk/schema_access.hpp"
#include "../core/sdk/schema_internal.hpp"
#include "../core/sdk/vscript.hpp"
#include "../core/gamedata.hpp"
#include "../core/entities.hpp"
#include "entity2/entitykeyvalues.h"
#include "entity2/entitysystem.h"
#include "gameentitysystem.h"

#include <cmath>

namespace source2rust
{

namespace
{
CEntityInstance* Instance(const S2RSchemaObject* object, const char* className = "CEntityInstance")
{
    return static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, className));
}

bool ResolveWeaponData(const S2RSchemaObject* object, schema_access::detail::Value& value)
{
    using namespace schema_access::detail;
    return ResolveValue(object, value) && ResolveVData(value) && IsClass(value.owner.info, "CCSWeaponBaseVData");
}

bool ReadWeaponData(const S2RSchemaObject* object, const char* field, int32_t* outValue)
{
    using namespace schema_access::detail;
    Value value;
    return outValue && ResolveWeaponData(object, value) && ResolveMember(value, "CCSWeaponBaseVData", field) &&
           ReadResolved(value, S2RSchemaValueType::Enum32, reinterpret_cast<uint8_t*>(outValue), sizeof(*outValue));
}
}  // namespace

static int CollisionRulesChangedIndex()
{
    static const int index = g_GameData.GetOffset("CollisionRulesChanged");
    return index;
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
bool SetEntityCollisionGroup(const S2RSchemaObject* object, uint8_t group) noexcept
{
    using namespace schema_access::detail;

    const int index = CollisionRulesChangedIndex();
    Value value;
    value.trackNotifications = true;
    if (index < 0 || !ResolveValue(object, value) || !ResolveMember(value, "CBaseEntity", "m_pCollision"))
        return false;

    auto* entity = value.owner.pointer;
    Value collisionGroup = value;
    if (!ResolveMember(collisionGroup, "CCollisionProperty", "m_CollisionGroup") || !ResolveMember(value, "CCollisionProperty", "m_collisionAttribute") ||
        !ResolveMember(value, "VPhysicsCollisionAttribute_t", "m_nCollisionGroup"))
        return false;

    if (!CompatibleValue(collisionGroup, S2RSchemaValueType::UInt8, sizeof(group)) || !CanNotify(collisionGroup, true) ||
        !CompatibleValue(value, S2RSchemaValueType::UInt8, sizeof(group)) || !CanNotify(value, true))
        return false;

    *collisionGroup.address = group;
    *value.address = group;
    collisionGroup.notification.Send();
    value.notification.Send();
    CALL_VIRTUAL(void, index, entity);
    return true;
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
bool EntityCollisionRulesChanged(const S2RSchemaObject* object) noexcept
{
    const int index = CollisionRulesChangedIndex();
    auto* entity = schema_access::ResolveObjectPointer(object, "CBaseEntity");
    if (index < 0 || !entity)
        return false;

    CALL_VIRTUAL(void, index, entity);
    return true;
}

bool SetEntityModel(const S2RSchemaObject* object, const char* model) noexcept
{
    if (!model || !*model)
        return false;

    auto* entity = static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, "CBaseModelEntity"));
    if (!entity)
        return false;

    vscript::SetModel(entity, model);
    return true;
}

bool SetEntityGravity(const S2RSchemaObject* object, float scale) noexcept
{
    auto* entity = static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, "CBaseEntity"));
    if (!entity)
        return false;

    vscript::SetGravity(entity, scale);
    return true;
}

bool SetEntityName(const S2RSchemaObject* object, const char* name) noexcept
{
    if (!name)
        return false;

    auto* entity = static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, "CBaseEntity"));
    if (!entity)
        return false;

    vscript::SetEntityName(entity, name);
    return true;
}

bool IsEntityPlayerPawn(const S2RSchemaObject* object, uint8_t* outValue) noexcept
{
    if (!outValue)
        return false;

    auto* entity = static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, "CBaseEntity"));
    if (!entity)
        return false;

    *outValue = vscript::IsPlayerPawn(entity);
    return true;
}

bool IsEntityPlayerController(const S2RSchemaObject* object, uint8_t* outValue) noexcept
{
    if (!outValue)
        return false;

    auto* entity = static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, "CBaseEntity"));
    if (!entity)
        return false;

    *outValue = vscript::IsPlayerController(entity);
    return true;
}

int32_t EntityIndexToHandle(int32_t entityIndex) noexcept
{
    auto* system = entities::System();
    return system ? entities::Handle(system->GetEntityInstance(CEntityIndex(entityIndex))) : INVALID_EHANDLE_INDEX;
}

int32_t EntityHandleToIndex(int32_t entityHandle) noexcept
{
    return CEntityHandle(static_cast<uint32_t>(entityHandle)).GetEntryIndex();
}

bool IsValidEntity(int32_t entityHandle) noexcept
{
    auto* entity = entities::FromHandle(entityHandle);
    return entity && !(entity->m_pEntity->m_flags & (EF_MARKED_FOR_DELETE | EF_DELETE_IN_PROGRESS | EF_IS_CONSTRUCTION_IN_PROGRESS));
}

int32_t GetEntityHandle(const S2RSchemaObject* object) noexcept
{
    return entities::Handle(Instance(object));
}

const char* GetEntityClassname(const S2RSchemaObject* object) noexcept
{
    auto* entity = Instance(object);
    return entity ? entity->GetClassname() : nullptr;
}

const char* GetEntityName(const S2RSchemaObject* object) noexcept
{
    auto* entity = Instance(object);
    return entity ? entity->m_pEntity->m_name.String() : nullptr;
}

int32_t FindEntityByClassname(int32_t startHandle, const char* classname) noexcept
{
    auto* system = entities::System();
    if (!system || !classname || !*classname)
        return INVALID_EHANDLE_INDEX;
    auto* start = system->GetEntityInstance(CEntityHandle(static_cast<uint32_t>(startHandle)));
    if (startHandle != INVALID_ENTITY_HANDLE && !start)
        return INVALID_EHANDLE_INDEX;
    return entities::Handle(entities::FindByClassname(system, start, classname));
}

int32_t FindEntityByName(int32_t startHandle, const char* name) noexcept
{
    auto* system = entities::System();
    if (!system || !name || !*name)
        return INVALID_EHANDLE_INDEX;
    auto* start = system->GetEntityInstance(CEntityHandle(static_cast<uint32_t>(startHandle)));
    if (startHandle != INVALID_ENTITY_HANDLE && !start)
        return INVALID_EHANDLE_INDEX;
    return entities::Handle(entities::FindByName(system, start, name));
}

int32_t GetFirstActiveEntity() noexcept
{
    auto* system = entities::System();
    auto* identity = system ? system->m_EntityList.m_pFirstActiveEntity : nullptr;
    return identity ? identity->GetRefEHandle().ToInt() : INVALID_EHANDLE_INDEX;
}

int32_t GetNextActiveEntity(int32_t entityHandle) noexcept
{
    auto* entity = entities::FromHandle(entityHandle);
    auto* next = entity ? entity->m_pEntity->m_pNext : nullptr;
    return next ? next->GetRefEHandle().ToInt() : INVALID_EHANDLE_INDEX;
}

int32_t CreateEntityByName(const char* classname) noexcept
{
    if (!classname || !*classname || !entities::System())
        return INVALID_EHANDLE_INDEX;
    return entities::Handle(entities::Create(classname));
}

int32_t SpawnEntityByClassname(const char* classname, uint64_t keyValues) noexcept
{
    auto* system = entities::System();
    auto* keys = reinterpret_cast<CEntityKeyValues*>(keyValues);
    // A queued key set is read-only, so the SDK cannot replace its classname.
    if (!system || !classname || !*classname || (keys && keys->IsQueuedForSpawn()))
        return INVALID_EHANDLE_INDEX;

    return entities::Handle(system->SpawnEntityByClassname(classname, keys));
}

bool DispatchEntitySpawn(const S2RSchemaObject* object, uint64_t keyValues) noexcept
{
    auto* entity = Instance(object);
    if (!entity)
        return false;
    entities::DispatchSpawn(entity, reinterpret_cast<CEntityKeyValues*>(keyValues));
    return true;
}

bool RemoveEntity(const S2RSchemaObject* object) noexcept
{
    auto* entity = Instance(object, "CBaseEntity");
    return entity && entities::Remove(entity);
}

bool AcceptEntityInput(const S2RSchemaObject* object, const char* inputName, const S2RSchemaObject* activatorObject, const S2RSchemaObject* callerObject,
                       const char* value) noexcept
{
    auto* entity = Instance(object);
    if (!entity || !inputName || !*inputName || !value)
        return false;
    auto* activator = activatorObject ? Instance(activatorObject) : nullptr;
    auto* caller = callerObject ? Instance(callerObject) : nullptr;
    if ((activatorObject && !activator) || (callerObject && !caller))
        return false;
    entities::AcceptInput(entity, inputName, activator, caller, value);
    return true;
}

bool QueueEntityInput(const S2RSchemaObject* object, const char* inputName, const S2RSchemaObject* activatorObject, const S2RSchemaObject* callerObject, const char* value,
                      float delay) noexcept
{
    auto* entity = Instance(object);
    if (!entity || !inputName || !*inputName || !value || !std::isfinite(delay))
        return false;
    auto* activator = activatorObject ? Instance(activatorObject) : nullptr;
    auto* caller = callerObject ? Instance(callerObject) : nullptr;
    if ((activatorObject && !activator) || (callerObject && !caller))
        return false;
    entities::QueueInput(entities::System(), entity, inputName, activator, caller, value, delay);
    return true;
}

bool SetEntityOwner(const S2RSchemaObject* object, const S2RSchemaObject* ownerObject) noexcept
{
    auto* entity = Instance(object, "CBaseEntity");
    auto* owner = ownerObject ? Instance(ownerObject, "CBaseEntity") : nullptr;
    if (!entity || (ownerObject && !owner))
        return false;
    entities::SetOwner(entity, owner);
    return true;
}

bool TakeEntityDamage(const S2RSchemaObject* object, const S2RSchemaObject* inflictorObject, const S2RSchemaObject* attackerObject, const S2RSchemaObject* abilityObject,
                      const S2RDamageParams* params) noexcept
{
    // CTakeDamageResult also stores integer damage. Reject values that cannot be converted safely.
    if (!params || !std::isfinite(params->damage) || params->damage < -2147483648.0f || params->damage >= 2147483648.0f)
        return false;

    for (int i = 0; i < 3; ++i)
        if (!std::isfinite(params->force[i]) || !std::isfinite(params->position[i]))
            return false;

    auto* entity = Instance(object, "CBaseEntity");
    auto* attacker = attackerObject ? Instance(attackerObject, "CBaseEntity") : nullptr;
    auto* inflictor = inflictorObject ? Instance(inflictorObject, "CBaseEntity") : attacker;
    auto* ability = abilityObject ? Instance(abilityObject, "CBaseEntity") : nullptr;
    if (!entity || (inflictorObject && !inflictor) || (attackerObject && !attacker) || (abilityObject && !ability))
        return false;

    // TakeDamageOld requires a real source. Entity zero represents world damage.
    if (!inflictor)
    {
        inflictor = entities::System()->GetEntityInstance(CEntityIndex(0));
        if (!inflictor)
            return false;
    }
    if (!attacker)
        attacker = inflictor;

    entities::TakeDamage(entity, inflictor, attacker, ability, *params);
    return true;
}

bool SetGroundEntity(const S2RSchemaObject* object, const S2RSchemaObject* groundObject) noexcept
{
    auto* entity = Instance(object, "CBaseEntity");
    auto* ground = groundObject ? Instance(groundObject, "CBaseEntity") : nullptr;
    if (!entity || (groundObject && !ground))
        return false;
    entities::SetGroundEntity(entity, ground);
    return true;
}

bool EntityPassesTriggerFilters(const S2RSchemaObject* object, const S2RSchemaObject* otherObject, uint8_t* outValue) noexcept
{
    auto* trigger = Instance(object, "CBaseTrigger");
    auto* other = Instance(otherObject, "CBaseEntity");
    if (!trigger || !other || !outValue)
        return false;
    *outValue = entities::PassesTriggerFilters(trigger, other);
    return true;
}

bool UseEntity(const S2RSchemaObject* object, const S2RSchemaObject* activatorObject, const S2RSchemaObject* callerObject, const char* value, int32_t outputId) noexcept
{
    auto* entity = Instance(object, "CBaseEntity");
    auto* activator = activatorObject ? Instance(activatorObject, "CBaseEntity") : nullptr;
    auto* caller = callerObject ? Instance(callerObject, "CBaseEntity") : nullptr;
    if (!entity || !value || (activatorObject && !activator) || (callerObject && !caller))
        return false;
    entities::Use(entity, activator, caller, value, outputId);
    return true;
}

bool StartTouchEntity(const S2RSchemaObject* object, const S2RSchemaObject* otherObject) noexcept
{
    auto* entity = Instance(object, "CBaseEntity");
    auto* other = Instance(otherObject, "CBaseEntity");
    if (!entity || !other)
        return false;
    entities::StartTouch(entity, other);
    return true;
}

bool TouchEntity(const S2RSchemaObject* object, const S2RSchemaObject* otherObject) noexcept
{
    auto* entity = Instance(object, "CBaseEntity");
    auto* other = Instance(otherObject, "CBaseEntity");
    if (!entity || !other)
        return false;
    entities::Touch(entity, other);
    return true;
}

bool EndTouchEntity(const S2RSchemaObject* object, const S2RSchemaObject* otherObject) noexcept
{
    auto* entity = Instance(object, "CBaseEntity");
    auto* other = Instance(otherObject, "CBaseEntity");
    if (!entity || !other)
        return false;
    entities::EndTouch(entity, other);
    return true;
}

bool SetEntityMoveType(const S2RSchemaObject* object, int32_t moveType) noexcept
{
    auto* entity = Instance(object, "CBaseEntity");
    return entity && moveType >= 0 && moveType < MOVETYPE_LAST && entities::SetMoveType(entity, moveType);
}

bool TeleportEntity(const S2RSchemaObject* object, const float* position, const float* angles, const float* velocity) noexcept
{
    auto* entity = Instance(object, "CBaseEntity");
    if (!entity)
        return false;
    Vector pos, vel;
    QAngle ang;
    if (position)
        pos.Init(position[0], position[1], position[2]);
    if (angles)
        ang.Init(angles[0], angles[1], angles[2]);
    if (velocity)
        vel.Init(velocity[0], velocity[1], velocity[2]);
    entities::Teleport(entity, position ? &pos : nullptr, angles ? &ang : nullptr, velocity ? &vel : nullptr);
    return true;
}

bool IsEntityWeapon(const S2RSchemaObject* object, uint8_t* outValue) noexcept
{
    using namespace schema_access::detail;
    Value value;
    Object entity;
    if (!outValue || !ResolveValue(object, value) || !ValueAsObject(value, entity) || !IsClass(entity.info, "CEntityInstance"))
        return false;
    *outValue = IsClass(entity.info, "CBasePlayerWeapon");
    return true;
}

bool EntityClassnameMatches(const S2RSchemaObject* object, const char* name, uint8_t* outValue) noexcept
{
    auto* entity = Instance(object);
    if (!entity || !name || !outValue)
        return false;
    *outValue = entity->m_pEntity->ClassMatches(name);
    return true;
}

void* GetEntityRawPointer(const S2RSchemaObject* object) noexcept
{
    return Instance(object);
}

void* GetWeaponVDataFromKey(const char* name) noexcept
{
    return name && *name && entities::System() ? entities::WeaponVDataFromKey(name) : nullptr;
}

void* GetWeaponVData(const S2RSchemaObject* object) noexcept
{
    schema_access::detail::Value value;
    return ResolveWeaponData(object, value) ? value.address : nullptr;
}

bool GetWeaponType(const S2RSchemaObject* object, int32_t* outValue) noexcept
{
    return ReadWeaponData(object, "m_WeaponType", outValue);
}

bool GetWeaponCategory(const S2RSchemaObject* object, int32_t* outValue) noexcept
{
    return ReadWeaponData(object, "m_WeaponCategory", outValue);
}

bool GetWeaponGearSlot(const S2RSchemaObject* object, int32_t* outValue) noexcept
{
    return ReadWeaponData(object, "m_GearSlot", outValue);
}

}  // namespace source2rust
