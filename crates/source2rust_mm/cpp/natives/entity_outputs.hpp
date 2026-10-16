#pragma once

#include "rust_abi.hpp"

#include <cstddef>

namespace source2rust
{
bool HookEntityOutput(const char* classname, const char* output, int32_t mode, S2REntityOutputCallback callback);
bool UnhookEntityOutput(const char* classname, const char* output, int32_t mode, S2REntityOutputCallback callback);
void ClearPluginEntityOutputs(uintptr_t owner);
int32_t VariantGetType(const void* value);
bool VariantRead(const void* value, S2RSchemaValueType kind, uint8_t* output, uint32_t size);
bool VariantWrite(void* value, S2RSchemaValueType kind, const uint8_t* input, uint32_t size);
bool VariantGetString(const void* value, uint8_t* output, std::size_t capacity, std::size_t* length);
bool VariantSetString(void* value, const char* text);
}  // namespace source2rust
