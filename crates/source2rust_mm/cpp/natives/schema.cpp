#include "schema.hpp"

#include "../core/sdk/schema.hpp"
#include "entity2/entitysystem.h"
#include "interfaces/interfaces.h"
#include "schemasystem/schemasystem.h"

#include <cstring>
#include <type_traits>

namespace source2rust
{

namespace
{

struct FieldAccess
{
    CEntityInstance* entity;
    size_t offset;
    bool networked;
};

const SchemaClassInfoData_t* FindEntityClass(const SchemaClassInfoData_t* info, const char* name, size_t& offset)
{
    if (!info)
        return nullptr;

    if (std::strcmp(info->m_pszName, name) == 0)
        return info;

    for (uint8_t i = 0; i < info->m_nBaseClassCount; ++i)
    {
        const auto& base = info->m_pBaseClasses[i];
        size_t baseOffset = offset + base.m_nOffset;

        if (auto* found = FindEntityClass(base.m_pClass, name, baseOffset))
        {
            offset = baseOffset;

            return found;
        }
    }

    return nullptr;
}

bool ResolveField(int32_t handle, const char* className, const char* fieldName, SchemaBuiltinType_t type, int size, FieldAccess& access)
{
    if (!className || !*className || !fieldName || !*fieldName)
        return false;

    if (!g_pSchemaSystem || !g_pGameResourceServiceServer)
        return false;

    auto* system = GameEntitySystem();

    if (!system)
        return false;

    auto* entity = system->GetEntityInstance(CEntityHandle(static_cast<uint32_t>(handle)));

    if (!entity || !entity->m_pEntity)
        return false;

    if (entity->m_pEntity->m_flags & (EF_MARKED_FOR_DELETE | EF_DELETE_IN_PROGRESS | EF_IS_CONSTRUCTION_IN_PROGRESS))
        return false;

    auto* dynamicClass = entity->Schema_DynamicBinding().Get();
    size_t baseOffset = 0;
    auto* info = FindEntityClass(dynamicClass, className, baseOffset);

    if (!info)
        return false;

    const auto key = schema::GetOffset(className, hash_32_fnv1a_const(className), fieldName, hash_32_fnv1a_const(fieldName));

    if (!key.field || !key.owner)
        return false;

    if (std::strcmp(key.owner->m_pszName, className) != 0 || std::strcmp(key.field->m_pszName, fieldName) != 0)
        return false;

    auto* fieldType = key.field->m_pType;

    if (!fieldType || !fieldType->IsBuiltinType(type))
    {
        Warning("Schema access: invalid type for '%s::%s'\n", className, fieldName);

        return false;
    }

    if (key.size != size)
    {
        Warning("Schema access: invalid size for '%s::%s'\n", className, fieldName);

        return false;
    }

    if (key.offset < 0 || info->m_nSize < size || key.offset > info->m_nSize - size)
    {
        Warning("Schema access: field outside class '%s::%s'\n", className, fieldName);

        return false;
    }

    const size_t offset = baseOffset + key.offset;

    if (dynamicClass->m_nSize < size || offset > static_cast<size_t>(dynamicClass->m_nSize - size))
    {
        Warning("Schema access: field outside entity '%s::%s'\n", className, fieldName);

        return false;
    }

    access = {entity, offset, key.networked};

    return true;
}

template <typename T>
bool ReadValue(int32_t handle, const char* className, const char* fieldName, SchemaBuiltinType_t type, T* outValue)
{
    if (!outValue)
        return false;

    FieldAccess access;

    if (!ResolveField(handle, className, fieldName, type, sizeof(T), access))
        return false;

    const auto* address = reinterpret_cast<const uint8_t*>(access.entity) + access.offset;

    if constexpr (std::is_same_v<T, uint8_t>)
        *outValue = *address != 0;
    else
        std::memcpy(outValue, address, sizeof(T));

    return true;
}

template <typename T>
bool WriteValue(int32_t handle, const char* className, const char* fieldName, SchemaBuiltinType_t type, T value, bool changeState)
{
    FieldAccess access;

    if (!ResolveField(handle, className, fieldName, type, sizeof(T), access))
        return false;

    auto* address = reinterpret_cast<uint8_t*>(access.entity) + access.offset;

    if constexpr (std::is_same_v<T, uint8_t>)
        *address = value ? 1 : 0;
    else
        std::memcpy(address, &value, sizeof(value));

    if (changeState && access.networked)
        EntityNetworkStateChanged(reinterpret_cast<uintptr_t>(access.entity), static_cast<uint32_t>(access.offset));

    return true;
}

}  // namespace

bool SchemaGetInt(int32_t entity_handle, const char* class_name, const char* field_name, int32_t* out_value) noexcept
{
    return ReadValue(entity_handle, class_name, field_name, SCHEMA_BUILTIN_TYPE_INT32, out_value);
}

bool SchemaGetFloat(int32_t entity_handle, const char* class_name, const char* field_name, float* out_value) noexcept
{
    return ReadValue(entity_handle, class_name, field_name, SCHEMA_BUILTIN_TYPE_FLOAT32, out_value);
}

bool SchemaGetBool(int32_t entity_handle, const char* class_name, const char* field_name, uint8_t* out_value) noexcept
{
    return ReadValue(entity_handle, class_name, field_name, SCHEMA_BUILTIN_TYPE_BOOL, out_value);
}

bool SchemaSetInt(int32_t entity_handle, const char* class_name, const char* field_name, int32_t value, bool change_state) noexcept
{
    return WriteValue(entity_handle, class_name, field_name, SCHEMA_BUILTIN_TYPE_INT32, value, change_state);
}

bool SchemaSetFloat(int32_t entity_handle, const char* class_name, const char* field_name, float value, bool change_state) noexcept
{
    return WriteValue(entity_handle, class_name, field_name, SCHEMA_BUILTIN_TYPE_FLOAT32, value, change_state);
}

bool SchemaSetBool(int32_t entity_handle, const char* class_name, const char* field_name, uint8_t value, bool change_state) noexcept
{
    return WriteValue(entity_handle, class_name, field_name, SCHEMA_BUILTIN_TYPE_BOOL, value, change_state);
}

}  // namespace source2rust
