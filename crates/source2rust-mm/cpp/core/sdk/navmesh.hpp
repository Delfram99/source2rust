// Adapted from CounterStrikeSharp, Core/Model/CCSNavArea.cs.
// GPL-3.0-only; see LICENSE.
#pragma once
#include "rust_abi.hpp"
#include <cstddef>

namespace source2rust::navmesh
{
bool Initialize(char* error, std::size_t maxlen);
void Invalidate();
const void* Resolve(const S2RNavArea* area);
bool GetAll(S2RNavArea* areas, uint32_t capacity, uint32_t* count) noexcept;
bool GetClosest(const float* position, float maximumDistance, S2RNavArea* area, float* distance) noexcept;
bool GetData(const S2RNavArea* area, S2RNavAreaData* data) noexcept;
}  // namespace source2rust::navmesh
