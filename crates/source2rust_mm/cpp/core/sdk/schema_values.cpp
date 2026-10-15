#include "schema_internal.hpp"

#include "entity2/entitysystem.h"
#include "interfaces/interfaces.h"
#include "mathlib/transform.h"
#include "tier0/utlstring.h"
#include "tier0/utlsymbollarge.h"

#include <cstring>
#include <limits>

namespace source2rust::schema_access
{
namespace detail
{

bool CompatibleValue(const Value& value, S2RSchemaValueType kind, uint32_t size)
{
    auto* type = value.type;
    if (!type)
        return false;

    if (kind == S2RSchemaValueType::Float32 && size == 4 && value.size == 8 && type->IsTypeByName("CNetworkedQuantizedFloat"))
        return true;

    if (value.size != static_cast<int>(size))
        return false;

    switch (kind)
    {
        case S2RSchemaValueType::Int8:
            return size == 1 && (type->IsBuiltinType(SCHEMA_BUILTIN_TYPE_INT8) || type->IsTypeByName("AttachmentHandle_t"));
        case S2RSchemaValueType::UInt8:
            return size == 1 && (type->IsBuiltinType(SCHEMA_BUILTIN_TYPE_UINT8) || type->IsTypeByName("AmmoIndex_t") ||
                                 type->IsTypeByName("CBitVec< 64 >") || type->IsTypeByName("CTypedBitVec< 64 >"));
        case S2RSchemaValueType::Int16:
            return size == 2 && (type->IsBuiltinType(SCHEMA_BUILTIN_TYPE_INT16));
        case S2RSchemaValueType::UInt16:
            return size == 2 && (type->IsBuiltinType(SCHEMA_BUILTIN_TYPE_UINT16));
        case S2RSchemaValueType::Int32:
            return size == 4 &&
                   (type->IsBuiltinType(SCHEMA_BUILTIN_TYPE_INT32) || type->IsTypeByName("GameTick_t") ||
                    type->IsTypeByName("CPlayerSlot") || type->IsTypeByName("CSplitScreenSlot") || type->IsTypeByName("HSequence"));
        case S2RSchemaValueType::UInt32:
            return size == 4 && (type->IsBuiltinType(SCHEMA_BUILTIN_TYPE_UINT32));
        case S2RSchemaValueType::Int64:
            return size == 8 && (type->IsBuiltinType(SCHEMA_BUILTIN_TYPE_INT64));
        case S2RSchemaValueType::UInt64:
            return size == 8 && (type->IsBuiltinType(SCHEMA_BUILTIN_TYPE_UINT64));
        case S2RSchemaValueType::Float32:
            return size == 4 && (type->IsBuiltinType(SCHEMA_BUILTIN_TYPE_FLOAT32) || type->IsTypeByName("GameTime_t"));
        case S2RSchemaValueType::Float64:
            return size == 8 && (type->IsBuiltinType(SCHEMA_BUILTIN_TYPE_FLOAT64));
        case S2RSchemaValueType::Bool:
            return size == 1 && (type->IsBuiltinType(SCHEMA_BUILTIN_TYPE_BOOL));
        case S2RSchemaValueType::Char:
            return size == 1 && (type->IsBuiltinType(SCHEMA_BUILTIN_TYPE_CHAR));
        case S2RSchemaValueType::Enum8:
            return size == 1 && type->ReinterpretAs<CSchemaType_DeclaredEnum>();
        case S2RSchemaValueType::Enum16:
            return size == 2 && type->ReinterpretAs<CSchemaType_DeclaredEnum>();
        case S2RSchemaValueType::Enum32:
            return size == 4 && type->ReinterpretAs<CSchemaType_DeclaredEnum>();
        case S2RSchemaValueType::Enum64:
            return size == 8 && type->ReinterpretAs<CSchemaType_DeclaredEnum>();
        case S2RSchemaValueType::Vector2D:
            return size == 8 && (type->IsTypeByName("Vector2D"));
        case S2RSchemaValueType::Vector:
            return size == 12 && (type->IsTypeByName("Vector") || type->IsTypeByName("VectorWS") || type->IsTypeByName("RotationVector"));
        case S2RSchemaValueType::Vector4D:
            return size == 16 && (type->IsTypeByName("Vector4D"));
        case S2RSchemaValueType::QAngle:
            return size == 12 && (type->IsTypeByName("QAngle"));
        case S2RSchemaValueType::Quaternion:
            return size == 16 && (type->IsTypeByName("Quaternion"));
        case S2RSchemaValueType::Color:
            return size == 4 && (type->IsTypeByName("Color"));
        case S2RSchemaValueType::Transform:
            return size == 32 && (type->IsTypeByName("CTransform") || type->IsTypeByName("CTransformWS"));
        case S2RSchemaValueType::Matrix3x4:
            return size == 48 && (type->IsTypeByName("matrix3x4_t"));
        case S2RSchemaValueType::StringToken:
            return size == 4 && (type->IsTypeByName("CUtlStringToken"));
        case S2RSchemaValueType::EntityIndex:
            return size == 4 && (type->IsTypeByName("CEntityIndex"));
        case S2RSchemaValueType::WorldGroupId:
            return size == 4 && (type->IsTypeByName("WorldGroupId_t"));
        case S2RSchemaValueType::EntityHandle:
            return size == 4 && (HandleClass(type, value.size) || type->IsTypeByName("CEntityHandle"));
        case S2RSchemaValueType::ResourceHandle:
        {
            const char* name = type->m_sTypeName.String();
            return size == 8 && name &&
                   (std::strncmp(name, "CStrongHandle<", 14) == 0 || std::strncmp(name, "CStrongHandleCopyable<", 21) == 0 ||
                    std::strncmp(name, "CWeakHandle<", 12) == 0);
        }
        default:
            return false;
    }
}

}  // namespace detail

using namespace detail;

bool detail::ReadResolved(const Value& value, S2RSchemaValueType kind, uint8_t* output, uint32_t size)
{
    if (!output || !CompatibleValue(value, kind, size))
        return false;

    if (kind == S2RSchemaValueType::Bool)
        *output = *value.address != 0;
    else if (kind == S2RSchemaValueType::Transform)
    {
        // The aligned position has padding before the quaternion.
        std::memcpy(output, value.address, 12);
        std::memset(output + 12, 0, 4);
        std::memcpy(output + 16, value.address + 16, 16);
    }
    else
        std::memcpy(output, value.address, size);

    return true;
}

bool detail::WriteResolved(const Value& value, S2RSchemaValueType kind, const uint8_t* input, uint32_t size, bool changeState)
{
    if (!input || kind == S2RSchemaValueType::ResourceHandle || !CompatibleValue(value, kind, size) || !CanNotify(value, changeState))
        return false;

    if (kind == S2RSchemaValueType::EntityHandle)
    {
        int32_t handle;
        std::memcpy(&handle, input, sizeof(handle));
        if (static_cast<uint32_t>(handle) != INVALID_EHANDLE_INDEX)
        {
            Object target;
            if (!ResolveEntity(handle, target))
                return false;

            auto* info = HandleClass(value.type, value.size);
            size_t offset = 0;
            if (info && !FindClass(target.info, info->m_pszName, offset))
                return false;
        }
    }

    if (kind == S2RSchemaValueType::Bool)
        *value.address = *input != 0;
    else if (kind == S2RSchemaValueType::Transform)
    {
        std::memcpy(value.address, input, 12);
        std::memcpy(value.address + 16, input + 16, 16);
    }
    else
        std::memcpy(value.address, input, size);

    if (changeState)
        value.notification.Send();

    return true;
}

bool ReadValue(const S2RSchemaObject* path, S2RSchemaValueType kind, uint8_t* output, uint32_t size)
{
    Value value;
    return ResolveValue(path, value) && ReadResolved(value, kind, output, size);
}

bool WriteValue(const S2RSchemaObject* path, S2RSchemaValueType kind, const uint8_t* input, uint32_t size, bool changeState)
{
    Value value;
    value.trackNotifications = changeState;
    return ResolveValue(path, value) && WriteResolved(value, kind, input, size, changeState);
}

namespace
{

enum class StringStorage
{
    Invalid,
    Buffer,
    Pointer,
    Symbol,
    UtlString
};

StringStorage Storage(const Value& value)
{
    auto* type = value.type;
    if (!type)
        return StringStorage::Invalid;

    if (auto* array = type->ReinterpretAs<CSchemaType_FixedArray>())
        if (array->m_pElementType->IsBuiltinType(SCHEMA_BUILTIN_TYPE_CHAR) && array->m_nElementSize == 1)
            return StringStorage::Buffer;

    if (auto* pointer = type->ReinterpretAs<CSchemaType_Ptr>())
        if (pointer->m_pObjectType->IsBuiltinType(SCHEMA_BUILTIN_TYPE_CHAR))
            return StringStorage::Pointer;

    if (value.size == sizeof(CUtlString) && type->IsTypeByName("CUtlString"))
        return StringStorage::UtlString;

    if (value.size == sizeof(CUtlSymbolLarge) && (type->IsTypeByName("CUtlSymbolLarge") || type->IsTypeByName("CGlobalSymbol") ||
                                                  type->IsTypeByName("CGameSoundEventName") || type->IsTypeByName("string_t")))
        return StringStorage::Symbol;

    return StringStorage::Invalid;
}

}  // namespace

bool ReadString(const S2RSchemaObject* path, uint8_t* output, uint32_t capacity, uint32_t* length)
{
    Value value;
    if (!length || !ResolveValue(path, value))
        return false;

    const char* text = nullptr;
    size_t size = 0;
    auto storage = Storage(value);
    switch (storage)
    {
        case StringStorage::Buffer:
        {
            text = reinterpret_cast<const char*>(value.address);
            auto* end = static_cast<const char*>(std::memchr(text, 0, value.size));
            size = end ? static_cast<size_t>(end - text) : static_cast<size_t>(value.size);
            break;
        }
        case StringStorage::Pointer:
            std::memcpy(&text, value.address, sizeof(text));
            break;
        case StringStorage::Symbol:
            text = reinterpret_cast<const CUtlSymbolLarge*>(value.address)->String();
            break;
        case StringStorage::UtlString:
            text = reinterpret_cast<const CUtlString*>(value.address)->Get();
            break;
        default:
            return false;
    }

    if (storage != StringStorage::Buffer)
        size = text ? std::strlen(text) : 0;

    if (size > (std::numeric_limits<uint32_t>::max)())
        return false;

    *length = static_cast<uint32_t>(size);
    if (output && capacity < size)
        return false;

    if (output && size)
        std::memcpy(output, text, size);

    return true;
}

bool WriteString(const S2RSchemaObject* path, const char* input, bool changeState)
{
    Value value;
    value.trackNotifications = changeState;
    if (!input || !ResolveValue(path, value) || !CanNotify(value, changeState))
        return false;

    switch (Storage(value))
    {
        case StringStorage::Buffer:
        {
            size_t size = std::strlen(input);
            if (size >= static_cast<size_t>(value.size))
                return false;

            std::memcpy(value.address, input, size + 1);
            break;
        }
        case StringStorage::Symbol:
        {
            auto* system = GameEntitySystem();
            if (!system)
                return false;

            auto symbol = *input ? system->AllocPooledString(input) : CUtlSymbolLarge();
            *reinterpret_cast<CUtlSymbolLarge*>(value.address) = symbol;
            break;
        }
        case StringStorage::UtlString:
            *reinterpret_cast<CUtlString*>(value.address) = input;
            break;
        default:
            return false;
    }

    if (changeState)
        value.notification.Send();

    return true;
}

}  // namespace source2rust::schema_access
