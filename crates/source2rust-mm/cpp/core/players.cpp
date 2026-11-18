#include "players.hpp"

#include "gamedata.hpp"
#include "engine.hpp"
#include "entities.hpp"
#include "sdk/schema.hpp"
#include "sdk/schema_access.hpp"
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
    if (!pawn)
        return nullptr;
    static const auto field = schema::GetOffset("CBasePlayerPawn", hash_32_fnv1a_const("CBasePlayerPawn"), "m_pWeaponServices", hash_32_fnv1a_const("m_pWeaponServices"));
    return field.field ? *reinterpret_cast<void**>(reinterpret_cast<char*>(pawn) + field.offset) : nullptr;
}

void* ItemServices(CEntityInstance* controller)
{
    auto* pawn = Pawn(controller);
    if (!pawn)
        return nullptr;
    static const auto field = schema::GetOffset("CBasePlayerPawn", hash_32_fnv1a_const("CBasePlayerPawn"), "m_pItemServices", hash_32_fnv1a_const("m_pItemServices"));
    return field.field ? *reinterpret_cast<void**>(reinterpret_cast<char*>(pawn) + field.offset) : nullptr;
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
    if (!controller)
        return nullptr;
    static const auto playerPawn = schema::GetOffset("CCSPlayerController", hash_32_fnv1a_const("CCSPlayerController"), "m_hPlayerPawn", hash_32_fnv1a_const("m_hPlayerPawn"));
    static const auto currentPawn = schema::GetOffset("CBasePlayerController", hash_32_fnv1a_const("CBasePlayerController"), "m_hPawn", hash_32_fnv1a_const("m_hPawn"));
    const auto& field = current ? currentPawn : playerPawn;
    if (!field.field)
        return nullptr;
    const auto handle = *reinterpret_cast<CEntityHandle*>(reinterpret_cast<char*>(controller) + field.offset);
    return GameEntitySystem()->GetEntityInstance(handle);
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
    static const auto lifeState = schema::GetOffset("CBaseEntity", hash_32_fnv1a_const("CBaseEntity"), "m_lifeState", hash_32_fnv1a_const("m_lifeState"));
    if (!lifeState.field)
        return false;
    if (*reinterpret_cast<uint8_t*>(reinterpret_cast<char*>(pawn) + lifeState.offset) == 0)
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

    static const auto activeWeapon = schema::GetOffset("CPlayer_WeaponServices", hash_32_fnv1a_const("CPlayer_WeaponServices"), "m_hActiveWeapon",
                                                       hash_32_fnv1a_const("m_hActiveWeapon"));
    if (!activeWeapon.field)
        return false;

    const auto controllerHandle = entities::Handle(controller);
    const auto weaponHandle = weapon->GetRefEHandle();
    static const int offset = g_GameData.GetOffset("CCSPlayer_WeaponServices::SwitchWeapon");
    CALL_VIRTUAL(void, offset, services, weapon, 0);

    // Hooks can replace the pawn or remove entities during the switch.
    const auto* currentServices = static_cast<const char*>(WeaponServices(entities::FromHandle(controllerHandle)));
    return currentServices && *reinterpret_cast<const CEntityHandle*>(currentServices + activeWeapon.offset) == weaponHandle;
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
