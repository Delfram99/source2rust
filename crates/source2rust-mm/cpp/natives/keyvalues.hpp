#pragma once

#include "rust_abi.hpp"

namespace source2rust
{
uint64_t KeyValuesCreate(const char* name);
void KeyValuesDestroy(uint64_t handle);
uint64_t KeyValuesMakeCopy(uint64_t handle);
void KeyValuesClear(uint64_t handle);
const char* KeyValuesGetName(uint64_t handle);
void KeyValuesSetName(uint64_t handle, const char* name);
uint64_t KeyValuesFindKey(uint64_t handle, const char* keyName);
uint64_t KeyValuesFindOrCreateKey(uint64_t handle, const char* keyName);
uint64_t KeyValuesCreateKey(uint64_t handle, const char* keyName);
uint64_t KeyValuesCreateNewKey(uint64_t handle);
void KeyValuesAddSubKey(uint64_t handle, uint64_t subHandle);
uint64_t KeyValuesGetFirstSubKey(uint64_t handle);
uint64_t KeyValuesGetNextKey(uint64_t handle);
bool KeyValuesIsEmpty(uint64_t handle, const char* keyName);
int32_t KeyValuesGetInt(uint64_t handle, const char* key, int32_t defaultValue);
float KeyValuesGetFloat(uint64_t handle, const char* key, float defaultValue);
const char* KeyValuesGetString(uint64_t handle, const char* key, const char* defaultValue);
bool KeyValuesGetBool(uint64_t handle, const char* key, bool defaultValue);
S2RColor KeyValuesGetColor(uint64_t handle, const char* key, S2RColor defaultValue);
void* KeyValuesGetPtr(uint64_t handle, const char* key, void* defaultValue);
void KeyValuesSetInt(uint64_t handle, const char* key, int32_t value);
void KeyValuesSetFloat(uint64_t handle, const char* key, float value);
void KeyValuesSetString(uint64_t handle, const char* key, const char* value);
void KeyValuesSetBool(uint64_t handle, const char* key, bool value);
void KeyValuesSetColor(uint64_t handle, const char* key, S2RColor value);
void KeyValuesSetPtr(uint64_t handle, const char* key, void* value);
}  // namespace source2rust
