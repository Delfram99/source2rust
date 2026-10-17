/*
 *  This file is part of CounterStrikeSharp.
 *  CounterStrikeSharp is free software: you can redistribute it and/or modify
 *  it under the terms of the GNU General Public License as published by
 *  the Free Software Foundation, either version 3 of the License, or
 *  (at your option) any later version.
 *
 *  CounterStrikeSharp is distributed in the hope that it will be useful,
 *  but WITHOUT ANY WARRANTY; without even the implied warranty of
 *  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 *  GNU General Public License for more details.
 *
 *  You should have received a copy of the GNU General Public License
 *  along with CounterStrikeSharp.  If not, see <https://www.gnu.org/licenses/>. *
 */

// SetClientListening hook and vban handling adapted from CounterStrikeSharp.
// https://github.com/roflmuffin/CounterStrikeSharp/blob/main/src/core/managers/voice_manager.cpp
#include "voice.hpp"

#include "voice_state.hpp"
#include "../plugin.hpp"
#include "sdk/schema.hpp"
#include "entity2/entitysystem.h"
#include "interfaces/interfaces.h"
#include <charconv>
#include <cstring>
#include <optional>

namespace source2rust::voice
{
namespace
{
State<ABSOLUTE_PLAYER_LIMIT> g_State;

bool SameTeam(int receiver, int sender)
{
    if (!gPlugin.IsClientInGame(receiver) || !gPlugin.IsClientInGame(sender))
        return false;
    auto* system = GameEntitySystem();
    if (!system)
        return false;
    auto* receiverController = system->GetPlayerController(CPlayerSlot(receiver));
    auto* senderController = system->GetPlayerController(CPlayerSlot(sender));
    if (!receiverController || !senderController)
        return false;
    static const auto team = schema::GetOffset("CBaseEntity", hash_32_fnv1a_const("CBaseEntity"), "m_iTeamNum",
                                               hash_32_fnv1a_const("m_iTeamNum"));
    if (!team.field)
        return false;
    return *(reinterpret_cast<const uint8_t*>(receiverController) + team.offset) ==
           *(reinterpret_cast<const uint8_t*>(senderController) + team.offset);
}

KHook::Return<bool> SetClientListening(IVEngineServer2* engine, CPlayerSlot receiver, CPlayerSlot sender, bool listen)
{
    const auto receiverSlot = receiver.Get();
    const auto senderSlot = sender.Get();
    if (receiverSlot < 0 || receiverSlot >= ABSOLUTE_PLAYER_LIMIT || senderSlot < 0 || senderSlot >= ABSOLUTE_PLAYER_LIMIT ||
        !gPlugin.IsClientConnected(receiverSlot) || !gPlugin.IsClientConnected(senderSlot))
        return {KHook::Action::Ignore};

    const bool result = g_State.ShouldListen(receiverSlot, senderSlot, listen,
                                             [=]
                                             {
                                                 return SameTeam(receiverSlot, senderSlot);
                                             });
    if (result == listen)
        return {KHook::Action::Ignore};
    return KHook::Recall(&IVEngineServer2::SetClientListening, KHook::Return<bool>{KHook::Action::Ignore}, engine, receiver, sender,
                         result);
}

using ListenHook = KHook::Virtual<IVEngineServer2, bool, CPlayerSlot, CPlayerSlot, bool>;
std::optional<ListenHook> g_ListenHook;

void RefreshHook()
{
    if (g_State.Active() == g_ListenHook.has_value())
        return;
    if (g_State.Active())
    {
        g_ListenHook.emplace(&IVEngineServer2::SetClientListening, &SetClientListening, nullptr);
        g_ListenHook->Add(g_pEngineServer);
    }
    else
        // Virtual::Remove only changes its instance filter; destruction removes the actual hook.
        g_ListenHook.reset();
}
}  // namespace

uint8_t GetFlags(int slot)
{
    return g_State.Flags(slot);
}

void SetFlags(int slot, uint8_t flags)
{
    g_State.SetFlags(slot, flags);
    RefreshHook();
}

uint8_t GetOverride(int receiver, int sender)
{
    return g_State.Override(receiver, sender);
}

void SetOverride(int receiver, int sender, uint8_t value)
{
    g_State.SetOverride(receiver, sender, value);
    RefreshHook();
}

void OnClientCommand(int slot, const CCommand& args)
{
    if (args.ArgC() < 2 || V_stricmp(args.Arg(0), "vban") != 0)
        return;
    // Match Sharp: only read the first mask because CS2 clients may repeat it in all four words.
    // Treating those words as additional masks would mute unrelated players in higher slots.
    uint32_t mask = 0;
    const char* text = args.Arg(1);
    const char* end = text + std::strlen(text);
    const auto parsed = std::from_chars(text, end, mask, 16);
    if (parsed.ec == std::errc{} && parsed.ptr == end)
        g_State.SetClientMutes(slot, mask);
}

void ClearClient(int slot)
{
    g_State.ClearClient(slot);
    RefreshHook();
}

void Shutdown()
{
    g_State = {};
    RefreshHook();
}
}  // namespace source2rust::voice
