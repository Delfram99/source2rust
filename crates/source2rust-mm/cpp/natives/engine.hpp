#pragma once
#include "rust_abi.hpp"

namespace source2rust
{
const RSNativeEngineApi* NativeEngineApi() noexcept;
const char* GetCurrentMap();
uint64_t CurrentMapWorkshopId();
bool ReloadCurrentMap();
bool IsMapValid(const char* map);
float GetGameTime();
int32_t GetGameTickCount();
float GetGameFrameTime();
int32_t GetMaxClients();
double GetEngineTime();
const char* GetGameDirectory();
bool IsServerPaused();
bool PrecacheResource(const char* resource);
void ClearPluginResources(uintptr_t owner);
bool IsResourcePrecached(const char* resource);
void ServerCommand(const char* command);
int32_t GetGameRulesProxy();
int32_t GetGameRules();
int32_t GetGameTeamManager(int32_t team);
bool GetGameTeamScore(int32_t team, int32_t* score);
bool GetGamePlayerCount(int32_t team, int32_t* count);
bool GetGameTotalRoundsPlayed(int32_t* rounds);
bool TerminateRound(float delay, int32_t reason);
bool EmitSound(const RSSchemaObject* object, const char* soundName, int32_t pitch, float volume, float delay);
bool DispatchParticle(const RSSchemaObject* object, const char* name, int32_t attachment, int8_t attachmentPoint, const char* attachmentName, uint64_t recipients);
bool StopSound(const RSSchemaObject* object, const char* soundName);
bool EmitSoundToClient(int32_t slot, const char* soundName, float volume, int32_t flags, int32_t pitch, float x, float y, float z, float soundTime);
const char* GetPublicAddress(bool onlyBase);
const char* GetLocalAddress(bool onlyBase);
void* QueryInterface(const char* moduleName, const char* interfaceName);
RSCreateInterfaceFn GetInterfaceFactory(const char* moduleName, bool synthetic);
void* MatchInterface(RSCreateInterfaceFn factory, const char* name, int32_t minimum);
double GetTickInterval();
bool IsDedicatedServer();
const char* GetServerLanguage();
bool GetFollowCS2Guidelines();
}  // namespace source2rust
