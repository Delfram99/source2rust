#pragma once

#include "rust_abi.hpp"
#include <cstddef>

class CEntityInstance;
class IEntityResourceManifest;

namespace source2rust::engine
{
bool Initialize(char* error, std::size_t maxlen);
void* GetTerminateRoundAddress();
void Shutdown();
void OnMapEnd();
IEntityResourceManifest* SetResourceManifest(IEntityResourceManifest* manifest);
void PrecacheRegisteredResources(IEntityResourceManifest* manifest);
bool PrecacheResource(const char* resource, uintptr_t owner);
void ClearPluginResources(uintptr_t owner);
bool IsResourcePrecached(const char* resource);
void AddManifestResource(IEntityResourceManifest* manifest, const char* resource);
int32_t GameRulesProxy();
S2RSchemaObject GameRulesObject();
int32_t TeamManager(int32_t team);
bool TerminateRound(float delay, int32_t reason);
void DispatchParticle(CEntityInstance* entity, const char* name, int attachment, int8_t attachmentPoint, const char* attachmentName, uint64_t recipients);
bool EmitSoundToClient(int32_t slot, const char* name, float volume, int32_t flags, int32_t pitch, float x, float y, float z, float time);
}  // namespace source2rust::engine
