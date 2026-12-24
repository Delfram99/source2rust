#include "schema_internal.hpp"

#include "schema.hpp"
#include "../gamedata.hpp"
#include "../memory.hpp"
#include "../utils/module.hpp"
#include "entity2/entitysystem.h"
#include "interfaces/interfaces.h"
#include "schemasystem/schemasystem.h"

#include <array>
#include <cstring>
#include <unordered_map>

namespace source2rust::schema_access
{
namespace detail
{

static void ResolveDynamicClass(Object& object);

const SchemaClassInfoData_t* FindClass(const SchemaClassInfoData_t* info, const char* name, size_t& offset)
{
    if (!info || !name || !*name)
        return nullptr;

    if (std::strcmp(info->m_pName, name) == 0)
        return info;

    for (uint8_t i = 0; i < info->m_nNumBaseClasses; ++i)
    {
        const auto& base = info->m_pBaseClasses[i];
        size_t baseOffset = offset + base.m_nOffset;

        if (auto* found = FindClass(base.m_pClass, name, baseOffset))
        {
            offset = baseOffset;
            return found;
        }
    }

    return nullptr;
}

bool IsClass(const SchemaClassInfoData_t* info, const char* name)
{
    size_t offset = 0;
    return FindClass(info, name, offset) != nullptr;
}

static const SchemaClassInfoData_t* FindObjectClass(Object& object, const char* name, size_t& offset)
{
    if (auto* info = FindClass(object.info, name, offset))
        return info;

    ResolveDynamicClass(object);
    return FindClass(object.info, name, offset);
}

bool ResolveEntity(int32_t handle, Object& object)
{
    if (!g_pSchemaSystem)
        return false;

    auto* system = GameEntitySystem();
    if (!system)
        return false;

    auto* entity = system->GetEntityInstance(CEntityHandle(static_cast<uint32_t>(handle)));
    if (!entity || !entity->m_pEntity)
        return false;

    if (entity->m_pEntity->m_flags & (EF_MARKED_FOR_DELETE | EF_DELETE_IN_PROGRESS | EF_IS_CONSTRUCTION_IN_PROGRESS))
        return false;

    auto* info = entity->Schema_DynamicBinding().Get();
    auto* pointer = reinterpret_cast<uint8_t*>(entity);
    object = {pointer, info, pointer, info};
    return info != nullptr;
}

struct FieldBinding
{
    const SchemaClassInfoData_t* objectClass;
    const SchemaClassInfoData_t* declaringClass;
    size_t baseOffset;
    SchemaKey key;
};

// Game-thread metadata only. Never retain entity addresses or strings owned by plugins.
static std::array<FieldBinding, 256> fieldBindings{};

static bool MatchesField(const SchemaKey& key, const char* className, const char* fieldName)
{
    return std::strcmp(key.owner->m_pName, className) == 0 && std::strcmp(key.field->m_pName, fieldName) == 0;
}

bool FindField(Object object, const char* className, const char* fieldName, Field& field)
{
    if (!object.info || !className || !*className || !fieldName || !*fieldName)
        return false;

    const auto fieldHash = hash_32_fnv1a_const(fieldName);
    const auto classSlot = reinterpret_cast<uintptr_t>(object.info) / alignof(SchemaClassInfoData_t);
    auto& binding = fieldBindings[(classSlot ^ fieldHash) % fieldBindings.size()];

    if (binding.objectClass != object.info || !MatchesField(binding.key, className, fieldName))
    {
        size_t baseOffset = 0;
        auto* info = FindObjectClass(object, className, baseOffset);
        
        if (!info)
            return false;

        const auto key = schema::GetOffset(className, hash_32_fnv1a_const(className), fieldName, fieldHash);
        
        if (!key.field || !key.owner || !key.field->m_pType || key.size <= 0 || key.offset < 0 || !MatchesField(key, className, fieldName))
            return false;

        if (info->m_nSizeOf < key.size || key.offset > info->m_nSizeOf - key.size)
            return false;
        
        if (object.info->m_nSizeOf < key.size || baseOffset + key.offset > static_cast<size_t>(object.info->m_nSizeOf - key.size))
            return false;

        binding = {object.info, info, baseOffset, key};
    }

    if (!schema::CanAccessField(binding.key))
        return false;

    Object declaringObject = object;
    declaringObject.pointer += binding.baseOffset;
    declaringObject.info = binding.declaringClass;
    field = {declaringObject, binding.key, declaringObject.pointer + binding.key.offset};
    
    return true;
}

bool ResolveObject(const RSSchemaObject* path, Object& object)
{
    Value value;
    return ResolveValue(path, value) && ValueAsObject(value, object);
}

const SchemaClassInfoData_t* HandleClass(CSchemaType* type, int size)
{
    const char* name = type->m_sTypeName.String();
    if (size != sizeof(int32_t) || !name || std::strncmp(name, "CHandle<", 8) != 0)
        return nullptr;

    auto* handle = type->ReinterpretAs<CSchemaType_Atomic_T>();
    auto* declared = handle && handle->m_pTemplateType ? handle->m_pTemplateType->ReinterpretAs<CSchemaType_DeclaredClass>() : nullptr;
    return declared ? declared->m_pClassInfo : nullptr;
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
void Notification::Send() const
{
    if (!object)
        return;

    if (chained)
        ChainNetworkStateChanged(object, offset);
    else if (virtualIndex > 0)
        NetworkVarStateChanged(object, offset, static_cast<uint32_t>(virtualIndex));
    else
        EntityNetworkStateChanged(object, offset);
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
struct NotificationLayout
{
    size_t objectOffset = 0;
    int virtualIndex = -1;
    bool chained = false;
};

static std::unordered_map<const SchemaClassInfoData_t*, NotificationLayout> notificationLayouts;

void ClearAccessCaches()
{
    fieldBindings.fill({});
    notificationLayouts.clear();
}

static bool FindNotificationLayout(const SchemaClassInfoData_t* info, NotificationLayout& layout)
{
    struct NetworkClass
    {
        const char* name;
        int index;
    };

    static constexpr NetworkClass classes[] = {
        {"CEntityInstance",                        0 },
        {"CGameSceneNode",                         0 },
        {"CModelState",                            0 },
        {"CEntitySubclassVDataBase",               0 },
        {"CPlayerControllerComponent",             0 },
        {"CPlayerPawnComponent",                   0 },
        {"CGlowProperty",                          4 },
        {"CCSCustomHudLayoutState",                1 },
        {"CAttributeContainer",                    1 },
        {"CSPerRoundStats_t",                      1 },
        {"CSMatchStats_t",                         1 },
        {"WeaponPurchaseTracker_t",                1 },
        {"CNetworkVelocityVector",                 1 },
        {"CNetworkOriginCellCoordQuantizedVector", 1 },
        {"CInButtonState",                         1 },
        {"VPhysicsCollisionAttribute_t",           1 },
        {"CCollisionProperty",                     1 },
#ifdef _WIN32
        {"CEconItemView",                          27},
#else
        {"CEconItemView", 28},
#endif
    };

    if (!info)
        return false;

    auto chain = schema::GetOffset(info->m_pName, hash_32_fnv1a_const(info->m_pName), "__m_pChainEntity", hash_32_fnv1a_const("__m_pChainEntity"));
    if (chain.field && chain.owner)
    {
        size_t baseOffset = 0;
        if (!FindClass(info, chain.owner->m_pName, baseOffset) || chain.offset < 0)
            return false;

        const size_t offset = baseOffset + chain.offset;
        if (info->m_nSizeOf < static_cast<int>(sizeof(CNetworkVarChainer)) || offset > static_cast<size_t>(info->m_nSizeOf) - sizeof(CNetworkVarChainer))
            return false;

        layout = {offset, -1, true};
        return true;
    }

    for (const auto& entry : classes)
    {
        size_t offset = 0;
        const auto* notifier = FindClass(info, entry.name, offset);
        // Some formerly polymorphic network structs are plain inline values.
        // Let PrepareNotification fall back to their network root.
        if (notifier && (notifier->m_nClassFlags1 & SCHEMA_CF1_HAS_VIRTUAL_MEMBERS))
        {
            layout = {offset, entry.index, false};
            return true;
        }
    }

    return false;
}

bool FindNotification(uint8_t* pointer, const SchemaClassInfoData_t* info, uint8_t* address, Notification& notification)
{
    if (!info)
        return false;

    auto found = notificationLayouts.find(info);
    if (found == notificationLayouts.end())
    {
        NotificationLayout layout;
        if (!FindNotificationLayout(info, layout))
            return false;
        found = notificationLayouts.emplace(info, layout).first;
    }

    const auto& layout = found->second;
    if (layout.chained &&
        (info->m_nSizeOf < static_cast<int>(sizeof(CNetworkVarChainer)) || layout.objectOffset > static_cast<size_t>(info->m_nSizeOf) - sizeof(CNetworkVarChainer)))
        return false;

    auto* target = pointer + layout.objectOffset;
    notification = {reinterpret_cast<uintptr_t>(target), static_cast<uint32_t>(address - (layout.chained ? pointer : target)), layout.virtualIndex, layout.chained};
    return true;
}

bool PrepareNotification(const Field& field, bool changeState, Notification& notification)
{
    if (!changeState || !field.key.networked)
        return true;

    const auto& object = field.object;
    if (FindNotification(object.pointer, object.info, field.address, notification))
        return true;

    return object.pointer != object.networkRoot && FindNotification(object.networkRoot, object.networkInfo, field.address, notification);
}

struct DynamicClass
{
    const SchemaClassInfoData_t* info = nullptr;
    std::ptrdiff_t offsetToTop = 0;
};

static DynamicClass ClassFromVTable(const void* table)
{
    static std::unordered_map<const void*, DynamicClass> classes;
    if (!table)
        return {};

    if (const auto found = classes.find(table); found != classes.end())
        return found->second;

    DynamicClass type;
    const auto name = utils::CModule::GetVirtualClassName(table, type.offsetToTop);
    if (name.empty())
        return {};

    auto* scope = g_pSchemaSystem->FindTypeScopeForModule(MODULE_PREFIX "server" MODULE_EXT);
    if (scope)
        type.info = scope->FindDeclaredClass(name.c_str()).Get();
    if (type.info)
        classes.emplace(table, type);

    return type;
}

static void ResolveDynamicClass(Object& object)
{
    if (!object.info || !(object.info->m_nClassFlags1 & SCHEMA_CF1_HAS_VIRTUAL_MEMBERS))
        return;

    const void* table;
    std::memcpy(&table, object.pointer, sizeof(table));
    const auto type = ClassFromVTable(table);
    size_t baseOffset = 0;
    if (type.info && FindClass(type.info, object.info->m_pName, baseOffset) && static_cast<std::ptrdiff_t>(baseOffset) == -type.offsetToTop)
    {
        const bool networkRoot = object.networkRoot == object.pointer;
        object.pointer += type.offsetToTop;
        object.info = type.info;
        if (networkRoot)
        {
            object.networkRoot = object.pointer;
            object.networkInfo = object.info;
        }
    }
}

bool ValueAsObject(Value& value, Object& object)
{
    if (!value.type)
    {
        object = value.owner;
        return object.info != nullptr;
    }

    auto* type = value.type;
    auto* pointer = value.address;
    auto* pointerType = type->ReinterpretAs<CSchemaType_Ptr>();
    if (pointerType)
    {
        std::memcpy(&pointer, value.address, sizeof(pointer));
        type = pointerType->m_pObjectType;
    }

    auto* declared = type ? type->ReinterpretAs<CSchemaType_DeclaredClass>() : nullptr;
    if (!pointer || !declared || !declared->m_pClassInfo)
        return false;

    object = value.owner;
    object.pointer = pointer;
    object.info = declared->m_pClassInfo;
    if (pointerType || value.collectionElement)
    {
        if (pointerType && IsClass(object.info, "CEntityInstance"))
            object.info = reinterpret_cast<CEntityInstance*>(pointer)->Schema_DynamicBinding().Get();

        object.networkRoot = object.pointer;
        object.networkInfo = object.info;
    }

    if (pointerType)
    {
        value.notification = {};
        value.networked = false;
    }

    return object.info != nullptr;
}

static bool ResolveSkeletonInstance(Value& value)
{
    Object scene;
    size_t offset = 0;
    if (!ValueAsObject(value, scene) || !FindClass(scene.info, "CGameSceneNode", offset))
        return false;

    const int index = g_GameData.GetOffset("CGameSceneNode::GetSkeletonInstance");
    if (index < 0 || !scene.info->m_pOuterTypeScope)
        return false;

    auto* info = scene.info->m_pOuterTypeScope->FindDeclaredClass("CSkeletonInstance").Get();
    if (!info)
        return false;

    auto* skeleton = CALL_VIRTUAL(uint8_t*, index, scene.pointer + offset);
    if (!skeleton)
        return false;

    const bool trackNotifications = value.trackNotifications;
    value = {};
    value.owner = {skeleton, info, skeleton, info};
    value.address = skeleton;
    value.size = info->m_nSizeOf;
    value.trackNotifications = trackNotifications;
    return true;
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
bool ResolveVData(Value& value)
{
    const int slot = VDataOffset();
    Object entity;
    size_t baseOffset = 0;
    if (slot < 0 || !ValueAsObject(value, entity) || !FindObjectClass(entity, "CBaseEntity", baseOffset))
        return false;

    const size_t offset = baseOffset + static_cast<size_t>(slot);
    if (entity.info->m_nSizeOf < static_cast<int>(sizeof(void*)) || offset > static_cast<size_t>(entity.info->m_nSizeOf) - sizeof(void*))
        return false;

    // The slot is inside the entity, but its contents are not described by Schema.
    uint8_t* pointer;
    std::memcpy(&pointer, entity.pointer + offset, sizeof(pointer));
    const void* table;
    if (!pointer || !utils::CModule::TryRead(pointer, &table, sizeof(table)))
        return false;

    const auto type = ClassFromVTable(table);
    size_t dataOffset = 0;
    if (!FindClass(type.info, "CEntitySubclassVDataBase", dataOffset) || type.offsetToTop != -static_cast<std::ptrdiff_t>(dataOffset))
        return false;

    pointer += type.offsetToTop;
    Object data{pointer, type.info, pointer, type.info};

    const bool trackNotifications = value.trackNotifications;
    value = {};
    value.owner = data;
    value.address = data.pointer;
    value.size = data.info->m_nSizeOf;
    value.trackNotifications = trackNotifications;
    return true;
}

bool ResolveValue(const RSSchemaObject* path, Value& value)
{
    if (!path || (path->path_length && !path->path) || !ResolveEntity(path->entity_handle, value.owner))
        return false;

    value.address = value.owner.pointer;
    value.size = value.owner.info->m_nSizeOf;
    for (uint32_t i = 0; i < path->path_length; ++i)
    {
        const auto& step = path->path[i];
        if (step.index == SCHEMA_PATH_VDATA)
        {
            if (!ResolveVData(value))
                return false;

            continue;
        }

        if (step.index == SCHEMA_PATH_SKELETON_INSTANCE)
        {
            if (!ResolveSkeletonInstance(value))
                return false;

            continue;
        }

        if (step.index >= 0)
        {
            if (!CollectionElement(value, static_cast<uint32_t>(step.index)))
                return false;

            continue;
        }

        if (step.index != -1 || !ResolveMember(value, step.class_name, step.field_name))
            return false;
    }

    return true;
}

bool ResolveMember(Value& value, const char* className, const char* fieldName)
{
    Object object;
    Field field;
    if (!ValueAsObject(value, object) || !FindField(object, className, fieldName, field))
        return false;

    Notification notification;
    if (value.trackNotifications && field.key.networked && PrepareNotification(field, true, notification))
        value.notification = notification;

    value.owner = field.object;
    value.type = field.key.field->m_pType;
    value.address = field.address;
    value.size = field.key.size;
    value.networked = value.networked || field.key.networked;
    value.collectionElement = false;
    return true;
}

bool CanNotify(const Value& value, bool changeState)
{
    return !changeState || !value.networked || value.notification.object != 0;
}

}  // namespace detail

using namespace detail;

static RSSchemaValueType ScalarKind(SchemaBuiltinType_t type)
{
    switch (type)
    {
        case SCHEMA_BUILTIN_TYPE_INT32:
            return RSSchemaValueType::Int32;
        case SCHEMA_BUILTIN_TYPE_FLOAT32:
            return RSSchemaValueType::Float32;
        default:
            return RSSchemaValueType::Bool;
    }
}

bool Read(const RSSchemaObject* object, const char* className, const char* fieldName, SchemaBuiltinType_t type, int size, void* outValue)
{
    Value value;
    return ResolveValue(object, value) && ResolveMember(value, className, fieldName) && ReadResolved(value, ScalarKind(type), static_cast<uint8_t*>(outValue), size);
}

bool Write(const RSSchemaObject* object, const char* className, const char* fieldName, SchemaBuiltinType_t type, int size, const void* input, bool changeState)
{
    Value value;
    value.trackNotifications = changeState;
    return ResolveValue(object, value) && ResolveMember(value, className, fieldName) &&
           WriteResolved(value, ScalarKind(type), static_cast<const uint8_t*>(input), size, changeState);
}

bool ReadHandle(const RSSchemaObject* object, const char* className, const char* fieldName, int32_t* output)
{
    Value value;
    return ResolveValue(object, value) && ResolveMember(value, className, fieldName) &&
           ReadResolved(value, RSSchemaValueType::EntityHandle, reinterpret_cast<uint8_t*>(output), sizeof(*output));
}

bool WriteHandle(const RSSchemaObject* object, const char* className, const char* fieldName, int32_t input, bool changeState)
{
    Value value;
    value.trackNotifications = changeState;
    return ResolveValue(object, value) && ResolveMember(value, className, fieldName) &&
           WriteResolved(value, RSSchemaValueType::EntityHandle, reinterpret_cast<const uint8_t*>(&input), sizeof(input), changeState);
}

bool IsValid(const RSSchemaObject* object, const char* className)
{
    Object resolved;
    size_t offset = 0;
    return ResolveObject(object, resolved) && FindObjectClass(resolved, className, offset);
}

void* ResolveObjectPointer(const RSSchemaObject* object, const char* className)
{
    Object resolved;
    size_t offset = 0;
    if (!ResolveObject(object, resolved) || !FindObjectClass(resolved, className, offset))
        return nullptr;

    return resolved.pointer + offset;
}

bool StateChanged(const RSSchemaObject* path)
{
    Value value;
    value.trackNotifications = true;
    if (!ResolveValue(path, value) || !CanNotify(value, true))
        return false;

    value.notification.Send();
    return true;
}

}  // namespace source2rust::schema_access
