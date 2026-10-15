#include "schema.hpp"

#include "../core/sdk/schema_access.hpp"

namespace source2rust
{

bool SchemaGetInt(const S2RSchemaObject* object, const char* className, const char* fieldName, int32_t* outValue) noexcept
{
    return schema_access::Read(object, className, fieldName, SCHEMA_BUILTIN_TYPE_INT32, sizeof(*outValue), outValue);
}

bool SchemaGetFloat(const S2RSchemaObject* object, const char* className, const char* fieldName, float* outValue) noexcept
{
    return schema_access::Read(object, className, fieldName, SCHEMA_BUILTIN_TYPE_FLOAT32, sizeof(*outValue), outValue);
}

bool SchemaGetBool(const S2RSchemaObject* object, const char* className, const char* fieldName, uint8_t* outValue) noexcept
{
    return schema_access::Read(object, className, fieldName, SCHEMA_BUILTIN_TYPE_BOOL, sizeof(*outValue), outValue);
}

bool SchemaSetInt(const S2RSchemaObject* object, const char* className, const char* fieldName, int32_t value, bool changeState) noexcept
{
    return schema_access::Write(object, className, fieldName, SCHEMA_BUILTIN_TYPE_INT32, sizeof(value), &value, changeState);
}

bool SchemaSetFloat(const S2RSchemaObject* object, const char* className, const char* fieldName, float value, bool changeState) noexcept
{
    return schema_access::Write(object, className, fieldName, SCHEMA_BUILTIN_TYPE_FLOAT32, sizeof(value), &value, changeState);
}

bool SchemaSetBool(const S2RSchemaObject* object, const char* className, const char* fieldName, uint8_t value, bool changeState) noexcept
{
    value = value != 0;
    return schema_access::Write(object, className, fieldName, SCHEMA_BUILTIN_TYPE_BOOL, sizeof(value), &value, changeState);
}

bool SchemaGetHandle(const S2RSchemaObject* object, const char* className, const char* fieldName, int32_t* outValue) noexcept
{
    return schema_access::ReadHandle(object, className, fieldName, outValue);
}

bool SchemaSetHandle(const S2RSchemaObject* object, const char* className, const char* fieldName, int32_t value, bool changeState) noexcept
{
    return schema_access::WriteHandle(object, className, fieldName, value, changeState);
}

bool SchemaIsValid(const S2RSchemaObject* object, const char* className) noexcept
{
    return schema_access::IsValid(object, className);
}

bool SchemaRead(const S2RSchemaObject* value, S2RSchemaValueType kind, uint8_t* output, uint32_t size) noexcept
{
    return schema_access::ReadValue(value, kind, output, size);
}

bool SchemaWrite(const S2RSchemaObject* value, S2RSchemaValueType kind, const uint8_t* input, uint32_t size, bool changeState) noexcept
{
    return schema_access::WriteValue(value, kind, input, size, changeState);
}

bool SchemaReadString(const S2RSchemaObject* value, uint8_t* output, uint32_t capacity, uint32_t* length) noexcept
{
    return schema_access::ReadString(value, output, capacity, length);
}

bool SchemaWriteString(const S2RSchemaObject* value, const char* input, bool changeState) noexcept
{
    return schema_access::WriteString(value, input, changeState);
}

bool SchemaCollectionCount(const S2RSchemaObject* value, uint32_t* count) noexcept
{
    return schema_access::CollectionCount(value, count);
}

bool SchemaCollectionEdit(const S2RSchemaObject* value, S2RSchemaCollectionAction action, uint32_t index, uint32_t count,
                          bool changeState) noexcept
{
    return schema_access::CollectionEdit(value, action, index, count, changeState);
}

bool SchemaStateChanged(const S2RSchemaObject* value) noexcept
{
    return schema_access::StateChanged(value);
}

bool SchemaGetOffset(const char* className, const char* fieldName, int32_t* output) noexcept
{
    return schema_access::GetOffset(className, fieldName, output);
}

bool SchemaGetClassSize(const char* className, int32_t* output) noexcept
{
    return schema_access::GetClassSize(className, output);
}

bool SchemaGetFieldSize(const char* className, const char* fieldName, int32_t* output) noexcept
{
    return schema_access::GetFieldSize(className, fieldName, output);
}

bool SchemaClassExists(const char* className, uint8_t* output) noexcept
{
    return schema_access::ClassExists(className, output);
}

bool SchemaHasField(const char* className, const char* fieldName, uint8_t* output) noexcept
{
    return schema_access::HasField(className, fieldName, output);
}

bool SchemaIsNetworked(const char* className, const char* fieldName, uint8_t* output) noexcept
{
    return schema_access::IsNetworked(className, fieldName, output);
}

}  // namespace source2rust
