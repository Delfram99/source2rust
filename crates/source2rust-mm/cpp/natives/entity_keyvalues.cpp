#include "entity_keyvalues.hpp"

#include <cstring>

#include "entity2/entitykeyvalues.h"

namespace source2rust
{
namespace
{
CEntityKeyValues* Values(uint64_t handle)
{
    return reinterpret_cast<CEntityKeyValues*>(handle);
}

template <typename T>
T LoadValue(const void* data)
{
    T value;
    std::memcpy(&value, data, sizeof(value));
    return value;
}

template <typename T>
void StoreValue(void* data, const T& value)
{
    std::memcpy(data, &value, sizeof(value));
}
}  // namespace

uint64_t EntityKeyValuesCreate()
{
    auto* values = new CEntityKeyValues();
    values->AddRef();
    return reinterpret_cast<uint64_t>(values);
}

void EntityKeyValuesRelease(uint64_t handle)
{
    Values(handle)->Release();
}

bool EntityKeyValuesHasValue(uint64_t handle, const char* key)
{
    return Values(handle)->HasValue(key);
}

const char* EntityKeyValuesGetString(uint64_t handle, const char* key, const char* defaultValue)
{
    return Values(handle)->GetString(key, defaultValue);
}

void EntityKeyValuesSetString(uint64_t handle, const char* key, const char* value)
{
    Values(handle)->SetString(key, value);
}

bool EntityKeyValuesGetValue(uint64_t handle, const char* key, S2REntityKeyValueType kind, void* value)
{
    auto* values = Values(handle);
    switch (kind)
    {
        case S2REntityKeyValueType::Bool:
            StoreValue(value, static_cast<uint8_t>(values->GetBool(key, LoadValue<uint8_t>(value) != 0)));
            return true;
        case S2REntityKeyValueType::Int32:
            StoreValue(value, values->GetInt(key, LoadValue<int32_t>(value)));
            return true;
        case S2REntityKeyValueType::UInt32:
        {
            // HL2SDK's GetUint omits the fallback for existing keys.
            const auto* field = values->GetKeyValue(key);
            const auto defaultValue = LoadValue<uint32_t>(value);
            StoreValue(value, field ? field->GetUInt(defaultValue) : defaultValue);
            return true;
        }
        case S2REntityKeyValueType::Int64:
            StoreValue(value, values->GetInt64(key, LoadValue<int64_t>(value)));
            return true;
        case S2REntityKeyValueType::UInt64:
            StoreValue(value, values->GetUint64(key, LoadValue<uint64_t>(value)));
            return true;
        case S2REntityKeyValueType::Float32:
            StoreValue(value, values->GetFloat(key, LoadValue<float>(value)));
            return true;
        case S2REntityKeyValueType::Float64:
            StoreValue(value, values->GetDouble(key, LoadValue<double>(value)));
            return true;
        case S2REntityKeyValueType::Pointer:
            StoreValue(value, values->GetPtr(key, LoadValue<void*>(value)));
            return true;
        case S2REntityKeyValueType::StringToken:
            StoreValue(value, values->GetStringToken(key, CUtlStringToken(LoadValue<uint32_t>(value))).GetHashCode());
            return true;
        case S2REntityKeyValueType::EntityHandle:
        {
            const CEntityHandle defaultValue(static_cast<uint32_t>(LoadValue<int32_t>(value)));
            const auto entityHandle = values->GetEHandle(key, WorldGroupId_t(), defaultValue);
            StoreValue(value, static_cast<int32_t>(entityHandle.ToInt()));
            return true;
        }
        case S2REntityKeyValueType::Color:
            StoreValue(value, values->GetColor(key, LoadValue<Color>(value)));
            return true;
        case S2REntityKeyValueType::Vector:
            StoreValue(value, values->GetVector(key, LoadValue<Vector>(value)));
            return true;
        case S2REntityKeyValueType::Vector2D:
            StoreValue(value, values->GetVector2D(key, LoadValue<Vector2D>(value)));
            return true;
        case S2REntityKeyValueType::Vector4D:
            StoreValue(value, values->GetVector4D(key, LoadValue<Vector4D>(value)));
            return true;
        case S2REntityKeyValueType::Quaternion:
            StoreValue(value, values->GetQuaternion(key, LoadValue<Quaternion>(value)));
            return true;
        case S2REntityKeyValueType::QAngle:
            StoreValue(value, values->GetQAngle(key, LoadValue<QAngle>(value)));
            return true;
        case S2REntityKeyValueType::Matrix3x4:
            StoreValue(value, values->GetMatrix3x4(key, LoadValue<matrix3x4_t>(value)));
            return true;
    }
    return false;
}

bool EntityKeyValuesSetValue(uint64_t handle, const char* key, S2REntityKeyValueType kind, const void* value)
{
    auto* values = Values(handle);
    switch (kind)
    {
        case S2REntityKeyValueType::Bool:
            values->SetBool(key, LoadValue<uint8_t>(value) != 0);
            return true;
        case S2REntityKeyValueType::Int32:
            values->SetInt(key, LoadValue<int32_t>(value));
            return true;
        case S2REntityKeyValueType::UInt32:
            values->SetUint(key, LoadValue<uint32_t>(value));
            return true;
        case S2REntityKeyValueType::Int64:
            values->SetInt64(key, LoadValue<int64_t>(value));
            return true;
        case S2REntityKeyValueType::UInt64:
            values->SetUint64(key, LoadValue<uint64_t>(value));
            return true;
        case S2REntityKeyValueType::Float32:
            values->SetFloat(key, LoadValue<float>(value));
            return true;
        case S2REntityKeyValueType::Float64:
            values->SetDouble(key, LoadValue<double>(value));
            return true;
        case S2REntityKeyValueType::Pointer:
            values->SetPtr(key, LoadValue<void*>(value));
            return true;
        case S2REntityKeyValueType::StringToken:
            values->SetStringToken(key, CUtlStringToken(LoadValue<uint32_t>(value)));
            return true;
        case S2REntityKeyValueType::EntityHandle:
            values->SetEHandle(key, CEntityHandle(static_cast<uint32_t>(LoadValue<int32_t>(value))));
            return true;
        case S2REntityKeyValueType::Color:
            values->SetColor(key, LoadValue<Color>(value));
            return true;
        case S2REntityKeyValueType::Vector:
            values->SetVector(key, LoadValue<Vector>(value));
            return true;
        case S2REntityKeyValueType::Vector2D:
            values->SetVector2D(key, LoadValue<Vector2D>(value));
            return true;
        case S2REntityKeyValueType::Vector4D:
            values->SetVector4D(key, LoadValue<Vector4D>(value));
            return true;
        case S2REntityKeyValueType::Quaternion:
            values->SetQuaternion(key, LoadValue<Quaternion>(value));
            return true;
        case S2REntityKeyValueType::QAngle:
            values->SetQAngle(key, LoadValue<QAngle>(value));
            return true;
        case S2REntityKeyValueType::Matrix3x4:
            values->SetMatrix3x4(key, LoadValue<matrix3x4_t>(value));
            return true;
    }
    return false;
}

}  // namespace source2rust
