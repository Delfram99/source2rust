#pragma once

#include <cstddef>
#include "mathlib/vector.h"

class CEntityInstance;
class CEntityKeyValues;
class CGameEntitySystem;
struct S2RDamageParams;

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
void* GetTakeDamageAddress();
void TakeDamage(CEntityInstance* entity, CEntityInstance* inflictor, CEntityInstance* attacker, CEntityInstance* ability,
                const S2RDamageParams& params);
void AcceptInput(CEntityInstance* entity, const char* input, CEntityInstance* activator, CEntityInstance* caller, const char* value);
void QueueInput(CGameEntitySystem* system, CEntityInstance* entity, const char* input, CEntityInstance* activator, CEntityInstance* caller,
                const char* value, float delay);
void SetOwner(CEntityInstance* entity, CEntityInstance* owner);
void SetGroundEntity(CEntityInstance* entity, CEntityInstance* ground);
bool PassesTriggerFilters(CEntityInstance* trigger, CEntityInstance* other);
void Use(CEntityInstance* entity, CEntityInstance* activator, CEntityInstance* caller, const char* value, int outputId);
void StartTouch(CEntityInstance* entity, CEntityInstance* other);
void Touch(CEntityInstance* entity, CEntityInstance* other);
void EndTouch(CEntityInstance* entity, CEntityInstance* other);
bool SetMoveType(CEntityInstance* entity, int moveType);
void Teleport(CEntityInstance* entity, const Vector* position, const QAngle* angles, const Vector* velocity);
void* WeaponVDataFromKey(const char* name);
}  // namespace source2rust::entities
