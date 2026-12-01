#pragma once
#include "rust_abi.hpp"

namespace source2rust
{
bool TraceShape(const float* start, const float* angles, const RSTraceOptions* options, RSTraceResult* result) noexcept;
bool TraceEndShape(const float* start, const float* end, const RSTraceOptions* options, RSTraceResult* result) noexcept;
bool TraceHullShape(const float* start, const float* end, const float* mins, const float* maxs, const RSTraceOptions* options, RSTraceResult* result) noexcept;
bool TracePointContents(const float* position, uint64_t mask, uint64_t* result) noexcept;
bool TraceCheckAreaOverlappingEntity(const RSNavArea* area, const RSSchemaObject* object, bool extrudeHullHeight, uint8_t* result) noexcept;
bool TraceGetEntityWorldSpaceAABB(const RSSchemaObject* object, float* mins, float* maxs) noexcept;
}  // namespace source2rust
