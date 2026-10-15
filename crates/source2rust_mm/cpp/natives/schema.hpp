#pragma once

#include "rust_abi.hpp"

namespace source2rust
{

bool SchemaGetInt(const S2RSchemaObject* object, const char* className, const char* fieldName, int32_t* outValue) noexcept;
bool SchemaGetFloat(const S2RSchemaObject* object, const char* className, const char* fieldName, float* outValue) noexcept;
bool SchemaGetBool(const S2RSchemaObject* object, const char* className, const char* fieldName, uint8_t* outValue) noexcept;

bool SchemaSetInt(const S2RSchemaObject* object, const char* className, const char* fieldName, int32_t value, bool changeState) noexcept;
bool SchemaSetFloat(const S2RSchemaObject* object, const char* className, const char* fieldName, float value, bool changeState) noexcept;
bool SchemaSetBool(const S2RSchemaObject* object, const char* className, const char* fieldName, uint8_t value, bool changeState) noexcept;

bool SchemaGetHandle(const S2RSchemaObject* object, const char* className, const char* fieldName, int32_t* outValue) noexcept;
bool SchemaSetHandle(const S2RSchemaObject* object, const char* className, const char* fieldName, int32_t value, bool changeState) noexcept;
bool SchemaIsValid(const S2RSchemaObject* object, const char* className) noexcept;

bool SchemaRead(const S2RSchemaObject* value, S2RSchemaValueType kind, uint8_t* output, uint32_t size) noexcept;
bool SchemaWrite(const S2RSchemaObject* value, S2RSchemaValueType kind, const uint8_t* input, uint32_t size, bool changeState) noexcept;
bool SchemaReadString(const S2RSchemaObject* value, uint8_t* output, uint32_t capacity, uint32_t* length) noexcept;
bool SchemaWriteString(const S2RSchemaObject* value, const char* input, bool changeState) noexcept;
bool SchemaCollectionCount(const S2RSchemaObject* value, uint32_t* count) noexcept;
bool SchemaCollectionEdit(const S2RSchemaObject* value, S2RSchemaCollectionAction action, uint32_t index, uint32_t count,
                          bool changeState) noexcept;
bool SchemaStateChanged(const S2RSchemaObject* value) noexcept;

bool SchemaGetOffset(const char* className, const char* fieldName, int32_t* output) noexcept;
bool SchemaGetClassSize(const char* className, int32_t* output) noexcept;
bool SchemaGetFieldSize(const char* className, const char* fieldName, int32_t* output) noexcept;
bool SchemaClassExists(const char* className, uint8_t* output) noexcept;
bool SchemaHasField(const char* className, const char* fieldName, uint8_t* output) noexcept;
bool SchemaIsNetworked(const char* className, const char* fieldName, uint8_t* output) noexcept;

}  // namespace source2rust
