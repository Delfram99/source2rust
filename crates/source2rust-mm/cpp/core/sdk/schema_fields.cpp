#include "schema_fields.hpp"

#include "../logger.hpp"
#include "schemasystem/schemasystem.h"

#include <bit>
#include <string>

namespace source2rust::schema_access
{

CoreFields fields;

bool InvalidField(const char* owner, const char* name)
{
    logger::Write(LOG_WARN, (std::string("Missing or incompatible schema field ") + owner + "::" + name + ". Dependent operations disabled.").c_str());
    return false;
}

CSchemaType* ResolveField(const char* owner, const char* name, int& offset, int& size)
{
    SchemaKey key{};
    if (!detail::LookupField(owner, name, key) || !key.field || !key.owner || !key.owner->m_pName)
        return nullptr;
    if (std::strcmp(key.owner->m_pName, owner) != 0 || !schema::CanAccessField(key))
        return nullptr;

    auto* type = key.field->m_pType;
    uint8 alignment = 0;
    if (!type || !type->GetSizeAndAlignment(size, alignment) || size <= 0)
        return nullptr;
    if (key.offset < 0 || key.owner->m_nSizeOf < size || key.offset > key.owner->m_nSizeOf - size)
        return nullptr;

    // Some declared classes have no usable Schema alignment. BoundField also
    // checks the alignment of the actual C++ access, independently of this hint.
    if (std::has_single_bit(alignment) && key.offset % alignment != 0)
        return nullptr;

    offset = key.offset;
    return type;
}

const SchemaClassInfoData_t* ResolveEmbedded(const char* owner, const char* name, const char* expected, int& offset)
{
    int size;
    auto* type = ResolveField(owner, name, offset, size);
    auto* declared = type ? type->ReinterpretAs<CSchemaType_DeclaredClass>() : nullptr;
    const auto* info = declared ? declared->m_pClassInfo : nullptr;
    if (!info || !info->m_pName || std::strcmp(info->m_pName, expected) != 0 || size != info->m_nSizeOf)
        return nullptr;

    return info;
}

void CoreFields::Bind()
{
    // Keep each binding independent so a schema change only disables its consumers.
    playerPawn.Bind("CCSPlayerController", "m_hPlayerPawn", "CCSPlayerPawn");
    currentPawn.Bind("CBasePlayerController", "m_hPawn", "CBasePlayerPawn");
    lifeState.Bind("CBaseEntity", "m_lifeState", "uint8");
    team.Bind("CBaseEntity", "m_iTeamNum", "uint8");
    moveCollide.Bind("CBaseEntity", "m_MoveCollide", "MoveCollide_t");

    movementServices.Bind("CBasePlayerPawn", "m_pMovementServices", "CPlayer_MovementServices");
    buttonStates.BindNested("CPlayer_MovementServices", "m_nButtons", "CInButtonState", "m_pButtonStates", "uint64");

    weaponServices.Bind("CBasePlayerPawn", "m_pWeaponServices", "CPlayer_WeaponServices");
    itemServices.Bind("CBasePlayerPawn", "m_pItemServices", "CPlayer_ItemServices");
    activeWeapon.Bind("CPlayer_WeaponServices", "m_hActiveWeapon", "CBasePlayerWeapon");
    pawnChain.Bind("CPlayerPawnComponent", "__m_pChainEntity", "CNetworkVarChainer");
    itemDefinition.Bind("CEconItemView", "m_iItemDefinitionIndex", "uint16");

    owner.Bind("CBaseEntity", "m_hOwnerEntity", "CBaseEntity");
    collision.Bind("CBaseEntity", "m_pCollision", "CCollisionProperty");
    hierarchy.BindNested("CCollisionProperty", "m_collisionAttribute", "VPhysicsCollisionAttribute_t", "m_nHierarchyId", "uint16");
}

}  // namespace source2rust::schema_access
