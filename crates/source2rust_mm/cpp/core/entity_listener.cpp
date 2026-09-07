#include "entity_listener.hpp"

#include "dispatch.hpp"
#include "entity2/entityinstance.h"

namespace source2rust
{

void CEntityListener::OnEntityCreated(CEntityInstance* pEntity)
{
    S2RDispatchListeners<void (*)(int32_t, const char*)>(LISTENER_ON_ENTITY_CREATED, pEntity->GetRefEHandle().ToInt(),
                                                         pEntity->GetClassname());
}

void CEntityListener::OnEntitySpawned(CEntityInstance* pEntity)
{
    S2RDispatchListeners<void (*)(int32_t, const char*)>(LISTENER_ON_ENTITY_SPAWNED, pEntity->GetRefEHandle().ToInt(),
                                                         pEntity->GetClassname());
}

void CEntityListener::OnEntityDeleted(CEntityInstance* pEntity)
{
    S2RDispatchListeners<void (*)(int32_t, const char*)>(LISTENER_ON_ENTITY_DELETED, pEntity->GetRefEHandle().ToInt(),
                                                         pEntity->GetClassname());
}

}  // namespace source2rust
