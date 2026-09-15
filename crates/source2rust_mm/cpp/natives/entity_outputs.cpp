#include "entity_outputs.hpp"

#include "../core/entity_outputs.hpp"
#include "source2rust_ffi.hpp"
#include "variant.h"

#include <cstring>

namespace source2rust
{
bool HookEntityOutput(const char* classname, const char* output, int32_t mode, S2REntityOutputCallback callback)
{
    return g_EntityOutputs.Hook(classname, output, mode, callback);
}

bool UnhookEntityOutput(const char* classname, const char* output, int32_t mode, S2REntityOutputCallback callback)
{
    return g_EntityOutputs.Unhook(classname, output, mode, callback);
}

void ClearPluginEntityOutputs(uintptr_t owner)
{
    const auto active = s2r_plugin_get_active();
    if (!active || active == owner)
        g_EntityOutputs.ClearPlugin(owner);
}

int32_t VariantGetType(const void* value)
{
    return value ? static_cast<const CVariant*>(value)->m_type : FIELD_VOID;
}

namespace
{
template <typename T>
bool Read(const CVariant& value, fieldtype_t type, uint8_t* output, uint32_t size)
{
    if (value.m_type != type || size != sizeof(T))
        return false;
    const T result = static_cast<T>(value);
    std::memcpy(output, &result, sizeof(result));
    return true;
}

template <typename T>
bool Write(CVariant& value, fieldtype_t type, const uint8_t* input, uint32_t size)
{
    if (value.m_type != type || size != sizeof(T))
        return false;
    T data;
    std::memcpy(&data, input, sizeof(data));
    value = data;
    return true;
}
}  // namespace

bool VariantRead(const void* pointer, S2RSchemaValueType kind, uint8_t* output, uint32_t size)
{
    if (!pointer || !output)
        return false;
    const auto& value = *static_cast<const CVariant*>(pointer);
    switch (kind)
    {
        case S2RSchemaValueType::Int32:
            return Read<int32_t>(value, FIELD_INT32, output, size);
        case S2RSchemaValueType::UInt32:
            return Read<uint32_t>(value, FIELD_UINT32, output, size);
        case S2RSchemaValueType::Float32:
            return Read<float>(value, FIELD_FLOAT32, output, size);
        case S2RSchemaValueType::Bool:
            if (value.m_type != FIELD_BOOLEAN || size != 1)
                return false;
            *output = value.m_bool ? 1 : 0;
            return true;
        default:
            return false;
    }
}

bool VariantWrite(void* pointer, S2RSchemaValueType kind, const uint8_t* input, uint32_t size)
{
    if (!pointer || !input)
        return false;
    auto& value = *static_cast<CVariant*>(pointer);
    switch (kind)
    {
        case S2RSchemaValueType::Int32:
            return Write<int32_t>(value, FIELD_INT32, input, size);
        case S2RSchemaValueType::UInt32:
            return Write<uint32_t>(value, FIELD_UINT32, input, size);
        case S2RSchemaValueType::Float32:
            return Write<float>(value, FIELD_FLOAT32, input, size);
        case S2RSchemaValueType::Bool:
            if (value.m_type != FIELD_BOOLEAN || size != 1)
                return false;
            value.m_bool = *input != 0;
            return true;
        default:
            return false;
    }
}

bool VariantGetString(const void* pointer, uint8_t* output, size_t capacity, size_t* length)
{
    if (!pointer || !length)
        return false;
    const auto& value = *static_cast<const CVariant*>(pointer);
    if (value.m_type != FIELD_STRING && value.m_type != FIELD_CSTRING)
        return false;
    const char* text = value.m_type == FIELD_STRING ? value.m_stringt.ToCStr() : value.m_pszString;
    *length = text ? std::strlen(text) : 0;
    if (*length > capacity || (*length && !output))
        return false;
    if (*length)
        std::memcpy(output, text, *length);
    return true;
}

bool VariantSetString(void* pointer, const char* text)
{
    if (!pointer || !text)
        return false;
    auto& value = *static_cast<CVariant*>(pointer);
    if (value.m_type != FIELD_STRING && value.m_type != FIELD_CSTRING)
        return false;
    const auto type = value.m_type;
    value.CopyData(text, true);
    if (type == FIELD_STRING)
    {
        value.m_stringt = MAKE_STRING(value.m_pszString);
        value.m_type = type;
    }
    return true;
}
}  // namespace source2rust
