/**
 * =============================================================================
 * SourceMod SDKTools Extension
 * Copyright (C) 2004-2008 AlliedModders LLC.  All rights reserved.
 * =============================================================================
 *
 * This program is free software; you can redistribute it and/or modify it under
 * the terms of the GNU General Public License, version 3.0, as published by the
 * Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
 * FOR A PARTICULAR PURPOSE.  See the GNU General Public License for more
 * details.
 *
 * You should have received a copy of the GNU General Public License along with
 * this program.  If not, see <http://www.gnu.org/licenses/>.
 *
 * As a special exception, AlliedModders LLC gives you permission to link the
 * code of this program (as well as its derivative works) to "Half-Life 2," the
 * "Source Engine," the "SourcePawn JIT," and any Game MODs that run on software
 * by the Valve Corporation.  You must obey the GNU General Public License in
 * all respects for all other code used.  Additionally, AlliedModders LLC grants
 * this exception to all derivative works.  AlliedModders LLC defines further
 * exceptions, found in LICENSE.txt (as of this writing, version JULY-31-2007),
 * or <http://www.sourcemod.net/license.php>.
 */

// Voice priorities and client cleanup adapted from extensions/sdktools/voice.cpp.
// https://github.com/alliedmodders/sourcemod
#pragma once

#include "rust_abi.hpp"
#include <array>
#include <cstddef>

namespace source2rust::voice
{

// Slots are validated at the native API boundary. All access is on the game thread.
template <std::size_t MaxPlayers>
class State
{
public:
    bool Active() const
    {
        return m_Changes != 0;
    }

    uint8_t Flags(int slot) const
    {
        return m_Flags[slot];
    }

    uint8_t Override(int receiver, int sender) const
    {
        return m_Overrides[receiver][sender];
    }

    void SetFlags(int slot, uint8_t flags)
    {
        Assign(m_Flags[slot], flags);
    }

    void SetOverride(int receiver, int sender, uint8_t value)
    {
        Assign(m_Overrides[receiver][sender], value);
    }

    void SetClientMutes(int receiver, uint32_t mask)
    {
        m_ClientMutes[receiver] = mask;
    }

    template <typename SameTeam>
    bool ShouldListen(int receiver, int sender, bool gameListen, SameTeam sameTeam) const
    {
        if (sender < 32 && (m_ClientMutes[receiver] & (uint32_t{1} << sender)))
            return false;
        if (m_Flags[sender] & VOICE_MUTED)
            return false;
        const auto value = m_Overrides[receiver][sender];
        if (value == LISTEN_MUTE)
            return false;
        if (value == LISTEN_HEAR)
            return true;
        if ((m_Flags[sender] & VOICE_ALL) || (m_Flags[receiver] & VOICE_LISTEN_ALL))
            return true;
        // SourceMod semantics: grant team communication; preserve the game's other routes.
        if (gameListen)
            return true;
        if ((m_Flags[sender] & VOICE_TEAM) || (m_Flags[receiver] & VOICE_LISTEN_TEAM))
            return sameTeam();
        return false;
    }

    void ClearClient(int slot)
    {
        SetFlags(slot, VOICE_NORMAL);
        m_ClientMutes[slot] = 0;
        for (std::size_t other = 0; other < MaxPlayers; ++other)
        {
            Assign(m_Overrides[slot][other], LISTEN_DEFAULT);
            Assign(m_Overrides[other][slot], LISTEN_DEFAULT);
            if (slot < 32)
                m_ClientMutes[other] &= ~(uint32_t{1} << slot);
        }
    }

private:
    void Assign(uint8_t& current, uint8_t value)
    {
        m_Changes -= current != 0;
        m_Changes += value != 0;
        current = value;
    }

    std::array<uint8_t, MaxPlayers> m_Flags{};
    std::array<std::array<uint8_t, MaxPlayers>, MaxPlayers> m_Overrides{};
    std::array<uint32_t, MaxPlayers> m_ClientMutes{};
    std::size_t m_Changes = 0;
};

}  // namespace source2rust::voice
