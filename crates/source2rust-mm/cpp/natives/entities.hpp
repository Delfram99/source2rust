#pragma once

#include "rust_abi.hpp"

namespace source2rust
{

bool SetEntityModel(const S2RSchemaObject* object, const char* model) noexcept;
bool SetEntityGravity(const S2RSchemaObject* object, float scale) noexcept;
bool SetEntityName(const S2RSchemaObject* object, const char* name) noexcept;
bool IsEntityPlayerPawn(const S2RSchemaObject* object, uint8_t* outValue) noexcept;
bool IsEntityPlayerController(const S2RSchemaObject* object, uint8_t* outValue) noexcept;
bool SetEntityCollisionGroup(const S2RSchemaObject* object, uint8_t group) noexcept;
bool EntityCollisionRulesChanged(const S2RSchemaObject* object) noexcept;

int32_t EntityIndexToHandle(int32_t entityIndex) noexcept;
int32_t EntityHandleToIndex(int32_t entityHandle) noexcept;
bool IsValidEntity(int32_t entityHandle) noexcept;
int32_t GetEntityHandle(const S2RSchemaObject* object) noexcept;
const char* GetEntityClassname(const S2RSchemaObject* object) noexcept;
const char* GetEntityName(const S2RSchemaObject* object) noexcept;
int32_t FindEntityByClassname(int32_t startHandle, const char* classname) noexcept;
int32_t FindEntityByName(int32_t startHandle, const char* name) noexcept;
int32_t GetFirstActiveEntity() noexcept;
int32_t GetNextActiveEntity(int32_t entityHandle) noexcept;
int32_t CreateEntityByName(const char* classname) noexcept;
int32_t SpawnEntityByClassname(const char* classname, uint64_t keyValues) noexcept;
bool DispatchEntitySpawn(const S2RSchemaObject* object, uint64_t keyValues) noexcept;
bool RemoveEntity(const S2RSchemaObject* object) noexcept;
bool AcceptEntityInput(const S2RSchemaObject* object, const char* inputName, const S2RSchemaObject* activatorObject, const S2RSchemaObject* callerObject,
                       const char* value) noexcept;
bool QueueEntityInput(const S2RSchemaObject* object, const char* inputName, const S2RSchemaObject* activatorObject, const S2RSchemaObject* callerObject, const char* value,
                      float delay) noexcept;
bool SetEntityOwner(const S2RSchemaObject* object, const S2RSchemaObject* ownerObject) noexcept;
bool TakeEntityDamage(const S2RSchemaObject* object, const S2RSchemaObject* inflictorObject, const S2RSchemaObject* attackerObject, const S2RSchemaObject* abilityObject,
                      const S2RDamageParams* params) noexcept;
bool SetGroundEntity(const S2RSchemaObject* object, const S2RSchemaObject* groundObject) noexcept;
bool EntityPassesTriggerFilters(const S2RSchemaObject* object, const S2RSchemaObject* otherObject, uint8_t* outValue) noexcept;
bool UseEntity(const S2RSchemaObject* object, const S2RSchemaObject* activatorObject, const S2RSchemaObject* callerObject, const char* value, int32_t outputId) noexcept;
bool StartTouchEntity(const S2RSchemaObject* object, const S2RSchemaObject* otherObject) noexcept;
bool TouchEntity(const S2RSchemaObject* object, const S2RSchemaObject* otherObject) noexcept;
bool EndTouchEntity(const S2RSchemaObject* object, const S2RSchemaObject* otherObject) noexcept;
bool SetEntityMoveType(const S2RSchemaObject* object, int32_t moveType) noexcept;
bool TeleportEntity(const S2RSchemaObject* object, const float* position, const float* angles, const float* velocity) noexcept;
bool IsEntityWeapon(const S2RSchemaObject* object, uint8_t* outValue) noexcept;
bool EntityClassnameMatches(const S2RSchemaObject* object, const char* name, uint8_t* outValue) noexcept;
void* GetEntityRawPointer(const S2RSchemaObject* object) noexcept;
void* GetWeaponVDataFromKey(const char* name) noexcept;
void* GetWeaponVData(const S2RSchemaObject* object) noexcept;
bool GetWeaponType(const S2RSchemaObject* object, int32_t* outValue) noexcept;
bool GetWeaponCategory(const S2RSchemaObject* object, int32_t* outValue) noexcept;
bool GetWeaponGearSlot(const S2RSchemaObject* object, int32_t* outValue) noexcept;

}  // namespace source2rust
