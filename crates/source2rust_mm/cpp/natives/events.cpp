#include "events.hpp"

#include "../core/events.hpp"
#include "entity2/entitysystem.h"
#include "entity2/entityinstance.h"
#include "interfaces/interfaces.h"

#include <deque>
#include <map>
#include <string>

namespace source2rust
{
namespace
{
std::deque<std::string> g_EventKeyNames;
std::deque<GameEventKeySymbol_t> g_EventKeys;
std::map<std::string, uint32_t, std::less<>> g_EventKeyIds;

const GameEventKeySymbol_t* FindKey(uint32_t key)
{
    return key < g_EventKeys.size() ? &g_EventKeys[key] : nullptr;
}

int32_t EntityHandle(CEntityInstance* entity)
{
    return entity ? entity->GetRefEHandle().ToInt() : -1;
}

CEntityInstance* FindEntity(int32_t handle)
{
    if (handle == -1 || !g_pGameResourceServiceServer)
        return nullptr;
    auto* system = GameEntitySystem();
    return system ? system->GetEntityInstance(CEntityHandle(static_cast<uint32_t>(handle))) : nullptr;
}
}  // namespace

uint32_t EventInternKey(const char* key)
{
    if (!key)
        return UINT32_MAX;

    const auto found = g_EventKeyIds.find(key);
    if (found != g_EventKeyIds.end())
        return found->second;

    if (g_EventKeys.size() >= UINT32_MAX)
        return UINT32_MAX;

    const auto id = static_cast<uint32_t>(g_EventKeys.size());

    g_EventKeyNames.emplace_back(key);
    g_EventKeys.emplace_back(g_EventKeyNames.back().c_str());
    g_EventKeyIds.emplace(g_EventKeyNames.back(), id);

    return id;
}

bool EventGetBoolByKey(void* pointer, uint32_t key)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);
    return event && symbol ? event->GetBool(*symbol) : false;
}

bool EventSetBoolByKey(void* pointer, uint32_t key, bool value)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);

    if (!event || !symbol)
        return false;

    event->SetBool(*symbol, value);

    return true;
}

int32_t EventGetIntByKey(void* pointer, uint32_t key)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);
    return event && symbol ? event->GetInt(*symbol) : 0;
}

bool EventSetIntByKey(void* pointer, uint32_t key, int32_t value)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);

    if (!event || !symbol)
        return false;

    event->SetInt(*symbol, value);

    return true;
}

float EventGetFloatByKey(void* pointer, uint32_t key)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);
    return event && symbol ? event->GetFloat(*symbol) : 0;
}

bool EventSetFloatByKey(void* pointer, uint32_t key, float value)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);

    if (!event || !symbol)
        return false;

    event->SetFloat(*symbol, value);

    return true;
}

const char* EventGetStringByKey(void* pointer, uint32_t key)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);
    return event && symbol ? event->GetString(*symbol) : "";
}

bool EventSetStringByKey(void* pointer, uint32_t key, const char* value)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);

    if (!event || !symbol)
        return false;

    if (!value)
        return false;

    event->SetString(*symbol, value);

    return true;
}

uint64_t EventGetUint64ByKey(void* pointer, uint32_t key)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);
    return event && symbol ? event->GetUint64(*symbol) : 0;
}

bool EventSetUint64ByKey(void* pointer, uint32_t key, uint64_t value)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);

    if (!event || !symbol)
        return false;

    event->SetUint64(*symbol, value);

    return true;
}

void* EventGetPtrByKey(void* pointer, uint32_t key)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);
    return event && symbol ? event->GetPtr(*symbol) : nullptr;
}

int32_t EventGetPlayerSlotByKey(void* pointer, uint32_t key)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);
    return event && symbol ? event->GetPlayerSlot(*symbol).Get() : -1;
}

bool EventSetPlayerSlotByKey(void* pointer, uint32_t key, int32_t value)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);

    if (!event || !symbol)
        return false;

    if (value < -1 || value >= ABSOLUTE_PLAYER_LIMIT)
        return false;

    event->SetPlayer(*symbol, CPlayerSlot(value));

    return true;
}

int32_t EventGetPlayerPawnHandleByKey(void* pointer, uint32_t key)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);
    return event && symbol ? EntityHandle(event->GetPlayerPawn(*symbol)) : -1;
}

int32_t EventGetEntityHandleByKey(void* pointer, uint32_t key)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);
    return event && symbol ? event->GetEHandle(*symbol).ToInt() : -1;
}

bool EventSetEntityHandleByKey(void* pointer, uint32_t key, int32_t value)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);

    if (!event || !symbol)
        return false;

    auto* entity = FindEntity(value);

    if (value != -1 && !entity)
        return false;

    event->SetEntity(*symbol, entity);

    return true;
}

int32_t EventGetPlayerControllerHandleByKey(void* pointer, uint32_t key)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);
    return event && symbol ? EntityHandle(event->GetPlayerController(*symbol)) : -1;
}

bool EventSetPlayerControllerHandleByKey(void* pointer, uint32_t key, int32_t value)
{
    auto* event = static_cast<IGameEvent*>(pointer);
    const auto* symbol = FindKey(key);

    if (!event || !symbol)
        return false;

    auto* entity = FindEntity(value);

    if (value != -1 && !entity)
        return false;

    const int slot = entity ? entity->GetRefEHandle().GetEntryIndex() - 1 : -1;

    if (slot < -1 || slot >= ABSOLUTE_PLAYER_LIMIT)
        return false;

    event->SetPlayer(*symbol, CPlayerSlot(slot));

    return true;
}

const char* EventGetName(void* event)
{
    return event ? static_cast<IGameEvent*>(event)->GetName() : "";
}

bool HookEvent(const char* name, int32_t mode, S2REventCallback callback)
{
    return g_Events.Hook(name, mode, callback);
}

bool UnhookEvent(const char* name, int32_t mode, S2REventCallback callback)
{
    return g_Events.Unhook(name, mode, callback);
}

void* CreateEvent(const char* name, bool force)
{
    return g_Events.Create(name, force);
}

bool FireEvent(void* event, bool dontBroadcast)
{
    return g_Events.Fire(static_cast<IGameEvent*>(event), dontBroadcast);
}

bool CancelEvent(void* event)
{
    return g_Events.Cancel(static_cast<IGameEvent*>(event));
}

int32_t LoadEventsFromFile(const char* path, bool searchAll)
{
    return g_Events.LoadFromFile(path, searchAll);
}

bool FireEventToClient(void* event, int32_t slot)
{
    return g_Events.FireToClient(static_cast<IGameEvent*>(event), slot);
}

void ClearPluginEvents(uintptr_t pluginId)
{
    g_Events.ClearPlugin(pluginId);
}

}  // namespace source2rust
