#pragma once

#include "rust_abi.hpp"

namespace source2rust
{
uint64_t EntityKeyValuesCreate();
void EntityKeyValuesRelease(uint64_t handle);
bool EntityKeyValuesHasValue(uint64_t handle, const char* key);
bool EntityKeyValuesGetValue(uint64_t handle, const char* key, S2REntityKeyValueType kind, void* value);
bool EntityKeyValuesSetValue(uint64_t handle, const char* key, S2REntityKeyValueType kind, const void* value);
const char* EntityKeyValuesGetString(uint64_t handle, const char* key, const char* defaultValue);
void EntityKeyValuesSetString(uint64_t handle, const char* key, const char* value);
}  // namespace source2rust
