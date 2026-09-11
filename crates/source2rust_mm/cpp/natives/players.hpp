#pragma once

#include "rust_abi.hpp"

namespace source2rust
{

int32_t GetPlayerControllerHandle(int32_t slot) noexcept;
bool ChangePlayerTeam(const S2RSchemaObject* object, int32_t team) noexcept;

}  // namespace source2rust
