#include "entity_listener.hpp"

#include "dispatch.hpp"
#include "listeners.hpp"
#include "typed_hooks.hpp"
#include "entity2/entityinstance.h"

namespace source2rust
{

void CEntityListener::OnEntityCreated(CEntityInstance* pEntity)
{
    g_ListenerHooks.AddEntity(pEntity);
    if (!s2r_listener_count(LISTENER_ON_ENTITY_CREATED))
        return;
    S2RDispatchListeners<void (*)(int32_t, const char*)>(LISTENER_ON_ENTITY_CREATED, pEntity->GetRefEHandle().ToInt(),
                                                         pEntity->GetClassname());
}

void CEntityListener::OnEntitySpawned(CEntityInstance* pEntity)
{
    g_ListenerHooks.AddEntity(pEntity);
    if (!s2r_listener_count(LISTENER_ON_ENTITY_SPAWNED))
        return;
    S2RDispatchListeners<void (*)(int32_t, const char*)>(LISTENER_ON_ENTITY_SPAWNED, pEntity->GetRefEHandle().ToInt(),
                                                         pEntity->GetClassname());
}

void CEntityListener::OnEntityDeleted(CEntityInstance* pEntity)
{
    typed_hooks::EntityDeleted(pEntity->GetRefEHandle().ToInt());
    if (!s2r_listener_count(LISTENER_ON_ENTITY_DELETED))
        return;
    S2RDispatchListeners<void (*)(int32_t, const char*)>(LISTENER_ON_ENTITY_DELETED, pEntity->GetRefEHandle().ToInt(),
                                                         pEntity->GetClassname());
}

void CEntityListener::OnEntityParentChanged(CEntityInstance* pEntity, CEntityInstance* pNewParent)
{
    if (!s2r_listener_count(LISTENER_ON_ENTITY_PARENT_CHANGED))
        return;

    S2RDispatchListeners<void (*)(int32_t, int32_t)>(LISTENER_ON_ENTITY_PARENT_CHANGED, pEntity->GetRefEHandle().ToInt(),
                                                     pNewParent ? pNewParent->GetRefEHandle().ToInt() : INVALID_EHANDLE_INDEX);
}

}  // namespace source2rust
