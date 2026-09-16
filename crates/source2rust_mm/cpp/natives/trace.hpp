#pragma once
#include "rust_abi.hpp"

namespace source2rust
{
bool TraceShape(const float* start, const float* angles, const S2RTraceOptions* options, S2RTraceResult* result) noexcept;
bool TraceEndShape(const float* start, const float* end, const S2RTraceOptions* options, S2RTraceResult* result) noexcept;
bool TraceHullShape(const float* start, const float* end, const float* mins, const float* maxs, const S2RTraceOptions* options,
                    S2RTraceResult* result) noexcept;
bool TracePointContents(const float* position, uint64_t mask, uint64_t* result) noexcept;
bool TraceCheckAreaOverlappingEntity(const S2RNavArea* area, const S2RSchemaObject* object, bool extrudeHullHeight,
                                     uint8_t* result) noexcept;
bool TraceGetEntityWorldSpaceAABB(const S2RSchemaObject* object, float* mins, float* maxs) noexcept;
}  // namespace source2rust
