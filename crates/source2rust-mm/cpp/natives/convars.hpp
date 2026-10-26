#pragma once

#include "rust_abi.hpp"

namespace source2rust
{
const S2RNativeConVarApi* NativeConVarApi() noexcept;
uint64_t CreateConVarBool(const char* name, const char* description, bool value, uint64_t flags);
uint64_t CreateConVarI32(const char* name, const char* description, int32_t value, uint64_t flags, const int32_t* min, const int32_t* max);
uint64_t CreateConVarF32(const char* name, const char* description, float value, uint64_t flags, const float* min, const float* max);
uint64_t CreateConVarString(const char* name, const char* description, const char* value, uint64_t flags);
uint64_t FindConVar(const char* name);
const char* GetConVarName(uint64_t handle);
bool GetConVarType(uint64_t handle, int32_t* value);
uint64_t CreateConVarVector(const char* name, const char* description, const float* value, uint64_t flags);
bool GetConVarVector(uint64_t handle, float* value);
bool SetConVarVector(uint64_t handle, const float* value);
bool GetConVarBool(uint64_t handle, bool* value);
bool GetConVarI32(uint64_t handle, int32_t* value);
bool GetConVarF32(uint64_t handle, float* value);
const char* GetConVarString(uint64_t handle);
bool SetConVarBool(uint64_t handle, bool value);
bool SetConVarI32(uint64_t handle, int32_t value);
bool SetConVarF32(uint64_t handle, float value);
bool SetConVarString(uint64_t handle, const char* value);
bool GetConVarFlags(uint64_t handle, uint64_t* flags);
bool SetConVarFlags(uint64_t handle, uint64_t flags);
const char* GetClientConVarValue(int32_t slot, const char* name);
bool QueryClientConVarValue(int32_t slot, const char* name, S2RConVarQueryCallback callback, void* data, S2RConVarDrop release);
uintptr_t HookConVarChange(uint64_t handle, S2RConVarChangeCallback callback, void* data, S2RConVarDrop release);
bool UnhookConVarChange(uintptr_t id);
bool ReplicateConVarToClient(int32_t slot, const char* name, const char* value);
void* ConVarGetValuePtr(uint64_t handle);
bool SendMultipleConVarValues(int32_t slot, const char* const* names, const char* const* values, uint32_t count);
void ClearPluginConVars(uintptr_t owner);
}  // namespace source2rust
