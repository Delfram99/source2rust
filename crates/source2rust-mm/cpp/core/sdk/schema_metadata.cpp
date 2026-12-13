#include "schema_internal.hpp"
#include "schema_fields.hpp"

#include "../core_config.hpp"
#include "../gamedata.hpp"
#include "../logger.hpp"
#include "../memory.hpp"
#include "interfaces/interfaces.h"
#include "schemasystem/schemasystem.h"

#include <cstring>
#include <string>
#include <string_view>
#include <unordered_map>
#include <vector>

namespace source2rust::schema_access
{
namespace
{

struct NameHash
{
    using is_transparent = void;

    size_t operator()(std::string_view name) const noexcept
    {
        return std::hash<std::string_view>{}(name);
    }
};

template <typename T>
using NameMap = std::unordered_map<std::string, T, NameHash, std::equal_to<>>;

struct FieldMetadata
{
    int32_t offset;
    int32_t size;
    bool blocked;
};

struct ClassMetadata
{
    struct Base
    {
        const ClassMetadata* info;
        int32_t offset;
    };

    int32_t size = 0;
    NameMap<FieldMetadata> fields;
    std::vector<Base> bases;
};

// Built on the game thread before plugin loading, then immutable until shutdown.
// Own all names and values: readers never dereference engine schema or entity data.
NameMap<ClassMetadata> g_Metadata;
int g_VDataOffset = -1;

const ClassMetadata* CopyClass(const SchemaClassInfoData_t* info)
{
    const auto [entry, inserted] = g_Metadata.try_emplace(info->m_pName);
    if (!inserted)
        return &entry->second;

    auto& result = entry->second;
    result.size = info->m_nSizeOf;
    result.fields.reserve(info->m_nNumFields);
    for (int i = 0; i < info->m_nNumFields; ++i)
    {
        const auto& field = info->m_pFields[i];
        int size = -1;
        uint8 alignment = 0;
        if (!field.m_pType || !field.m_pType->GetSizeAndAlignment(size, alignment))
            size = -1;
        const bool blocked = g_CoreConfig.FollowCS2ServerGuidelines() && schema::IsFieldRestricted(field.m_pName);
        result.fields.emplace(field.m_pName, FieldMetadata{field.m_nSingleInheritanceOffset, size, blocked});
    }
    result.bases.reserve(info->m_nNumBaseClasses);
    for (uint8_t i = 0; i < info->m_nNumBaseClasses; ++i)
    {
        const auto& base = info->m_pBaseClasses[i];
        result.bases.push_back({CopyClass(base.m_pClass), static_cast<int32_t>(base.m_nOffset)});
    }
    return &result;
}

void CopyBindings(const CSchemaSystemTypeScope& scope, CSchemaSystemTypeScope& server)
{
    const auto& bindings = scope.m_ClassBindings;
    const int capacity = bindings.Count();
    if (capacity <= 0)
        return;

    std::vector<UtlTSHashHandle_t> handles(capacity);
    const int count = bindings.GetElements(0, capacity, handles.data());
    g_Metadata.reserve(g_Metadata.size() + count);
    for (int i = 0; i < count; ++i)
    {
        const auto* info = bindings.Element(handles[i]);
        if (!info || !info->m_pName)
            continue;

        // Global bindings are candidates. Use the same lookup as live server access
        // so module-local definitions take precedence and unrelated types stay out.
        if (&scope != &server)
            info = server.FindDeclaredClass(info->m_pName).Get();
        if (info)
            CopyClass(info);
    }
}

const ClassMetadata* FindClassMetadata(const char* name)
{
    if (!name || !*name)
        return nullptr;
    const auto& metadata = g_Metadata;
    const auto found = metadata.find(name);
    return found == metadata.end() ? nullptr : &found->second;
}

// Schema describes the fields on both sides of VData, but not the pointer itself.
int ResolveVDataOffset()
{
    const auto* entity = FindClassMetadata("CBaseEntity");
    const int delta = g_GameData.GetOffset("CBaseEntity::VDataFromSubclassID");
    if (!entity || delta < 0)
        return -1;

    const auto id = entity->fields.find("m_nSubclassID");
    const auto anim = entity->fields.find("m_flAnimTime");
    if (id == entity->fields.end() || anim == entity->fields.end())
        return -1;

    const auto& token = id->second;
    const auto& time = anim->second;
    if (token.offset < 0 || token.size != sizeof(uint32_t) || delta < token.size || time.size != sizeof(float))
        return -1;

    const int64_t slot = static_cast<int64_t>(token.offset) + delta;
    if (slot % alignof(void*) != 0 || slot + static_cast<int>(sizeof(void*)) != time.offset || static_cast<int64_t>(time.offset) + time.size > entity->size)
        return -1;

    for (const auto& [name, field] : entity->fields)
        if (field.offset < time.offset && (field.offset >= slot || static_cast<int64_t>(field.offset) + field.size > slot))
            return -1;

    return static_cast<int>(slot);
}

bool FindFieldMetadata(const ClassMetadata* info, const char* name, FieldMetadata& output)
{
    if (!info || !name || !*name)
        return false;
    const auto found = info->fields.find(name);
    if (found != info->fields.end())
    {
        output = found->second;
        return true;
    }
    for (const auto& base : info->bases)
    {
        if (FindFieldMetadata(base.info, name, output))
        {
            output.offset += base.offset;
            return true;
        }
    }
    return false;
}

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

