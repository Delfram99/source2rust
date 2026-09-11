#include "transmit.hpp"

#include "../core/sdk/check_transmit_info.hpp"
#include "entity2/entitysystem.h"
#include "interfaces/interfaces.h"

namespace source2rust
{
namespace
{

using TransmitBits = CBitVec<MAX_EDICTS>;
using TransmitMember = TransmitBits* CCheckTransmitInfoExtended::*;

TransmitBits* GetTransmitBits(uint64_t infoHandle, int32_t entityHandle, TransmitMember member, int& index)
{
    auto* info = reinterpret_cast<CCheckTransmitInfoExtended*>(infoHandle);
    if (!info || !(info->*member))
        return nullptr;

    const CEntityHandle handle(static_cast<uint32_t>(entityHandle));
    index = handle.GetEntryIndex();
    if (index < 0 || index >= MAX_EDICTS || !g_pGameResourceServiceServer)
        return nullptr;

    auto* system = GameEntitySystem();
    if (!system || !system->GetEntityIdentity(handle))
        return nullptr;

    return info->*member;
}

}  // namespace

void TransmitSetEntity(uint64_t infoHandle, int32_t entityHandle) noexcept
{
    int index;
    if (auto* bits = GetTransmitBits(infoHandle, entityHandle, &CCheckTransmitInfoExtended::m_pTransmitEntity, index))
        bits->Set(index);
}

void TransmitClearEntity(uint64_t infoHandle, int32_t entityHandle) noexcept
{
    int index;
    if (auto* bits = GetTransmitBits(infoHandle, entityHandle, &CCheckTransmitInfoExtended::m_pTransmitEntity, index))
        bits->Clear(index);
}

bool TransmitIsEntitySet(uint64_t infoHandle, int32_t entityHandle) noexcept
{
    int index;
    auto* bits = GetTransmitBits(infoHandle, entityHandle, &CCheckTransmitInfoExtended::m_pTransmitEntity, index);
    return bits && bits->IsBitSet(index);
}

void TransmitSetNonPlayers(uint64_t infoHandle, int32_t entityHandle) noexcept
{
    int index;
    if (auto* bits = GetTransmitBits(infoHandle, entityHandle, &CCheckTransmitInfoExtended::m_pTransmitNonPlayers, index))
        bits->Set(index);
}

void TransmitClearNonPlayers(uint64_t infoHandle, int32_t entityHandle) noexcept
{
    int index;
    if (auto* bits = GetTransmitBits(infoHandle, entityHandle, &CCheckTransmitInfoExtended::m_pTransmitNonPlayers, index))
        bits->Clear(index);
}

bool TransmitIsNonPlayersSet(uint64_t infoHandle, int32_t entityHandle) noexcept
{
    int index;
    auto* bits = GetTransmitBits(infoHandle, entityHandle, &CCheckTransmitInfoExtended::m_pTransmitNonPlayers, index);
    return bits && bits->IsBitSet(index);
}

void TransmitSetOutOfPVS(uint64_t infoHandle, int32_t entityHandle) noexcept
{
    int index;
    if (auto* bits = GetTransmitBits(infoHandle, entityHandle, &CCheckTransmitInfoExtended::m_pTransmitOutOfPVS, index))
        bits->Set(index);
}

void TransmitClearOutOfPVS(uint64_t infoHandle, int32_t entityHandle) noexcept
{
    int index;
    if (auto* bits = GetTransmitBits(infoHandle, entityHandle, &CCheckTransmitInfoExtended::m_pTransmitOutOfPVS, index))
        bits->Clear(index);
}

bool TransmitIsOutOfPVSSet(uint64_t infoHandle, int32_t entityHandle) noexcept
{
    int index;
    auto* bits = GetTransmitBits(infoHandle, entityHandle, &CCheckTransmitInfoExtended::m_pTransmitOutOfPVS, index);
    return bits && bits->IsBitSet(index);
}

void TransmitSetHLTV(uint64_t infoHandle, int32_t entityHandle) noexcept
{
    int index;
    if (auto* bits = GetTransmitBits(infoHandle, entityHandle, &CCheckTransmitInfoExtended::m_pTransmitAlways, index))
        bits->Set(index);
}

void TransmitClearHLTV(uint64_t infoHandle, int32_t entityHandle) noexcept
{
    int index;
    if (auto* bits = GetTransmitBits(infoHandle, entityHandle, &CCheckTransmitInfoExtended::m_pTransmitAlways, index))
        bits->Clear(index);
}

bool TransmitIsHLTVSet(uint64_t infoHandle, int32_t entityHandle) noexcept
{
    int index;
    auto* bits = GetTransmitBits(infoHandle, entityHandle, &CCheckTransmitInfoExtended::m_pTransmitAlways, index);
    return bits && bits->IsBitSet(index);
}

int32_t TransmitGetPlayerSlot(uint64_t infoHandle) noexcept
{
    const auto* info = reinterpret_cast<const CCheckTransmitInfoExtended*>(infoHandle);
    return info ? info->m_nPlayerSlot.Get() : -1;
}

bool TransmitIsFullUpdate(uint64_t infoHandle) noexcept
{
    const auto* info = reinterpret_cast<const CCheckTransmitInfoExtended*>(infoHandle);
    return info && info->m_bFullUpdate;
}

}  // namespace source2rust
