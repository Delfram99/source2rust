#pragma once

#include <cstdint>

namespace source2rust
{

bool SchemaGetInt(int32_t entity_handle, const char* class_name, const char* field_name, int32_t* out_value) noexcept;
bool SchemaGetFloat(int32_t entity_handle, const char* class_name, const char* field_name, float* out_value) noexcept;
bool SchemaGetBool(int32_t entity_handle, const char* class_name, const char* field_name, uint8_t* out_value) noexcept;

bool SchemaSetInt(int32_t entity_handle, const char* class_name, const char* field_name, int32_t value, bool change_state) noexcept;
bool SchemaSetFloat(int32_t entity_handle, const char* class_name, const char* field_name, float value, bool change_state) noexcept;
bool SchemaSetBool(int32_t entity_handle, const char* class_name, const char* field_name, uint8_t value, bool change_state) noexcept;

}  // namespace source2rust
