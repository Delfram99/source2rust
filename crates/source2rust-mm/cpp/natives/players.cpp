#include "players.hpp"
#include "engine.hpp"

#include "../plugin.hpp"
#include "../core/players.hpp"
#include "../core/voice.hpp"
#include "../core/utils/virtual.hpp"
#include "../core/sdk/schema_access.hpp"
#include "../core/sdk/vscript.hpp"
#include "entity2/entityinstance.h"
#include "entity2/entitysystem.h"
#include "interfaces/interfaces.h"
#include "inetchannelinfo.h"
#include "mathlib/vector.h"
#include <cmath>
#include <limits>

namespace source2rust
{
namespace
{
CEntityInstance* Controller(int32_t slot)
{
    auto* system = GameEntitySystem();
    if (!system || slot >= GetMaxClients())
        return nullptr;

    return system->GetPlayerController(CPlayerSlot(slot));
}

CEntityInstance* Controller(const RSSchemaObject* object)
{
    return static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, "CCSPlayerController"));
}

int ConnectedSlot(const RSSchemaObject* object)
{
    auto* controller = Controller(object);
    if (!controller)
        return -1;
    const int slot = controller->GetEntityIndex().Get() - 1;
    return IsPlayerConnected(slot) ? slot : -1;
}

CEntityInstance* Entity(const RSSchemaObject* object, const char* className)
{
    return static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, className));
}

int32_t Handle(CEntityInstance* entity)
{
    return entity && entity->m_pEntity ? entity->GetRefEHandle().ToInt() : INVALID_EHANDLE_INDEX;
}

INetChannelInfo* NetworkInfo(int32_t slot)
{
    return g_pEngineServer->GetPlayerNetInfo(CPlayerSlot(slot));
}
}  // namespace

bool DisconnectConnection(uint32_t connection, uint32_t reason, const char* detail)
{
    if (!connection || !detail || reason > std::numeric_limits<int>::max() || !ENetworkDisconnectionReason_IsValid(static_cast<int>(reason)))
        return false;
    auto* server = g_pNetworkServerService->GetIGameServer();
    if (!server)
        return false;
    for (auto* client : server->m_Clients)
    {
        if (!client || client->IsFakeClient())
            continue;
        auto* channel = client->GetNetChannel();
        if (channel && channel->GetSteamNetConnection() == connection)
        {
            client->Disconnect(static_cast<ENetworkDisconnectionReason>(reason), detail);
            return true;
        }
    }
    return false;
}

int32_t GetPlayerControllerHandle(int32_t slot) noexcept
{
    return Handle(Controller(slot));
}

int32_t GetPlayerPawnHandle(int32_t slot) noexcept
{
    return Handle(players::Pawn(Controller(slot)));
}

int32_t GetCurrentPawnHandle(int32_t slot) noexcept
{
    return Handle(players::Pawn(Controller(slot), true));
}

bool IsPlayerConnected(int32_t slot) noexcept
{
    return CPlayerSlot(slot).IsValid() && gPlugin.IsClientConnected(slot);
}

bool GetPlayerVoiceFlags(const RSSchemaObject* object, uint8_t* flags) noexcept
{
    const int slot = ConnectedSlot(object);
    if (slot < 0 || !flags)
        return false;
    *flags = voice::GetFlags(slot);
    return true;
}

bool SetPlayerVoiceFlags(const RSSchemaObject* object, uint8_t flags) noexcept
{
    constexpr auto validFlags = VOICE_MUTED | VOICE_ALL | VOICE_LISTEN_ALL | VOICE_TEAM | VOICE_LISTEN_TEAM;
    const int slot = ConnectedSlot(object);
    if (slot < 0 || (flags & ~validFlags))
        return false;
    voice::SetFlags(slot, flags);
    return true;
}

bool GetPlayerListenOverride(const RSSchemaObject* receiver, const RSSchemaObject* sender, uint8_t* value) noexcept
{
    const int receiverSlot = ConnectedSlot(receiver);
    const int senderSlot = ConnectedSlot(sender);
    if (receiverSlot < 0 || senderSlot < 0 || !value)
        return false;
    *value = voice::GetOverride(receiverSlot, senderSlot);
    return true;
}

