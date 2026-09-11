#include "entities.hpp"

#include "../core/sdk/schema_access.hpp"
#include "../core/sdk/schema_internal.hpp"
#include "../core/sdk/vscript.hpp"
#include "../core/gamedata.hpp"

namespace source2rust
{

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
    if (!ResolveMember(collisionGroup, "CCollisionProperty", "m_CollisionGroup") ||
        !ResolveMember(value, "CCollisionProperty", "m_collisionAttribute") ||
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

bool EmitEntitySoundParams(const S2RSchemaObject* object, const char* sound, int32_t pitch, float volume, float delay) noexcept
{
    if (!sound || !*sound)
        return false;

    auto* entity = static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, "CBaseEntity"));
    if (!entity)
        return false;

    vscript::EmitSoundParams(entity, sound, pitch, volume, delay);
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

}  // namespace source2rust
