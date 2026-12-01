#pragma once

#include "rust_abi.hpp"

namespace source2rust
{

bool SetEntityModel(const RSSchemaObject* object, const char* model) noexcept;
bool SetEntityGravity(const RSSchemaObject* object, float scale) noexcept;
bool SetEntityName(const RSSchemaObject* object, const char* name) noexcept;
bool IsEntityPlayerPawn(const RSSchemaObject* object, uint8_t* outValue) noexcept;
bool IsEntityPlayerController(const RSSchemaObject* object, uint8_t* outValue) noexcept;
bool SetEntityCollisionGroup(const RSSchemaObject* object, uint8_t group) noexcept;
bool EntityCollisionRulesChanged(const RSSchemaObject* object) noexcept;

int32_t EntityIndexToHandle(int32_t entityIndex) noexcept;
int32_t EntityHandleToIndex(int32_t entityHandle) noexcept;
bool IsValidEntity(int32_t entityHandle) noexcept;
int32_t GetEntityHandle(const RSSchemaObject* object) noexcept;
const char* GetEntityClassname(const RSSchemaObject* object) noexcept;
const char* GetEntityName(const RSSchemaObject* object) noexcept;
int32_t FindEntityByClassname(int32_t startHandle, const char* classname) noexcept;
int32_t FindEntityByName(int32_t startHandle, const char* name) noexcept;
int32_t GetFirstActiveEntity() noexcept;
int32_t GetNextActiveEntity(int32_t entityHandle) noexcept;
int32_t CreateEntityByName(const char* classname) noexcept;
int32_t SpawnEntityByClassname(const char* classname, uint64_t keyValues) noexcept;
bool DispatchEntitySpawn(const RSSchemaObject* object, uint64_t keyValues) noexcept;
bool RemoveEntity(const RSSchemaObject* object) noexcept;
bool AcceptEntityInput(const RSSchemaObject* object, const char* inputName, const RSSchemaObject* activatorObject, const RSSchemaObject* callerObject,
                       const char* value) noexcept;
bool QueueEntityInput(const RSSchemaObject* object, const char* inputName, const RSSchemaObject* activatorObject, const RSSchemaObject* callerObject, const char* value,
                      float delay) noexcept;
bool SetEntityOwner(const RSSchemaObject* object, const RSSchemaObject* ownerObject) noexcept;
bool TakeEntityDamage(const RSSchemaObject* object, const RSSchemaObject* inflictorObject, const RSSchemaObject* attackerObject, const RSSchemaObject* abilityObject,
                      const RSDamageParams* params) noexcept;
bool SetGroundEntity(const RSSchemaObject* object, const RSSchemaObject* groundObject) noexcept;
bool EntityPassesTriggerFilters(const RSSchemaObject* object, const RSSchemaObject* otherObject, uint8_t* outValue) noexcept;
bool UseEntity(const RSSchemaObject* object, const RSSchemaObject* activatorObject, const RSSchemaObject* callerObject, const char* value, int32_t outputId) noexcept;
bool StartTouchEntity(const RSSchemaObject* object, const RSSchemaObject* otherObject) noexcept;
bool TouchEntity(const RSSchemaObject* object, const RSSchemaObject* otherObject) noexcept;
bool EndTouchEntity(const RSSchemaObject* object, const RSSchemaObject* otherObject) noexcept;
bool SetEntityMoveType(const RSSchemaObject* object, int32_t moveType) noexcept;
bool TeleportEntity(const RSSchemaObject* object, const float* position, const float* angles, const float* velocity) noexcept;
bool IsEntityWeapon(const RSSchemaObject* object, uint8_t* outValue) noexcept;
bool EntityClassnameMatches(const RSSchemaObject* object, const char* name, uint8_t* outValue) noexcept;
void* GetEntityRawPointer(const RSSchemaObject* object) noexcept;
void* GetWeaponVDataFromKey(const char* name) noexcept;
void* GetWeaponVData(const RSSchemaObject* object) noexcept;
bool GetWeaponType(const RSSchemaObject* object, int32_t* outValue) noexcept;
bool GetWeaponCategory(const RSSchemaObject* object, int32_t* outValue) noexcept;
bool GetWeaponGearSlot(const RSSchemaObject* object, int32_t* outValue) noexcept;

}  // namespace source2rust
