#include "schema_access.hpp"

#include "schema.hpp"
#include "../memory.hpp"
#include "interfaces/interfaces.h"
#include "schemasystem/schemasystem.h"

#include <cstring>

namespace source2rust::schema_access
{
namespace
{

bool LookupClass(const char* className, const SchemaClassInfoData_t*& info)
{
    if (!className || !*className || !g_pSchemaSystem)
        return false;

    auto* scope = g_pSchemaSystem->FindTypeScopeForModule(MODULE_PREFIX "server" MODULE_EXT);
    if (!scope)
        return false;

    info = scope->FindDeclaredClass(className).Get();
    return true;
}

SchemaKey FindField(const SchemaClassInfoData_t* info, const char* fieldName, int32_t baseOffset = 0)
{
    if (!info)
        return {};

    for (int i = 0; i < info->m_nFieldCount; ++i)
    {
        const auto& field = info->m_pFields[i];
        if (std::strcmp(field.m_pszName, fieldName) == 0)
            return {baseOffset + field.m_nSingleInheritanceOffset, false, schema::IsFieldRestricted(fieldName), 0, &field, info};
    }

    for (uint8_t i = 0; i < info->m_nBaseClassCount; ++i)
    {
        const auto& base = info->m_pBaseClasses[i];
        auto key = FindField(base.m_pClass, fieldName, baseOffset + base.m_nOffset);
        if (key.field)
            return key;
    }

    return {};
}

bool LookupField(const char* className, const char* fieldName, SchemaKey& key)
{
    const SchemaClassInfoData_t* info;
    if (!fieldName || !*fieldName || !LookupClass(className, info))
        return false;

    key = FindField(info, fieldName);
    return true;
}

}  // namespace

bool GetOffset(const char* className, const char* fieldName, int32_t* output)
{
    SchemaKey key;
    if (!output || !LookupField(className, fieldName, key) || !key.field || !schema::CanAccessField(key))
        return false;

    *output = key.offset;
    return true;
}

bool GetClassSize(const char* className, int32_t* output)
{
    const SchemaClassInfoData_t* info;
    if (!output || !LookupClass(className, info) || !info)
        return false;

    *output = info->m_nSize;
    return true;
}

bool GetFieldSize(const char* className, const char* fieldName, int32_t* output)
{
    SchemaKey key;
    if (!output || !LookupField(className, fieldName, key) || !key.field || !key.field->m_pType)
        return false;

    int size = 0;
    uint8 alignment = 0;
    if (!key.field->m_pType->GetSizeAndAlignment(size, alignment))
        return false;

    *output = size;
    return true;
}

bool ClassExists(const char* className, uint8_t* output)
{
    const SchemaClassInfoData_t* info;
    if (!output || !LookupClass(className, info))
        return false;

    *output = info != nullptr;
    return true;
}

bool HasField(const char* className, const char* fieldName, uint8_t* output)
{
    SchemaKey key;
    if (!output || !LookupField(className, fieldName, key))
        return false;

    *output = key.field != nullptr;
    return true;
}

bool IsNetworked(const char* className, const char* fieldName, uint8_t* output)
{
    SchemaKey key;
    if (!output || !LookupField(className, fieldName, key) || !key.field)
        return false;

    const char* owner = key.owner->m_pszName;
    const auto cached = schema::GetOffset(owner, hash_32_fnv1a_const(owner), fieldName, hash_32_fnv1a_const(fieldName));
    if (cached.field != key.field)
        return false;

    *output = cached.networked;
    return true;
}

}  // namespace source2rust::schema_access
