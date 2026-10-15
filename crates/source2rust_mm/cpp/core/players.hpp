#pragma once

#include <cstddef>
#include <cstdint>

class CEntityInstance;
class Vector;
class QAngle;

namespace source2rust::players
{
bool Initialize(char* error, std::size_t maxlen);
CEntityInstance* Pawn(CEntityInstance* controller, bool current = false);
bool SwitchTeam(CEntityInstance* controller, int team);
void SetPawn(CEntityInstance* controller, CEntityInstance* pawn);
bool Respawn(CEntityInstance* controller);
bool CommitSuicide(CEntityInstance* controller, bool explode, bool force);
bool Teleport(CEntityInstance* controller, const Vector* position, const QAngle* angles, const Vector* velocity);
bool DropWeapon(CEntityInstance* controller, CEntityInstance* weapon);
bool RemoveWeaponItem(CEntityInstance* controller, CEntityInstance* weapon);
bool CanUseWeapon(CEntityInstance* controller, CEntityInstance* weapon);
bool SelectWeapon(CEntityInstance* controller, CEntityInstance* weapon);
bool SwitchWeapon(CEntityInstance* controller, CEntityInstance* weapon);
CEntityInstance* GiveNamedItem(CEntityInstance* controller, const char* name);
bool RemoveAllItems(CEntityInstance* controller, bool removeSuit);
CEntityInstance* FindPickerEntity(CEntityInstance* controller);
bool EquipWeapon(CEntityInstance* controller, CEntityInstance* weapon);
void SnapViewAngles(CEntityInstance* pawn, QAngle* angles);
}  // namespace source2rust::players
