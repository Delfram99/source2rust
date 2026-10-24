#pragma once

#include "rust_abi.hpp"

namespace source2rust::typed_hooks
{
void Initialize(S2RTypedHookApi& api);
void Collect();
bool Dispatching();
void Shutdown();
void EntityDeleted(int32_t handle);
void MapEnd();
void MapStart();
}  // namespace source2rust::typed_hooks
