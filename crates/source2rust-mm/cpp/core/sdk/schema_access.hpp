#pragma once

#include "rust_abi.hpp"
#include "schemalib/schematype.h"

namespace source2rust::schema_access
{

bool Read(const S2RSchemaObject* object, const char* className, const char* fieldName, SchemaBuiltinType_t type, int size, void* outValue);
bool Write(const S2RSchemaObject* object, const char* className, const char* fieldName, SchemaBuiltinType_t type, int size,
           const void* value, bool changeState);
bool ReadHandle(const S2RSchemaObject* object, const char* className, const char* fieldName, int32_t* outValue);
bool WriteHandle(const S2RSchemaObject* object, const char* className, const char* fieldName, int32_t value, bool changeState);
bool IsValid(const S2RSchemaObject* object, const char* className);
void* ResolveObjectPointer(const S2RSchemaObject* object, const char* className);

bool ReadValue(const S2RSchemaObject* value, S2RSchemaValueType kind, uint8_t* output, uint32_t size);
bool WriteValue(const S2RSchemaObject* value, S2RSchemaValueType kind, const uint8_t* input, uint32_t size, bool changeState);
bool ReadString(const S2RSchemaObject* value, uint8_t* output, uint32_t capacity, uint32_t* length);
bool WriteString(const S2RSchemaObject* value, const char* input, bool changeState);
bool CollectionCount(const S2RSchemaObject* value, uint32_t* count);
bool CollectionEdit(const S2RSchemaObject* value, S2RSchemaCollectionAction action, uint32_t index, uint32_t count, bool changeState);
bool StateChanged(const S2RSchemaObject* value);

// Initialize before loading plugins; shut down only after their workers have stopped.
bool InitializeMetadata();
void ShutdownMetadata();
// Immutable layout metadata can be queried from any thread. IsNetworked still needs the game thread.
bool GetOffset(const char* className, const char* fieldName, int32_t* output);
bool GetClassSize(const char* className, int32_t* output);
bool GetFieldSize(const char* className, const char* fieldName, int32_t* output);
bool ClassExists(const char* className, uint8_t* output);
bool HasField(const char* className, const char* fieldName, uint8_t* output);
bool IsNetworked(const char* className, const char* fieldName, uint8_t* output);

}  // namespace source2rust::schema_access
