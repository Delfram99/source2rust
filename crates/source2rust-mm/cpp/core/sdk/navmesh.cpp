/*
 * Adapted from CounterStrikeSharp:
 * managed/CounterStrikeSharp.API/Core/Model/CCSNavArea.cs
 *
 * This program is free software; you can redistribute it and/or modify it under
 * the terms of the GNU General Public License, version 3.0, as published by the
 * Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
 * FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License along with
 * this program. If not, see <https://www.gnu.org/licenses/>.
 */

#include "navmesh.hpp"
#include "../gamedata.hpp"
#include "interfaces/interfaces.h"
#include "engine2/isource2server.h"
#include "engine2/networkgameserverbase.h"
#include "engine2/inetworkserverservice.h"
#include "mathlib/vector.h"
#include <algorithm>
#include <cmath>
#include <cstring>
#include <limits>

namespace source2rust::navmesh
{
namespace
{
struct Area
{
    void* vtable;
    uint32_t id;
    Vector center;
    Vector normal;
    Vector min;
    Vector max;
};

struct Mesh
{
    void* vtable;
    int count;
    Area** areas;
};

static_assert(offsetof(Area, id) == 0x08);
static_assert(offsetof(Area, center) == 0x0C);
static_assert(offsetof(Area, normal) == 0x18);
static_assert(offsetof(Area, min) == 0x24);
static_assert(offsetof(Area, max) == 0x30);
static_assert(offsetof(Mesh, count) == 0x08);
static_assert(offsetof(Mesh, areas) == 0x10);
Mesh** g_Mesh = nullptr;
uint64_t g_Generation = 1;

Mesh* CurrentMesh()
{
    if (!g_Mesh || !g_pNetworkServerService)
        return nullptr;
    auto* server = g_pNetworkServerService->GetIGameServer();
    if (!server || !server->IsActive())
        return nullptr;
    auto* mesh = *g_Mesh;
    return mesh && mesh->count > 0 && mesh->areas ? mesh : nullptr;
}

float HeightAt(const Area& area, float x, float y)
{
    if (std::abs(area.normal.z) <= 0.0001f)
        return area.center.z;
    return area.center.z - (area.normal.x * (x - area.center.x) + area.normal.y * (y - area.center.y)) / area.normal.z;
}
}  // namespace

bool Initialize(char* error, std::size_t maxlen)
{
    auto* address = static_cast<uint8_t*>(g_GameData.ResolveSignature("CCSNavArea_IsValidNavMesh", error, maxlen));
    if (!address)
        return false;
    int32_t displacement;
    std::memcpy(&displacement, address + 3, sizeof(displacement));
#ifdef _WIN32
    constexpr int instructionSize = 8;
#else
    constexpr int instructionSize = 7;
#endif
    g_Mesh = reinterpret_cast<Mesh**>(address + instructionSize + displacement);
    Invalidate();
    return true;
}

void Invalidate()
{
    ++g_Generation;
}

const void* Resolve(const RSNavArea* handle)
{
    if (!handle || handle->generation != g_Generation)
        return nullptr;
    auto* mesh = CurrentMesh();
    if (!mesh || handle->index >= static_cast<uint32_t>(mesh->count))
        return nullptr;
    auto* area = mesh->areas[handle->index];
    return area && area->id == handle->id ? area : nullptr;
}

bool GetAll(RSNavArea* areas, uint32_t capacity, uint32_t* count) noexcept
{
    if (!count)
        return false;
    auto* mesh = CurrentMesh();
    *count = mesh ? static_cast<uint32_t>(mesh->count) : 0;
    if (!areas)
        return capacity == 0;
    if (capacity < *count)
        return false;
    *count = 0;
    if (mesh)
        for (int index = 0; index < mesh->count; ++index)
            if (auto* area = mesh->areas[index])
                areas[(*count)++] = {g_Generation, static_cast<uint32_t>(index), area->id};
    return true;
}

bool GetClosest(const float* position, float maximumDistance, RSNavArea* result, float* distance) noexcept
{
    if (!position || !result || !distance || !std::isfinite(position[0]) || !std::isfinite(position[1]) || !std::isfinite(position[2]))
        return false;
    *result = {};
    *distance = (std::numeric_limits<float>::max)();
    auto* mesh = CurrentMesh();
    if (!mesh)
        return true;
    const Vector point(position[0], position[1], position[2]);
    float closestSquared = (std::numeric_limits<float>::max)();
    float maximumSquared = maximumDistance > 0 ? maximumDistance * maximumDistance : 0;
    if (maximumSquared == 0)
        maximumSquared = closestSquared;

    for (int index = 0; index < mesh->count; ++index)
    {
        auto* area = mesh->areas[index];
        if (!area)
            continue;

        const float x = std::clamp(point.x, (std::min) (area->min.x, area->max.x), (std::max) (area->min.x, area->max.x));
        const float y = std::clamp(point.y, (std::min) (area->min.y, area->max.y), (std::max) (area->min.y, area->max.y));
        const float dx = point.x - x;
        const float dy = point.y - y;
        const float xySquared = dx * dx + dy * dy;
        // Project onto the plane only if the horizontal distance can still qualify.
        if (xySquared > (std::min) (maximumSquared, closestSquared))
            continue;

        const float dz = point.z - HeightAt(*area, x, y);
        const float squared = xySquared + dz * dz;
        if (squared < closestSquared && squared <= maximumSquared)
        {
            closestSquared = squared;
            *result = {g_Generation, static_cast<uint32_t>(index), area->id};
            if (squared == 0)
                break;
        }
    }
    if (result->generation)
        *distance = std::sqrt(closestSquared);
    return true;
}

bool GetData(const RSNavArea* handle, RSNavAreaData* result) noexcept
{
    auto* area = static_cast<const Area*>(Resolve(handle));
    if (!area || !result)
        return false;
    result->id = area->id;
    std::copy_n(area->center.Base(), 3, result->center);
    std::copy_n(area->normal.Base(), 3, result->normal);
    for (int i = 0; i < 3; ++i)
    {
        result->min[i] = (std::min) (area->min[i], area->max[i]);
        result->max[i] = (std::max) (area->min[i], area->max[i]);
    }
    return true;
}
}  // namespace source2rust::navmesh