bool SetPlayerListenOverride(const RSSchemaObject* receiver, const RSSchemaObject* sender, uint8_t value) noexcept
{
    const int receiverSlot = ConnectedSlot(receiver);
    const int senderSlot = ConnectedSlot(sender);
    if (receiverSlot < 0 || senderSlot < 0 || value > LISTEN_HEAR)
        return false;
    voice::SetOverride(receiverSlot, senderSlot, value);
    return true;
}

bool IsPlayerInGame(int32_t slot) noexcept
{
    return CPlayerSlot(slot).IsValid() && gPlugin.IsClientInGame(slot);
}

bool IsPlayerFakeClient(int32_t slot) noexcept
{
    return CPlayerSlot(slot).IsValid() && gPlugin.IsClientFake(slot);
}

bool IsPlayerAuthorized(int32_t slot) noexcept
{
    return IsPlayerConnected(slot) && g_pEngineServer->IsClientFullyAuthenticated(CPlayerSlot(slot));
}

uint64_t GetPlayerSteamId(int32_t slot) noexcept
{
    if (!IsPlayerAuthorized(slot))
        return 0;
    const auto* steamId = g_pEngineServer->GetClientSteamID(CPlayerSlot(slot));
    return steamId ? steamId->ConvertToUint64() : 0;
}

int32_t GetPlayerCount() noexcept
{
    int32_t count = 0;
    for (int slot = 0; slot < ABSOLUTE_PLAYER_LIMIT; ++slot)
        if (gPlugin.IsClientInGame(slot))
            ++count;
    return count;
}

bool KickPlayer(int32_t slot, const char* reason) noexcept
{
    if (!IsPlayerConnected(slot) || !reason)
        return false;
    g_pEngineServer->KickClient(CPlayerSlot(slot), reason, NETWORK_DISCONNECT_KICKED);
    return true;
}

bool BanPlayer(int32_t slot, float duration, bool kick) noexcept
{
    if (!IsPlayerAuthorized(slot) || !std::isfinite(duration) || duration < 0)
        return false;
    g_pEngineServer->BanClient(CPlayerSlot(slot), duration, kick);
    return true;
}

bool BanIdentity(uint64_t steam_id, float duration, bool kick) noexcept
{
    const CSteamID identity(static_cast<uint64>(steam_id));
    if (!identity.IsValid() || !std::isfinite(duration) || duration < 0)
        return false;
    g_pEngineServer->BanClient(identity, duration, kick);
    return true;
}

int32_t GetPlayerUserId(int32_t slot) noexcept
{
    const CPlayerSlot playerSlot(slot);
    if (!playerSlot.IsValid())
        return -1;

    // CPlayerUserId stores the engine's -1 sentinel as an unsigned short.
    const auto userId = g_pEngineServer->GetPlayerUserId(playerSlot);
    return userId == CPlayerUserId(-1) ? -1 : userId.Get();
}

const char* GetPlayerIp(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    return info ? info->GetAddress() : "";
}

const char* GetPlayerLanguage(int32_t slot) noexcept
{
    return gPlugin.ClientLanguage(slot);
}

bool ChangePlayerTeam(const RSSchemaObject* object, int32_t team) noexcept
{
    auto* controller = Controller(object);
    if (!controller || team < 0 || team > 3)
        return false;
    vscript::ChangeTeam(controller, team);
    return true;
}

bool SwitchPlayerTeam(const RSSchemaObject* object, int32_t team) noexcept
{
    auto* controller = Controller(object);
    if (!controller || team < 1 || team > 3)
        return false;
    return players::SwitchTeam(controller, team);
}

bool RespawnPlayer(const RSSchemaObject* object) noexcept
{
    auto* controller = Controller(object);
    return controller && players::Respawn(controller);
}

bool CommitPlayerSuicide(const RSSchemaObject* object, bool explode, bool force) noexcept
{
    auto* controller = Controller(object);
    return controller && players::CommitSuicide(controller, explode, force);
}

