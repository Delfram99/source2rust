#include "players.hpp"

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

}  // namespace source2rust
