#include "trace.hpp"

#include "../core/entities.hpp"
#include "../core/sdk/navphysics.hpp"
#include "../core/sdk/navmesh.hpp"
#include "../core/sdk/schema.hpp"
#include "../core/sdk/schema_access.hpp"
#include "entity2/entityinstance.h"
#include "interfaces/interfaces.h"
#include "engine2/isource2server.h"
#include "engine2/networkgameserverbase.h"
#include "engine2/inetworkserverservice.h"
#include "ray.h"
#include "mathlib/mathlib.h"

#include <algorithm>
#include <cmath>

namespace source2rust
{
namespace
{
bool ReadVector(const float* value, Vector& output)
{
    if (!value || !std::isfinite(value[0]) || !std::isfinite(value[1]) || !std::isfinite(value[2]))
        return false;
    output.Init(value[0], value[1], value[2]);
    return true;
}

bool IsTraceAvailable()
{
    if (!INavPhysicsInterface::vTable || !g_pNetworkServerService)
        return false;
    auto* server = g_pNetworkServerService->GetIGameServer();
    return server && server->IsActive();
}

// Adapted from CounterStrikeSharp, src/scripting/natives/natives_raytrace.cpp.
// GPL-3.0-or-later; see LICENSE.
bool BuildFilter(CEntityInstance* ignore, const S2RTraceOptions& options, CTraceFilter& filter)
{
    CEntityInstance* owner = nullptr;
    uint16 hierarchy = 0xFFFF;

    if (ignore)
    {
        static const auto ownerField = schema::GetOffset("CBaseEntity", hash_32_fnv1a_const("CBaseEntity"), "m_hOwnerEntity",
                                                         hash_32_fnv1a_const("m_hOwnerEntity"));
        static const auto collisionField = schema::GetOffset("CBaseEntity", hash_32_fnv1a_const("CBaseEntity"), "m_pCollision",
                                                             hash_32_fnv1a_const("m_pCollision"));
        static const auto attributeField = schema::GetOffset("CCollisionProperty", hash_32_fnv1a_const("CCollisionProperty"),
                                                             "m_collisionAttribute", hash_32_fnv1a_const("m_collisionAttribute"));
        static const auto hierarchyField = schema::GetOffset("VPhysicsCollisionAttribute_t",
                                                             hash_32_fnv1a_const("VPhysicsCollisionAttribute_t"), "m_nHierarchyId",
                                                             hash_32_fnv1a_const("m_nHierarchyId"));
        if (!ownerField.field || !collisionField.field || !attributeField.field || !hierarchyField.field)
            return false;

        auto* entity = reinterpret_cast<const uint8_t*>(ignore);
        const auto ownerHandle = *reinterpret_cast<const CEntityHandle*>(entity + ownerField.offset);
        owner = entities::FromHandle(ownerHandle.ToInt());

        auto* collision = *reinterpret_cast<const uint8_t* const*>(entity + collisionField.offset);
        if (collision)
            hierarchy = *reinterpret_cast<const uint16*>(collision + attributeField.offset + hierarchyField.offset);
    }

    filter.SetPassEntity1(ignore);
    filter.SetPassEntityOwner1(owner);
    filter.m_nHierarchyIds[0] = hierarchy;
    filter.m_nInteractsAs = options.interacts_as;
    filter.m_nInteractsWith = options.interacts_with;
    filter.m_nInteractsExclude = options.interacts_exclude;
    return true;
}

bool Trace(const Ray_t& ray, const Vector& start, const Vector& end, const S2RTraceOptions* options, S2RTraceResult* result)
{
    if (!options || !result || !IsTraceAvailable())
        return false;

    auto* ignore = options->ignore ? static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(options->ignore, "CBaseEntity"))
                                   : nullptr;
    if (options->ignore && !ignore)
        return false;

    CTraceFilter filter;
    if (!BuildFilter(ignore, *options, filter))
        return false;

    CGameTrace trace;
    trace.m_vStartPos = start;
    trace.m_vEndPos = end;
    INavPhysicsInterface::TraceShape(ray, start, end, &filter, &trace);