bool TeleportPlayer(const RSSchemaObject* object, const float* position, const float* angles, const float* velocity) noexcept
{
    auto* controller = Controller(object);
    if (!controller)
        return false;
    Vector pos, vel;
    QAngle ang;
    if (position)
        pos.Init(position[0], position[1], position[2]);
    if (angles)
        ang.Init(angles[0], angles[1], angles[2]);
    if (velocity)
        vel.Init(velocity[0], velocity[1], velocity[2]);
    return players::Teleport(controller, position ? &pos : nullptr, angles ? &ang : nullptr, velocity ? &vel : nullptr);
}

bool SetPlayerPawn(const RSSchemaObject* object, const RSSchemaObject* pawn_object) noexcept
{
    auto* controller = Controller(object);
    if (!controller)
        return false;
    auto* pawn = pawn_object ? Entity(pawn_object, "CBasePlayerPawn") : nullptr;
    if (pawn_object && !pawn)
        return false;
    players::SetPawn(controller, pawn);
    return true;
}

int32_t FindPlayerPickerEntity(const RSSchemaObject* object) noexcept
{
    auto* controller = Controller(object);
    return controller ? Handle(players::FindPickerEntity(controller)) : INVALID_EHANDLE_INDEX;
}

bool EquipPlayerWeapon(const RSSchemaObject* object, const RSSchemaObject* weaponObject) noexcept
{
    auto* controller = Controller(object);
    auto* weapon = Entity(weaponObject, "CBasePlayerWeapon");
    return controller && weapon && players::EquipWeapon(controller, weapon);
}

bool SnapPlayerViewAngles(const RSSchemaObject* object, const float* angles) noexcept
{
    auto* pawn = Entity(object, "CBasePlayerPawn");
    if (!pawn || !angles)
        return false;
    QAngle value(angles[0], angles[1], angles[2]);
    players::SnapViewAngles(pawn, &value);
    return true;
}

bool DropPlayerWeapon(const RSSchemaObject* object, const RSSchemaObject* weapon_object) noexcept
{
    auto* controller = Controller(object);
    auto* weapon = Entity(weapon_object, "CBasePlayerWeapon");
    return controller && weapon && players::DropWeapon(controller, weapon);
}

bool RemovePlayerWeaponItem(const RSSchemaObject* object, const RSSchemaObject* weapon_object) noexcept
{
    auto* controller = Controller(object);
    auto* weapon = Entity(weapon_object, "CBasePlayerWeapon");
    return controller && weapon && players::RemoveWeaponItem(controller, weapon);
}

bool CanPlayerUseWeapon(const RSSchemaObject* object, const RSSchemaObject* weapon_object) noexcept
{
    auto* controller = Controller(object);
    auto* weapon = Entity(weapon_object, "CBasePlayerWeapon");
    return controller && weapon && players::CanUseWeapon(controller, weapon);
}

bool SelectPlayerWeapon(const RSSchemaObject* object, const RSSchemaObject* weapon_object) noexcept
{
    auto* controller = Controller(object);
    auto* weapon = Entity(weapon_object, "CBasePlayerWeapon");
    return controller && weapon && players::SelectWeapon(controller, weapon);
}

bool SwitchPlayerWeapon(const RSSchemaObject* object, const RSSchemaObject* weapon_object) noexcept
{
    auto* controller = Controller(object);
    auto* weapon = Entity(weapon_object, "CBasePlayerWeapon");
    return controller && weapon && players::SwitchWeapon(controller, weapon);
}

int32_t GivePlayerNamedItem(const RSSchemaObject* object, const char* name) noexcept
{
    auto* controller = Controller(object);
    if (!controller || !name || !*name)
        return INVALID_EHANDLE_INDEX;
    return Handle(players::GiveNamedItem(controller, name));
}

bool RemoveAllPlayerItems(const RSSchemaObject* object, bool remove_suit) noexcept
{
    auto* controller = Controller(object);
    return controller && players::RemoveAllItems(controller, remove_suit);
}

float GetPlayerAvgLatency(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    return info ? info->GetAvgLatency() : 0;
}

