#pragma once

#include <cstddef>
#include "mathlib/vector.h"

class CEntityInstance;
class CEntityKeyValues;
class CGameEntitySystem;

namespace source2rust::entities
{
bool Initialize(char* error, std::size_t maxlen);
CGameEntitySystem* System();
CEntityInstance* FromHandle(int handle);
int Handle(CEntityInstance* entity);
CEntityInstance* FindByClassname(CGameEntitySystem* system, CEntityInstance* start, const char* name);
CEntityInstance* FindByName(CGameEntitySystem* system, CEntityInstance* start, const char* name);
CEntityInstance* Create(const char* classname);
void DispatchSpawn(CEntityInstance* entity, CEntityKeyValues* keyValues = nullptr);
bool Remove(CEntityInstance* entity);
void AcceptInput(CEntityInstance* entity, const char* input, CEntityInstance* activator, CEntityInstance* caller, const char* value);
bool SetMoveType(CEntityInstance* entity, int moveType);
void Teleport(CEntityInstance* entity, const Vector* position, const QAngle* angles, const Vector* velocity);
void* WeaponVDataFromKey(const char* name);
}  // namespace source2rust::entities
