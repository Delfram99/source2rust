#pragma once

#include "rust_abi.hpp"

namespace source2rust
{

bool HookEvent(const char* name, int32_t mode, S2REventCallback callback);
bool UnhookEvent(const char* name, int32_t mode, S2REventCallback callback);
void* CreateEvent(const char* name, bool force);
bool FireEvent(void* event, bool dontBroadcast);
bool CancelEvent(void* event);
int32_t LoadEventsFromFile(const char* path, bool searchAll);
bool FireEventToClient(void* event, int32_t slot);
uint32_t EventInternKey(const char* key);
bool EventGetBoolByKey(void* event, uint32_t key);
int32_t EventGetIntByKey(void* event, uint32_t key);
float EventGetFloatByKey(void* event, uint32_t key);
const char* EventGetStringByKey(void* event, uint32_t key);
uint64_t EventGetUint64ByKey(void* event, uint32_t key);
void* EventGetPtrByKey(void* event, uint32_t key);
int32_t EventGetPlayerSlotByKey(void* event, uint32_t key);
int32_t EventGetPlayerPawnHandleByKey(void* event, uint32_t key);
int32_t EventGetEntityHandleByKey(void* event, uint32_t key);
int32_t EventGetPlayerControllerHandleByKey(void* event, uint32_t key);
bool EventSetBoolByKey(void* event, uint32_t key, bool value);
bool EventSetIntByKey(void* event, uint32_t key, int32_t value);
bool EventSetFloatByKey(void* event, uint32_t key, float value);
bool EventSetStringByKey(void* event, uint32_t key, const char* value);
bool EventSetUint64ByKey(void* event, uint32_t key, uint64_t value);
bool EventSetPlayerSlotByKey(void* event, uint32_t key, int32_t value);
bool EventSetEntityHandleByKey(void* event, uint32_t key, int32_t value);
bool EventSetPlayerControllerHandleByKey(void* event, uint32_t key, int32_t value);
void ClearPluginEvents(uintptr_t pluginId);
const char* EventGetName(void* event);

}  // namespace source2rust