float GetPlayerEngineLatency(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    return info ? info->GetEngineLatency() : 0;
}

float GetPlayerAvgLoss(int32_t slot, int32_t flow) noexcept
{
    if (flow != FLOW_OUTGOING && flow != FLOW_INCOMING)
        return 0;
    const auto* info = NetworkInfo(slot);
    return info ? info->GetAvgLoss(flow) : 0;
}

float GetPlayerAvgChoke(int32_t slot, int32_t flow) noexcept
{
    if (flow != FLOW_OUTGOING && flow != FLOW_INCOMING)
        return 0;
    const auto* info = NetworkInfo(slot);
    return info ? info->GetAvgChoke(flow) : 0;
}

float GetPlayerAvgData(int32_t slot, int32_t flow) noexcept
{
    if (flow != FLOW_OUTGOING && flow != FLOW_INCOMING)
        return 0;
    const auto* info = NetworkInfo(slot);
    return info ? info->GetAvgData(flow) : 0;
}

float GetPlayerAvgPackets(int32_t slot, int32_t flow) noexcept
{
    if (flow != FLOW_OUTGOING && flow != FLOW_INCOMING)
        return 0;
    const auto* info = NetworkInfo(slot);
    return info ? info->GetAvgPackets(flow) : 0;
}

float GetPlayerTimeConnected(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    return info ? info->GetTimeConnected() : 0;
}

int32_t GetPlayerDataRate(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    return info ? info->GetDataRate() : 0;
}

bool IsPlayerTimingOut(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    return info ? info->IsTimingOut() : false;
}

uint64_t GetPlayerTotalData(int32_t slot, int32_t flow) noexcept
{
    if (flow != FLOW_OUTGOING && flow != FLOW_INCOMING)
        return 0;
    auto* info = NetworkInfo(slot);
    return info ? info->GetTotalData(flow) : 0;
}

int32_t GetPlayerTotalPackets(int32_t slot, int32_t flow) noexcept
{
    if (flow != FLOW_OUTGOING && flow != FLOW_INCOMING)
        return 0;
    const auto* info = NetworkInfo(slot);
    return info ? info->GetTotalPackets(flow) : 0;
}

int32_t GetPlayerSequenceNr(int32_t slot, int32_t flow) noexcept
{
    if (flow != FLOW_OUTGOING && flow != FLOW_INCOMING)
        return 0;
    const auto* info = NetworkInfo(slot);
    return info ? info->GetSequenceNr(flow) : 0;
}

float GetPlayerTimeSinceLastReceived(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    return info ? info->GetTimeSinceLastReceived() : 0;
}

float GetPlayerRemoteFrametime(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    if (!info)
        return 0;
    float frameTime = 0, deviation = 0, unfilteredFrameTime = 0;
    info->GetRemoteFramerate(&frameTime, &deviation, &unfilteredFrameTime);
    return frameTime;
}

float GetPlayerRemoteFrametimeStddev(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    if (!info)
        return 0;
    float frameTime = 0, deviation = 0, unfilteredFrameTime = 0;
    info->GetRemoteFramerate(&frameTime, &deviation, &unfilteredFrameTime);
    return deviation;
}

float GetPlayerRemoteUnfilteredFrametime(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    if (!info)
        return 0;
    float frameTime = 0, deviation = 0, unfilteredFrameTime = 0;
    info->GetRemoteFramerate(&frameTime, &deviation, &unfilteredFrameTime);
    return unfilteredFrameTime;
}

float GetPlayerTimeoutSeconds(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    return info ? info->GetTimeoutSeconds() : 0;
}

float GetPlayerTimeUntilTimeout(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    return info ? info->GetTimeUntilTimeout() : 0;
}

bool IsPlayerLoopback(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    return info ? info->IsLoopback() : false;
}

bool IsPlayerLocalHost(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    return info ? info->IsLocalHost() : false;
}

bool IsPlayerPlayback(int32_t slot) noexcept
{
    const auto* info = NetworkInfo(slot);
    return info ? info->IsPlayback() : false;
}

}  // namespace source2rust
