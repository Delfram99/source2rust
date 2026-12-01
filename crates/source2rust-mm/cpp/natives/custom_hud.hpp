#pragma once

#include "rust_abi.hpp"

namespace source2rust
{
int32_t CreateCustomHud(const char* layout, const char* targetName);
bool CustomHudSetHasClass(const RSSchemaObject* object, const RSSchemaObject* player, const char* panel, const char* className, bool enabled);
bool CustomHudSetDialogVariableString(const RSSchemaObject* object, const RSSchemaObject* player, const char* panel, const char* variable, const char* value);
bool CustomHudSetInputCaptureEnabled(const RSSchemaObject* object, const RSSchemaObject* player, bool enabled);
bool CustomHudIsInputCaptureEnabled(const RSSchemaObject* object, const RSSchemaObject* player, uint8_t* outValue);
}  // namespace source2rust
