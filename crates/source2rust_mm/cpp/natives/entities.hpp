#pragma once

#include "rust_abi.hpp"

namespace source2rust
{

bool SetEntityModel(const S2RSchemaObject* object, const char* model) noexcept;
bool SetEntityGravity(const S2RSchemaObject* object, float scale) noexcept;
bool SetEntityName(const S2RSchemaObject* object, const char* name) noexcept;
bool EmitEntitySoundParams(const S2RSchemaObject* object, const char* sound, int32_t pitch, float volume, float delay) noexcept;
bool IsEntityPlayerPawn(const S2RSchemaObject* object, uint8_t* outValue) noexcept;
bool IsEntityPlayerController(const S2RSchemaObject* object, uint8_t* outValue) noexcept;
bool SetEntityCollisionGroup(const S2RSchemaObject* object, uint8_t group) noexcept;
bool EntityCollisionRulesChanged(const S2RSchemaObject* object) noexcept;

}  // namespace source2rust