    std::copy_n(trace.m_vStartPos.Base(), 3, result->start);
    std::copy_n(trace.m_vEndPos.Base(), 3, result->end);
    std::copy_n(trace.m_vHitNormal.Base(), 3, result->normal);
    std::copy_n(trace.m_vHitPoint.Base(), 3, result->hit_point);
    result->fraction = trace.m_flFraction;
    result->contents = trace.m_nContents;
    result->entity_handle = entities::Handle(trace.m_pEnt);
    result->hitbox = trace.m_pHitbox ? trace.m_pHitbox->m_nHitBoxIndex : -1;
    result->hitgroup = trace.m_pHitbox ? trace.m_pHitbox->m_nGroupId : -1;
    result->bone = trace.m_nHitboxBoneIndex;
    result->start_solid = trace.m_bStartInSolid;
    result->exact_hit_point = trace.m_bExactHitPoint;
    result->hit_offset = trace.m_flHitOffset;
    result->triangle_index = trace.m_nTriangle;
    result->ray_type = static_cast<uint8_t>(trace.m_eRayType);
    result->surface = trace.m_pSurfaceProperties;
    result->entity = trace.m_pEnt;
    result->hitbox_ptr = trace.m_pHitbox;
    result->body = trace.m_hBody;
    result->shape = trace.m_hShape;
    return true;
}
}  // namespace

// Adapted from CounterStrikeSharp, src/scripting/natives/natives_raytrace.cpp.
// GPL-3.0-or-later; see LICENSE.
bool TraceShape(const float* start, const float* angles, const S2RTraceOptions* options, S2RTraceResult* result) noexcept
{
    Vector from, rotation, forward;
    if (!ReadVector(start, from) || !ReadVector(angles, rotation))
        return false;
    AngleVectors(QAngle(rotation.x, rotation.y, rotation.z), &forward);
    return Trace(Ray_t(), from, from + forward * 8192.0f, options, result);
}

bool TraceEndShape(const float* start, const float* end, const S2RTraceOptions* options, S2RTraceResult* result) noexcept
{
    Vector from, to;
    if (!ReadVector(start, from) || !ReadVector(end, to))
        return false;
    return Trace(Ray_t(), from, to, options, result);
}

bool TraceHullShape(const float* start, const float* end, const float* mins, const float* maxs, const S2RTraceOptions* options,
                    S2RTraceResult* result) noexcept
{
    Vector from, to, minimum, maximum;
    if (!ReadVector(start, from) || !ReadVector(end, to) || !ReadVector(mins, minimum) || !ReadVector(maxs, maximum))
        return false;
    if (minimum.x > maximum.x || minimum.y > maximum.y || minimum.z > maximum.z)
        return false;
    return Trace(Ray_t(minimum, maximum), from, to, options, result);
}

bool TracePointContents(const float* position, uint64_t mask, uint64_t* result) noexcept
{
    Vector point;
    if (!result || !IsTraceAvailable() || !ReadVector(position, point))
        return false;
    *result = INavPhysicsInterface::PointContents(&point, mask);
    return true;
}

bool TraceCheckAreaOverlappingEntity(const S2RNavArea* area, const S2RSchemaObject* object, bool extrudeHullHeight,
                                     uint8_t* result) noexcept
{
    if (!result || !INavPhysicsInterface::vTable)
        return false;
    auto* resolvedArea = navmesh::Resolve(area);
    if (!resolvedArea)
        return false;
    auto* entity = static_cast<CBaseEntity*>(schema_access::ResolveObjectPointer(object, "CBaseEntity"));
    if (!entity)
        return false;
    *result = INavPhysicsInterface::CheckAreaOverlappingEntity(resolvedArea, entity, extrudeHullHeight);
    return true;
}

bool TraceGetEntityWorldSpaceAABB(const S2RSchemaObject* object, float* mins, float* maxs) noexcept
{
    if (!mins || !maxs || !IsTraceAvailable())
        return false;
    auto* entity = static_cast<CBaseEntity*>(schema_access::ResolveObjectPointer(object, "CBaseEntity"));
    if (!entity)
        return false;
    Vector minimum, maximum;
    INavPhysicsInterface::GetEntityWorldSpaceAABB(entity, &minimum, &maximum);
    std::copy_n(minimum.Base(), 3, mins);
    std::copy_n(maximum.Base(), 3, maxs);
    return true;
}
}  // namespace source2rust
