#pragma once

#include <cstdint>

namespace source2rust
{

void TransmitSetEntity(uint64_t infoHandle, int32_t entityHandle) noexcept;
void TransmitClearEntity(uint64_t infoHandle, int32_t entityHandle) noexcept;
bool TransmitIsEntitySet(uint64_t infoHandle, int32_t entityHandle) noexcept;
void TransmitSetNonPlayers(uint64_t infoHandle, int32_t entityHandle) noexcept;
void TransmitClearNonPlayers(uint64_t infoHandle, int32_t entityHandle) noexcept;
bool TransmitIsNonPlayersSet(uint64_t infoHandle, int32_t entityHandle) noexcept;
void TransmitSetOutOfPVS(uint64_t infoHandle, int32_t entityHandle) noexcept;
void TransmitClearOutOfPVS(uint64_t infoHandle, int32_t entityHandle) noexcept;
bool TransmitIsOutOfPVSSet(uint64_t infoHandle, int32_t entityHandle) noexcept;
void TransmitSetHLTV(uint64_t infoHandle, int32_t entityHandle) noexcept;
void TransmitClearHLTV(uint64_t infoHandle, int32_t entityHandle) noexcept;
bool TransmitIsHLTVSet(uint64_t infoHandle, int32_t entityHandle) noexcept;
int32_t TransmitGetPlayerSlot(uint64_t infoHandle) noexcept;
bool TransmitIsFullUpdate(uint64_t infoHandle) noexcept;

}  // namespace source2rust
