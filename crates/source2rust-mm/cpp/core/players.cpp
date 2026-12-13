#include "players.hpp"

#include "gamedata.hpp"
#include "engine.hpp"
#include "entities.hpp"
#include "sdk/schema_access.hpp"
#include "sdk/schema_fields.hpp"
#include "sdk/vscript.hpp"
#include "utils/utils.hpp"
#include "utils/virtual.hpp"
#include "entity2/entityinstance.h"
#include "entity2/entitysystem.h"

namespace source2rust::players
{
namespace
{
void (*g_SwitchTeam)(CEntityInstance*, int) = nullptr;
void (*g_SetPawn)(CEntityInstance*, CEntityInstance*, bool, bool, bool, bool) = nullptr;
void (*g_EquipWeapon)(void*, CEntityInstance*) = nullptr;
void (*g_SnapViewAngles)(CEntityInstance*, QAngle*) = nullptr;
void (*g_RemoveItem)(CEntityInstance*, CEntityInstance*) = nullptr;

void* WeaponServices(CEntityInstance* controller)
{
    auto* pawn = Pawn(controller);
    const auto& services = schema_access::fields.weaponServices;
    return pawn && services ? services.Read(pawn) : nullptr;
}

void* ItemServices(CEntityInstance* controller)
{
    auto* pawn = Pawn(controller);
    const auto& services = schema_access::fields.itemServices;
    return pawn && services ? services.Read(pawn) : nullptr;
}
}  // namespace

bool Initialize(char* error, std::size_t maxlen)
{
    g_SwitchTeam = reinterpret_cast<decltype(g_SwitchTeam)>(g_GameData.ResolveSignature("CCSPlayerController_SwitchTeam", error, maxlen));
    if (!g_SwitchTeam)
        return false;
    g_SetPawn = reinterpret_cast<decltype(g_SetPawn)>(g_GameData.ResolveSignature("CBasePlayerController_SetPawn", error, maxlen));
    if (!g_SetPawn)
        return false;
    g_RemoveItem = reinterpret_cast<decltype(g_RemoveItem)>(g_GameData.ResolveSignature("CBasePlayerPawn_RemovePlayerItem", error, maxlen));
    if (!g_RemoveItem)
        return false;

    g_EquipWeapon = reinterpret_cast<decltype(g_EquipWeapon)>(g_GameData.ResolveSignature("CCSPlayer_WeaponServices_EquipWeapon", error, maxlen));
    if (!g_EquipWeapon)
        return false;
    g_SnapViewAngles = reinterpret_cast<decltype(g_SnapViewAngles)>(g_GameData.ResolveSignature("CBasePlayerPawn_SnapViewAngles", error, maxlen));
    if (!g_SnapViewAngles)
        return false;

    for (const char* name : {"CGameRules_FindPickerEntity", "CCSPlayerController_Respawn", "CBasePlayerPawn_CommitSuicide", "Teleport", "CCSPlayer_WeaponServices::CanUse",
                             "CCSPlayer_WeaponServices::DropWeapon", "CCSPlayer_WeaponServices::SelectItem", "CCSPlayer_WeaponServices::SwitchWeapon",
                             "CCSPlayer_ItemServices::GiveNamedItem", "CCSPlayer_ItemServices::RemoveAllItems"})
        if (g_GameData.GetOffset(name) < 0)
        {
            utils::SetError(error, maxlen, "Source2Rust gamedata is missing a player operation offset");
            return false;
        }
    return true;
}

CEntityInstance* Pawn(CEntityInstance* controller, bool current)
{
    const auto& field = current ? schema_access::fields.currentPawn : schema_access::fields.playerPawn;
    if (!controller || !field)
        return nullptr;

    return entities::FromHandle(field.Read(controller).ToInt());
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
bool SwitchTeam(CEntityInstance* controller, int team)
{
    if (team == 1)
        vscript::ChangeTeam(controller, team);
    else
        g_SwitchTeam(controller, team);
    return true;
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
void SetPawn(CEntityInstance* controller, CEntityInstance* pawn)
{
    g_SetPawn(controller, pawn, true, false, false, false);
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
bool Respawn(CEntityInstance* controller)
{
    auto* pawn = Pawn(controller);
    if (!pawn)
        return false;
    const auto& lifeState = schema_access::fields.lifeState;
    if (!lifeState)
        return false;
    if (lifeState.Read(pawn) == 0)
        return true;

    SetPawn(controller, pawn);
    static const int offset = g_GameData.GetOffset("CCSPlayerController_Respawn");
    CALL_VIRTUAL(void, offset, controller);
    return true;
}

bool CommitSuicide(CEntityInstance* controller, bool explode, bool force)
{
    auto* pawn = Pawn(controller);
    if (!pawn)
        return false;
    static const int offset = g_GameData.GetOffset("CBasePlayerPawn_CommitSuicide");
    CALL_VIRTUAL(void, offset, pawn, explode, force);
    return true;
}

bool Teleport(CEntityInstance* controller, const Vector* position, const QAngle* angles, const Vector* velocity)
{
    auto* pawn = Pawn(controller, true);
    if (!pawn)
        return false;
    entities::Teleport(pawn, position, angles, velocity);
    return true;
}

bool DropWeapon(CEntityInstance* controller, CEntityInstance* weapon)
{
    auto* services = WeaponServices(controller);
    if (!services)
        return false;
    static const int offset = g_GameData.GetOffset("CCSPlayer_WeaponServices::DropWeapon");
    CALL_VIRTUAL(void, offset, services, weapon, static_cast<const Vector*>(nullptr), static_cast<const Vector*>(nullptr));
    return true;
}

// Adapted from CounterStrikeSharp. GPL-3.0-only; see THIRD_PARTY_NOTICES.md.
bool RemoveWeaponItem(CEntityInstance* controller, CEntityInstance* weapon)
{
    auto* pawn = Pawn(controller);
    if (!pawn)
        return false;
    g_RemoveItem(pawn, weapon);
    return true;
}

bool CanUseWeapon(CEntityInstance* controller, CEntityInstance* weapon)
{
    auto* services = WeaponServices(controller);
    if (!services)
        return false;
    static const int offset = g_GameData.GetOffset("CCSPlayer_WeaponServices::CanUse");
    return CALL_VIRTUAL(bool, offset, services, weapon);
}

bool SelectWeapon(CEntityInstance* controller, CEntityInstance* weapon)
{
    auto* services = WeaponServices(controller);
    if (!services)
        return false;
    static const int offset = g_GameData.GetOffset("CCSPlayer_WeaponServices::SelectItem");
    CALL_VIRTUAL(void, offset, services, weapon, 0);
    return true;
}

bool SwitchWeapon(CEntityInstance* controller, CEntityInstance* weapon)
{
    auto* services = WeaponServices(controller);
    if (!services)
        return false;

    const auto& activeWeapon = schema_access::fields.activeWeapon;
    if (!activeWeapon)
        return false;

    const auto controllerHandle = entities::Handle(controller);
    const auto weaponHandle = weapon->GetRefEHandle();
    static const int offset = g_GameData.GetOffset("CCSPlayer_WeaponServices::SwitchWeapon");
    CALL_VIRTUAL(void, offset, services, weapon, 0);

    // Hooks can replace the pawn or remove entities during the switch.
    const auto* currentServices = WeaponServices(entities::FromHandle(controllerHandle));
    return currentServices && activeWeapon.Read(currentServices) == weaponHandle;
}

CEntityInstance* GiveNamedItem(CEntityInstance* controller, const char* name)
{
    auto* services = ItemServices(controller);
    if (!services)
        return nullptr;
    static const int offset = g_GameData.GetOffset("CCSPlayer_ItemServices::GiveNamedItem");
    return CALL_VIRTUAL(CEntityInstance*, offset, services, name);
}

bool RemoveAllItems(CEntityInstance* controller, bool removeSuit)
{
    auto* services = ItemServices(controller);
    if (!services)
        return false;
    static const int offset = g_GameData.GetOffset("CCSPlayer_ItemServices::RemoveAllItems");
    CALL_VIRTUAL(void, offset, services, removeSuit);
    return true;
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
CEntityInstance* FindPickerEntity(CEntityInstance* controller)
{
    auto object = engine::GameRulesObject();
    auto* rules = schema_access::ResolveObjectPointer(&object, "CCSGameRules");
    if (!rules)
        return nullptr;
    static const int offset = g_GameData.GetOffset("CGameRules_FindPickerEntity");
    return CALL_VIRTUAL(CEntityInstance*, offset, rules, controller, nullptr);
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
bool EquipWeapon(CEntityInstance* controller, CEntityInstance* weapon)
{
    auto* services = WeaponServices(controller);
    if (!services)
        return false;
    g_EquipWeapon(services, weapon);
    return true;
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
void SnapViewAngles(CEntityInstance* pawn, QAngle* angles)
{
    g_SnapViewAngles(pawn, angles);
}
}  // namespace source2rust::players
