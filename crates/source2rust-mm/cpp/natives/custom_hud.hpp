#pragma once

#include "rust_abi.hpp"

namespace source2rust
{
int32_t CreateCustomHud(const char* layout, const char* targetName);
bool CustomHudSetHasClass(const S2RSchemaObject* object, const S2RSchemaObject* player, const char* panel, const char* className,
                          bool enabled);
bool CustomHudSetDialogVariableString(const S2RSchemaObject* object, const S2RSchemaObject* player, const char* panel, const char* variable,
                                      const char* value);
bool CustomHudSetInputCaptureEnabled(const S2RSchemaObject* object, const S2RSchemaObject* player, bool enabled);
bool CustomHudIsInputCaptureEnabled(const S2RSchemaObject* object, const S2RSchemaObject* player, uint8_t* outValue);
}  // namespace source2rust
