#include "keyvalues.hpp"

#include "tier0/keyvalues.h"

namespace source2rust
{
namespace
{
KeyValues* Node(uint64_t handle)
{
    return reinterpret_cast<KeyValues*>(handle);
}
}  // namespace

uint64_t KeyValuesCreate(const char* name)
{
    return reinterpret_cast<uint64_t>(new KeyValues(name));
}

void KeyValuesDestroy(uint64_t handle)
{
    delete Node(handle);
}

uint64_t KeyValuesMakeCopy(uint64_t handle)
{
    return reinterpret_cast<uint64_t>(Node(handle)->MakeCopy());
}

void KeyValuesClear(uint64_t handle)
{
    Node(handle)->Clear();
}

const char* KeyValuesGetName(uint64_t handle)
{
    return Node(handle)->GetName();
}

void KeyValuesSetName(uint64_t handle, const char* name)
{
    Node(handle)->SetName(name);
}

uint64_t KeyValuesFindKey(uint64_t handle, const char* keyName)
{
    return reinterpret_cast<uint64_t>(Node(handle)->FindKey(keyName, false));
}

uint64_t KeyValuesFindOrCreateKey(uint64_t handle, const char* keyName)
{
    return reinterpret_cast<uint64_t>(Node(handle)->FindKey(keyName, true));
}

uint64_t KeyValuesCreateKey(uint64_t handle, const char* keyName)
{
    return reinterpret_cast<uint64_t>(Node(handle)->AddKey(keyName));
}

uint64_t KeyValuesCreateNewKey(uint64_t handle)
{
    return reinterpret_cast<uint64_t>(Node(handle)->CreateNewKey());
}

void KeyValuesAddSubKey(uint64_t handle, uint64_t subHandle)
{
    Node(handle)->AddSubKey(Node(subHandle));
}

uint64_t KeyValuesGetFirstSubKey(uint64_t handle)
{
    return reinterpret_cast<uint64_t>(Node(handle)->GetFirstSubKey());
}

uint64_t KeyValuesGetNextKey(uint64_t handle)
{
    return reinterpret_cast<uint64_t>(Node(handle)->GetNextKey());
}

bool KeyValuesIsEmpty(uint64_t handle, const char* keyName)
{
    return Node(handle)->IsEmpty(keyName);
}

int32_t KeyValuesGetInt(uint64_t handle, const char* key, int32_t defaultValue)
{
    return Node(handle)->GetInt(key, defaultValue);
}

float KeyValuesGetFloat(uint64_t handle, const char* key, float defaultValue)
{
    return Node(handle)->GetFloat(key, defaultValue);
}

const char* KeyValuesGetString(uint64_t handle, const char* key, const char* defaultValue)
{
    return Node(handle)->GetString(key, defaultValue);
}

bool KeyValuesGetBool(uint64_t handle, const char* key, bool defaultValue)
{
    return Node(handle)->GetBool(key, defaultValue);
}

S2RColor KeyValuesGetColor(uint64_t handle, const char* key, S2RColor defaultValue)
{
    const auto value = Node(handle)->GetColor(key, Color(defaultValue.r, defaultValue.g, defaultValue.b, defaultValue.a));
    return {static_cast<uint8_t>(value.r()), static_cast<uint8_t>(value.g()), static_cast<uint8_t>(value.b()),
            static_cast<uint8_t>(value.a())};
}

void* KeyValuesGetPtr(uint64_t handle, const char* key, void* defaultValue)
{
    return Node(handle)->GetPtr(key, defaultValue);
}

void KeyValuesSetInt(uint64_t handle, const char* key, int32_t value)
{
    Node(handle)->SetInt(key, value);
}

void KeyValuesSetFloat(uint64_t handle, const char* key, float value)
{
    Node(handle)->SetFloat(key, value);
}

void KeyValuesSetString(uint64_t handle, const char* key, const char* value)
{
    Node(handle)->SetString(key, value);
}

void KeyValuesSetBool(uint64_t handle, const char* key, bool value)
{
    Node(handle)->SetBool(key, value);
}

void KeyValuesSetColor(uint64_t handle, const char* key, S2RColor value)
{
    Node(handle)->SetColor(key, Color(value.r, value.g, value.b, value.a));
}

void KeyValuesSetPtr(uint64_t handle, const char* key, void* value)
{
    Node(handle)->SetPtr(key, value);
}
}  // namespace source2rust
