#pragma once

#include "schema_internal.hpp"

#include <cstring>
#include <type_traits>

namespace source2rust::schema_access
{

CSchemaType* ResolveField(const char* owner, const char* name, int& offset, int& size);
const SchemaClassInfoData_t* ResolveEmbedded(const char* owner, const char* name, const char* expected, int& offset);
bool InvalidField(const char* owner, const char* name);

// Bind once on the game thread. Offset zero is valid, including for embedded fields.
template <typename T>
class BoundField
{
public:
    bool Bind(const char* owner, const char* name, const char* expected)
    {
        offset = -1;
        int position, size;
        auto* type = ResolveField(owner, name, position, size);
        if (!type || size != sizeof(T) || position % alignof(T) != 0 || !Matches(type, expected))
            return InvalidField(owner, name);

        offset = position;
        return true;
    }

    bool BindNested(const char* owner, const char* member, const char* embedded, const char* name, const char* expected)
    {
        offset = -1;
        int base;
        const auto* info = ResolveEmbedded(owner, member, embedded, base);
        if (!info || base % alignof(T) != 0)
            return InvalidField(owner, member);
        if (!Bind(embedded, name, expected))
            return false;
        if (offset > info->m_nSizeOf - static_cast<int>(sizeof(T)))
        {
            offset = -1;
            return InvalidField(embedded, name);
        }

        offset += base;
        return true;
    }

    explicit operator bool() const
    {
        return offset >= 0;
    }

    // Handles and service pointers may have different C++ wrapper types in the engine.
    auto Read(const void* object) const
    {
        static_assert(std::is_trivially_copyable_v<T> && !std::is_array_v<T>);
        T value;
        std::memcpy(&value, static_cast<const uint8_t*>(object) + offset, sizeof(T));
        return value;
    }

    T& Get(void* object) const
    {
        return *reinterpret_cast<T*>(static_cast<uint8_t*>(object) + offset);
    }

    const T& Get(const void* object) const
    {
        return *reinterpret_cast<const T*>(static_cast<const uint8_t*>(object) + offset);
    }

private:
    int offset = -1;

    static bool Matches(CSchemaType* type, const char* expected)
    {
        if constexpr (std::is_same_v<T, CEntityHandle>)
        {
            const auto* target = detail::HandleClass(type, sizeof(T));
            return target && target->m_pName && std::strcmp(target->m_pName, expected) == 0;
        }
        else if constexpr (std::is_pointer_v<T>)
        {
            auto* pointer = type->ReinterpretAs<CSchemaType_Ptr>();
            return pointer && pointer->m_pObjectType && pointer->m_pObjectType->IsDeclaredClass(expected);
        }
        else if constexpr (std::is_array_v<T>)
        {
            auto* array = type->ReinterpretAs<CSchemaType_FixedArray>();
            return array && array->m_nElementCount == std::extent_v<T> && array->m_nElementSize == sizeof(std::remove_extent_t<T>) && array->m_pElementType &&
                   array->m_pElementType->IsTypeByName(expected);
        }
        else
            return type->IsTypeByName(expected);
    }
};

struct CoreFields
{
    BoundField<CEntityHandle> playerPawn, currentPawn, activeWeapon, owner;
    BoundField<void*> movementServices, weaponServices, itemServices, collision;
    BoundField<uint64[3]> buttonStates;
    BoundField<uint8_t> lifeState, moveCollide, team;
    BoundField<uint16_t> hierarchy, itemDefinition;
    BoundField<CNetworkVarChainer> pawnChain;

    void Bind();
};

extern CoreFields fields;

}  // namespace source2rust::schema_access
