#include "players.hpp"

#include "../core/sdk/schema_access.hpp"
#include "../core/sdk/vscript.hpp"
#include "entity2/entityinstance.h"
#include "entity2/entitysystem.h"
#include "interfaces/interfaces.h"

namespace source2rust
{

int32_t GetPlayerControllerHandle(int32_t slot) noexcept
{
    if (slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT || !g_pGameResourceServiceServer)
        return INVALID_EHANDLE_INDEX;

    auto* system = GameEntitySystem();
    if (!system)
        return INVALID_EHANDLE_INDEX;

    auto* entity = system->GetEntityInstance(CEntityIndex(slot + 1));
    if (!entity || !entity->m_pEntity)
        return INVALID_EHANDLE_INDEX;

    return entity->GetRefEHandle().ToInt();
}

bool ChangePlayerTeam(const S2RSchemaObject* object, int32_t team) noexcept
{
    auto* player = static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, "CCSPlayerController"));
    if (!player)
        return false;

    vscript::ChangeTeam(player, team);
    return true;
}

}  // namespace source2rust
