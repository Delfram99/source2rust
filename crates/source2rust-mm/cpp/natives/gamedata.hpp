#pragma once

#include "rust_abi.hpp"

#include <cstddef>

namespace source2rust
{
uint64_t GameDataLoad(const char* file, char* error, std::size_t maxlen);
void GameDataClose(uint64_t handle);
bool GameDataGetOffset(uint64_t handle, const char* name, int32_t* value);
const char* GameDataGetSignature(uint64_t handle, const char* name);
const char* GameDataGetLibrary(uint64_t handle, const char* name);
const char* GameDataGetKeyValue(uint64_t handle, const char* name);
void* GameDataResolveSignature(uint64_t handle, const char* name, char* error, std::size_t maxlen);
void GameDataClearPlugin(std::size_t plugin);
}  // namespace source2rust
