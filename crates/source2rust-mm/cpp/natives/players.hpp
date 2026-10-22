#pragma once

#include "rust_abi.hpp"

namespace source2rust
{

int32_t GetPlayerControllerHandle(int32_t slot) noexcept;
int32_t GetPlayerPawnHandle(int32_t slot) noexcept;
int32_t GetCurrentPawnHandle(int32_t slot) noexcept;
bool IsPlayerConnected(int32_t slot) noexcept;
bool IsPlayerFakeClient(int32_t slot) noexcept;
bool IsPlayerAuthorized(int32_t slot) noexcept;
uint64_t GetPlayerSteamId(int32_t slot) noexcept;
int32_t GetPlayerCount() noexcept;
bool KickPlayer(int32_t slot, const char* reason) noexcept;
bool SwitchPlayerTeam(const S2RSchemaObject* object, int32_t team) noexcept;
bool ChangePlayerTeam(const S2RSchemaObject* object, int32_t team) noexcept;
bool RespawnPlayer(const S2RSchemaObject* object) noexcept;
bool CommitPlayerSuicide(const S2RSchemaObject* object, bool explode, bool force) noexcept;
bool TeleportPlayer(const S2RSchemaObject* object, const float* position, const float* angles, const float* velocity) noexcept;
bool SetPlayerPawn(const S2RSchemaObject* object, const S2RSchemaObject* pawn) noexcept;
int32_t FindPlayerPickerEntity(const S2RSchemaObject* object) noexcept;
bool EquipPlayerWeapon(const S2RSchemaObject* object, const S2RSchemaObject* weaponObject) noexcept;
bool SnapPlayerViewAngles(const S2RSchemaObject* object, const float* angles) noexcept;
bool DropPlayerWeapon(const S2RSchemaObject* object, const S2RSchemaObject* weapon) noexcept;
bool RemovePlayerWeaponItem(const S2RSchemaObject* object, const S2RSchemaObject* weapon) noexcept;
bool CanPlayerUseWeapon(const S2RSchemaObject* object, const S2RSchemaObject* weapon) noexcept;
bool SelectPlayerWeapon(const S2RSchemaObject* object, const S2RSchemaObject* weapon) noexcept;
bool SwitchPlayerWeapon(const S2RSchemaObject* object, const S2RSchemaObject* weapon) noexcept;
int32_t GivePlayerNamedItem(const S2RSchemaObject* object, const char* name) noexcept;
bool RemoveAllPlayerItems(const S2RSchemaObject* object, bool remove_suit) noexcept;
const char* GetPlayerIp(int32_t slot) noexcept;
bool IsPlayerInGame(int32_t slot) noexcept;
bool BanPlayer(int32_t slot, float duration, bool kick) noexcept;
bool BanIdentity(uint64_t steam_id, float duration, bool kick) noexcept;
int32_t GetPlayerUserId(int32_t slot) noexcept;
const char* GetPlayerLanguage(int32_t slot) noexcept;
float GetPlayerAvgLatency(int32_t slot) noexcept;
float GetPlayerEngineLatency(int32_t slot) noexcept;
float GetPlayerAvgLoss(int32_t slot, int32_t flow) noexcept;
float GetPlayerAvgChoke(int32_t slot, int32_t flow) noexcept;
float GetPlayerAvgData(int32_t slot, int32_t flow) noexcept;
float GetPlayerAvgPackets(int32_t slot, int32_t flow) noexcept;
float GetPlayerTimeConnected(int32_t slot) noexcept;
int32_t GetPlayerDataRate(int32_t slot) noexcept;
bool IsPlayerTimingOut(int32_t slot) noexcept;
uint64_t GetPlayerTotalData(int32_t slot, int32_t flow) noexcept;
int32_t GetPlayerTotalPackets(int32_t slot, int32_t flow) noexcept;
int32_t GetPlayerSequenceNr(int32_t slot, int32_t flow) noexcept;
float GetPlayerTimeSinceLastReceived(int32_t slot) noexcept;
float GetPlayerRemoteFrametime(int32_t slot) noexcept;
float GetPlayerRemoteFrametimeStddev(int32_t slot) noexcept;
float GetPlayerRemoteUnfilteredFrametime(int32_t slot) noexcept;
float GetPlayerTimeoutSeconds(int32_t slot) noexcept;
float GetPlayerTimeUntilTimeout(int32_t slot) noexcept;
bool IsPlayerLoopback(int32_t slot) noexcept;
bool IsPlayerLocalHost(int32_t slot) noexcept;
bool IsPlayerPlayback(int32_t slot) noexcept;

bool GetPlayerVoiceFlags(const S2RSchemaObject* object, uint8_t* flags) noexcept;
bool SetPlayerVoiceFlags(const S2RSchemaObject* object, uint8_t flags) noexcept;
bool GetPlayerListenOverride(const S2RSchemaObject* receiver, const S2RSchemaObject* sender, uint8_t* value) noexcept;
bool SetPlayerListenOverride(const S2RSchemaObject* receiver, const S2RSchemaObject* sender, uint8_t value) noexcept;

}  // namespace source2rust
