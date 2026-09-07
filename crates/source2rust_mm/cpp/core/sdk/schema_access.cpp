#include "schema_internal.hpp"

#include "schema.hpp"
#include "entity2/entitysystem.h"
#include "interfaces/interfaces.h"
#include "schemasystem/schemasystem.h"

#include <cstring>

namespace source2rust::schema_access
{
namespace detail
{

const SchemaClassInfoData_t* FindClass(const SchemaClassInfoData_t* info, const char* name, size_t& offset)
{
    if (!info || !name || !*name)
        return nullptr;

    if (std::strcmp(info->m_pszName, name) == 0)
        return info;

    for (uint8_t i = 0; i < info->m_nBaseClassCount; ++i)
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

bool ResolveEntity(int32_t handle, Object& object)
{
    if (!g_pGameResourceServiceServer || !g_pSchemaSystem)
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

bool FindField(const Object& object, const char* className, const char* fieldName, Field& field)
{
    if (!fieldName || !*fieldName)
        return false;

    size_t baseOffset = 0;
    auto* info = FindClass(object.info, className, baseOffset);
    if (!info)
        return false;

    auto key = schema::GetOffset(className, hash_32_fnv1a_const(className), fieldName, hash_32_fnv1a_const(fieldName));
    if (!key.field || !key.owner || !key.field->m_pType || key.size <= 0 || key.offset < 0)
        return false;

    if (std::strcmp(key.owner->m_pszName, className) != 0 || std::strcmp(key.field->m_pszName, fieldName) != 0)
        return false;

    if (info->m_nSize < key.size || key.offset > info->m_nSize - key.size)
        return false;

    size_t offset = baseOffset + key.offset;
    if (object.info->m_nSize < key.size || offset > static_cast<size_t>(object.info->m_nSize - key.size))
        return false;

    Object declaringObject = object;
    declaringObject.pointer += baseOffset;
    declaringObject.info = info;
    field = {declaringObject, key, object.pointer + offset};
    return true;
}

bool ResolveObject(const S2RSchemaObject* path, Object& object)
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
bool FindNotification(uint8_t* pointer, const SchemaClassInfoData_t* info, uint8_t* address, Notification& notification)
{
    struct NetworkClass
    {
        const char* name;
        int index;
    };

    static constexpr NetworkClass classes[] = {
        {"CEntityInstance", 0},
        {"CGameSceneNode", 0},
        {"CModelState", 0},
        {"CEntitySubclassVDataBase", 0},
        {"CPlayerControllerComponent", 0},
        {"CPlayerPawnComponent", 0},
        {"CGlowProperty", 4},
        {"CAttributeContainer", 1},
        {"CSPerRoundStats_t", 1},
        {"CSMatchStats_t", 1},
        {"WeaponPurchaseTracker_t", 1},
        {"CNetworkTransmitComponent", 1},
        {"CNetworkVelocityVector", 1},
        {"CNetworkOriginCellCoordQuantizedVector", 1},
        {"CInButtonState", 1},
        {"VPhysicsCollisionAttribute_t", 1},
        {"CCollisionProperty", 1},
#ifdef _WIN32
        {"CEconItemView", 27},
#else
        {"CEconItemView", 28},
#endif
    };

    if (!info)
        return false;

    auto chain = schema::GetOffset(info->m_pszName, hash_32_fnv1a_const(info->m_pszName), "__m_pChainEntity",
                                   hash_32_fnv1a_const("__m_pChainEntity"));
    if (chain.field && chain.owner)
    {
        size_t baseOffset = 0;
        if (!FindClass(info, chain.owner->m_pszName, baseOffset) || chain.offset < 0)
            return false;

        const size_t offset = baseOffset + chain.offset;
        if (info->m_nSize < static_cast<int>(sizeof(CNetworkVarChainer)) ||
            offset > static_cast<size_t>(info->m_nSize) - sizeof(CNetworkVarChainer))
            return false;

        notification = {reinterpret_cast<uintptr_t>(pointer + offset), static_cast<uint32_t>(address - pointer), -1, true};
        return true;
    }

    for (const auto& entry : classes)
    {
        size_t offset = 0;
        if (FindClass(info, entry.name, offset))
        {
            notification = {reinterpret_cast<uintptr_t>(pointer + offset), static_cast<uint32_t>(address - (pointer + offset)), entry.index,
                            false};
            return true;
        }
    }

    return false;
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

        object.networkRoot = pointer;
        object.networkInfo = object.info;
    }

    if (pointerType)
    {
        value.notification = {};
        value.networked = false;
    }

    return object.info != nullptr;
}

bool ResolveValue(const S2RSchemaObject* path, Value& value)
{
    if (!path || (path->path_length && !path->path) || !ResolveEntity(path->entity_handle, value.owner))
        return false;

    value.address = value.owner.pointer;
    value.size = value.owner.info->m_nSize;
    for (uint32_t i = 0; i < path->path_length; ++i)
    {
        const auto& step = path->path[i];
        if (step.index >= 0)
        {
            if (!CollectionElement(value, static_cast<uint32_t>(step.index)))
                return false;

            continue;
        }

        if (!ResolveMember(value, step.class_name, step.field_name))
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

static S2RSchemaValueType ScalarKind(SchemaBuiltinType_t type)
{
    switch (type)
    {
        case SCHEMA_BUILTIN_TYPE_INT32:
            return S2RSchemaValueType::Int32;
        case SCHEMA_BUILTIN_TYPE_FLOAT32:
            return S2RSchemaValueType::Float32;
        default:
            return S2RSchemaValueType::Bool;
    }
}

bool Read(const S2RSchemaObject* object, const char* className, const char* fieldName, SchemaBuiltinType_t type, int size, void* outValue)
{
    Value value;
    return ResolveValue(object, value) && ResolveMember(value, className, fieldName) &&
           ReadResolved(value, ScalarKind(type), static_cast<uint8_t*>(outValue), size);
}

bool Write(const S2RSchemaObject* object, const char* className, const char* fieldName, SchemaBuiltinType_t type, int size,
           const void* input, bool changeState)
{
    Value value;
    value.trackNotifications = changeState;
    return ResolveValue(object, value) && ResolveMember(value, className, fieldName) &&
           WriteResolved(value, ScalarKind(type), static_cast<const uint8_t*>(input), size, changeState);
}

bool ReadHandle(const S2RSchemaObject* object, const char* className, const char* fieldName, int32_t* output)
{
    Value value;
    return ResolveValue(object, value) && ResolveMember(value, className, fieldName) &&
           ReadResolved(value, S2RSchemaValueType::EntityHandle, reinterpret_cast<uint8_t*>(output), sizeof(*output));
}

bool WriteHandle(const S2RSchemaObject* object, const char* className, const char* fieldName, int32_t input, bool changeState)
{
    Value value;
    value.trackNotifications = changeState;
    return ResolveValue(object, value) && ResolveMember(value, className, fieldName) &&
           WriteResolved(value, S2RSchemaValueType::EntityHandle, reinterpret_cast<const uint8_t*>(&input), sizeof(input), changeState);
}

bool IsValid(const S2RSchemaObject* object, const char* className)
{
    Object resolved;
    return ResolveObject(object, resolved) && IsClass(resolved.info, className);
}

bool StateChanged(const S2RSchemaObject* path)
{
    Value value;
    value.trackNotifications = true;
    if (!ResolveValue(path, value) || !CanNotify(value, true))
        return false;

    value.notification.Send();
    return true;
}

}  // namespace source2rust::schema_access
