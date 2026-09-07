#pragma once

#include "entity2/entitysystem.h"

namespace source2rust
{

class CEntityListener : public IEntityListener
{
    void OnEntityCreated(CEntityInstance* pEntity) override;
    void OnEntitySpawned(CEntityInstance* pEntity) override;
    void OnEntityDeleted(CEntityInstance* pEntity) override;
};

}  // namespace source2rust