    for (int i = 0; i < info->m_nNumFields; ++i)
    {
        const auto& field = info->m_pFields[i];
        if (std::strcmp(field.m_pName, fieldName) == 0)
            return {baseOffset + field.m_nSingleInheritanceOffset, false, schema::IsFieldRestricted(fieldName), 0, &field, info};
    }

    for (uint8_t i = 0; i < info->m_nNumBaseClasses; ++i)
    {
        const auto& base = info->m_pBaseClasses[i];
        auto key = FindField(base.m_pClass, fieldName, baseOffset + base.m_nOffset);
        if (key.field)
            return key;
    }

    return {};
}

}  // namespace

int detail::VDataOffset()
{
    return g_VDataOffset;
}

bool detail::LookupField(const char* className, const char* fieldName, SchemaKey& key)
{
    const SchemaClassInfoData_t* info;
    if (!fieldName || !*fieldName || !LookupClass(className, info))
        return false;

    key = FindField(info, fieldName);
    return true;
}

bool InitializeMetadata()
{
    ShutdownMetadata();

    auto* server = g_pSchemaSystem ? g_pSchemaSystem->FindTypeScopeForModule(MODULE_PREFIX "server" MODULE_EXT) : nullptr;
    if (!server)
        return false;

    CopyBindings(*server, *server);
    if (g_Metadata.empty())
        return false;

    if (auto* global = g_pSchemaSystem->GlobalTypeScope(); global && global != server)
        CopyBindings(*global, *server);

    fields.Bind();
    g_VDataOffset = ResolveVDataOffset();
    if (g_VDataOffset < 0)
        logger::Write(LOG_WARN, "Entity VData disabled: check CBaseEntity::VDataFromSubclassID in gamedata and the server schema.");

    return true;
}

void ShutdownMetadata()
{
    detail::ClearNotificationCache();
    fields = {};
    g_Metadata.clear();
    g_VDataOffset = -1;
}

bool GetOffset(const char* className, const char* fieldName, int32_t* output)
{
    FieldMetadata field;
    if (!output || !FindFieldMetadata(FindClassMetadata(className), fieldName, field) || field.blocked)
        return false;

    *output = field.offset;
    return true;
}

bool GetClassSize(const char* className, int32_t* output)
{
    const auto* info = FindClassMetadata(className);
    if (!output || !info)
        return false;

    *output = info->size;
    return true;
}

bool GetFieldSize(const char* className, const char* fieldName, int32_t* output)
{
    FieldMetadata field;
    if (!output || !FindFieldMetadata(FindClassMetadata(className), fieldName, field) || field.size < 0)
        return false;

    *output = field.size;
    return true;
}

bool ClassExists(const char* className, uint8_t* output)
{
    if (!output || !className || !*className)
        return false;

    *output = FindClassMetadata(className) != nullptr;
    return true;
}

bool HasField(const char* className, const char* fieldName, uint8_t* output)
{
    if (!output || !className || !*className || !fieldName || !*fieldName)
        return false;

    FieldMetadata field;
    *output = FindFieldMetadata(FindClassMetadata(className), fieldName, field);
    return true;
}

bool IsNetworked(const char* className, const char* fieldName, uint8_t* output)
{
    SchemaKey key;
    if (!output || !detail::LookupField(className, fieldName, key) || !key.field)
        return false;

    const char* owner = key.owner->m_pName;
    const auto cached = schema::GetOffset(owner, hash_32_fnv1a_const(owner), fieldName, hash_32_fnv1a_const(fieldName));
    if (cached.field != key.field)
        return false;

    *output = cached.networked;
    return true;
}

}  // namespace source2rust::schema_access
