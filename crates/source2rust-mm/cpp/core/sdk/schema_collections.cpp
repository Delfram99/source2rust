#include "schema_internal.hpp"

#include <climits>

namespace source2rust::schema_access
{
namespace detail
{

bool CollectionSize(const Value& value, uint32_t& count)
{
    if (!value.type)
        return false;

    if (auto* array = value.type->ReinterpretAs<CSchemaType_FixedArray>())
    {
        count = array->m_nElementCount;
        return array->m_nElementCount >= 0;
    }

    if (value.type->IsTypeByName("CBitVec< 64 >") || value.type->IsTypeByName("CTypedBitVec< 64 >"))
    {
        count = 8;
        return value.size == 8;
    }

    auto* collection = value.type->ReinterpretAs<CSchemaType_Atomic_CollectionOfT>();
    if (!collection || !collection->m_pfnManipulator)
        return false;

    auto size =
        reinterpret_cast<uintptr_t>(collection->m_pfnManipulator(SCHEMA_COLLECTION_MANIPULATOR_ACTION_GET_COUNT, value.address, 0, 0));
    if (size > INT_MAX)
        return false;

    count = static_cast<uint32_t>(size);
    return true;
}

bool CollectionElement(Value& value, uint32_t index)
{
    uint32_t count;
    if (!CollectionSize(value, count) || index >= count)
        return false;

    if (auto* array = value.type->ReinterpretAs<CSchemaType_FixedArray>())
    {
        value.address += static_cast<size_t>(index) * array->m_nElementSize;
        value.type = array->m_pElementType;
        value.size = array->m_nElementSize;
    }
    else if (auto* collection = value.type->ReinterpretAs<CSchemaType_Atomic_CollectionOfT>())
    {
        value.address =
            static_cast<uint8_t*>(collection->m_pfnManipulator(SCHEMA_COLLECTION_MANIPULATOR_ACTION_GET_ELEMENT, value.address, index, 0));
        value.type = collection->m_pTemplateType;
        value.size = collection->m_nElementSize;
        value.collectionElement = true;
    }
    else
    {
        // CBitVec<64> is exposed as eight bytes, like CounterStrikeSharp.
        value.address += index;
        value.size = 1;
    }

    return value.address && value.type && value.size > 0;
}

}  // namespace detail

using namespace detail;

bool CollectionCount(const S2RSchemaObject* path, uint32_t* count)
{
    Value value;
    uint32_t size;
    if (!count || !ResolveValue(path, value) || !CollectionSize(value, size))
        return false;

    *count = size;
    return true;
}

bool CollectionEdit(const S2RSchemaObject* path, S2RSchemaCollectionAction action, uint32_t index, uint32_t count, bool changeState)
{
    Value value;
    value.trackNotifications = changeState;
    uint32_t size;
    if (!ResolveValue(path, value) || !CollectionSize(value, size) || !CanNotify(value, changeState))
        return false;

    auto* collection = value.type->ReinterpretAs<CSchemaType_Atomic_CollectionOfT>();
    if (!collection || !collection->m_pfnManipulator || index > INT_MAX || count > INT_MAX)
        return false;

    SchemaCollectionManipulatorAction_t operation;
    switch (action)
    {
        case S2RSchemaCollectionAction::Resize:
            operation = SCHEMA_COLLECTION_MANIPULATOR_ACTION_SET_COUNT;
            break;
        case S2RSchemaCollectionAction::Insert:
            if (index > size || count > INT_MAX - size)
                return false;
            operation = SCHEMA_COLLECTION_MANIPULATOR_ACTION_INSERT_BEFORE;
            break;
        case S2RSchemaCollectionAction::Remove:
            if (index > size || count > size - index)
                return false;
            operation = SCHEMA_COLLECTION_MANIPULATOR_ACTION_REMOVE_MULTIPLE;
            break;
        case S2RSchemaCollectionAction::Swap:
            if (index >= size || count >= size)
                return false;
            operation = SCHEMA_COLLECTION_MANIPULATOR_ACTION_SWAP_ELEMENTS;
            break;
        default:
            return false;
    }

    collection->m_pfnManipulator(operation, value.address, index, count);
    if (changeState)
        value.notification.Send();

    return true;
}

}  // namespace source2rust::schema_access
