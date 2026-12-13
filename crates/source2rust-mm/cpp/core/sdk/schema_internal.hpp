#pragma once

#include "schema_access.hpp"
#include "schema.hpp"

namespace source2rust::schema_access::detail
{

struct Object
{
    uint8_t* pointer;
    const SchemaClassInfoData_t* info;
    uint8_t* networkRoot;
    const SchemaClassInfoData_t* networkInfo;
};

struct Field
{
    Object object;
    SchemaKey key;
    uint8_t* address;
};

struct Notification
{
    uintptr_t object = 0;
    uint32_t offset = 0;
    int virtualIndex = -1;
    bool chained = false;

    void Send() const;
};

struct Value
{
    Object owner{};
    CSchemaType* type = nullptr;
    uint8_t* address = nullptr;
    int size = 0;
    Notification notification;
    bool networked = false;
    bool collectionElement = false;
    bool trackNotifications = false;
};

const SchemaClassInfoData_t* FindClass(const SchemaClassInfoData_t* info, const char* name, size_t& offset);
bool IsClass(const SchemaClassInfoData_t* info, const char* name);
bool LookupField(const char* className, const char* fieldName, SchemaKey& key);
bool FindNotification(uint8_t* pointer, const SchemaClassInfoData_t* info, uint8_t* address, Notification& notification);
bool ResolveEntity(int32_t handle, Object& object);
bool ResolveValue(const RSSchemaObject* path, Value& value);
int VDataOffset();
bool ResolveVData(Value& value);
bool ResolveMember(Value& value, const char* className, const char* fieldName);
bool ValueAsObject(Value& value, Object& object);
bool CanNotify(const Value& value, bool changeState);
void ClearNotificationCache();
bool CompatibleValue(const Value& value, RSSchemaValueType kind, uint32_t size);
bool ReadResolved(const Value& value, RSSchemaValueType kind, uint8_t* output, uint32_t size);
bool WriteResolved(const Value& value, RSSchemaValueType kind, const uint8_t* input, uint32_t size, bool changeState);
const SchemaClassInfoData_t* HandleClass(CSchemaType* type, int size);
bool CollectionSize(const Value& value, uint32_t& count);
bool CollectionElement(Value& value, uint32_t index);

}  // namespace source2rust::schema_access::detail
