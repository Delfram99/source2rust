/**
 * =============================================================================
 * CS2Fixes
 * Copyright (C) 2023-2026 Source2ZE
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
 */
// Modified for Source2Rust.

#include "console.hpp"

#include "../core/events.hpp"
#include "../core/logger.hpp"
#include "../core/sdk/schema_access.hpp"
#include "engine2/igameeventsystem.h"
#include "entity2/entityinstance.h"
#include "gameentitysystem.h"
#include "gameevents.pb.h"
#include "interfaces/interfaces.h"
#include "engine2/ivengineserver2.h"
#include "networksystem/inetworkmessages.h"
#include "usermessages.pb.h"

#include <cstring>

namespace source2rust
{
IGameEventSystem* g_pGameEventSystem = nullptr;

namespace
{
bool g_HtmlHudFixEnabled = false;
bool g_ForcedGameRestart = false;
int32_t g_GameRulesProxy = -1;
float g_NextHtmlHudFixUpdate = 0;

S2RSchemaObject GameRules()
{
    static const S2RSchemaField path[] = {{"CCSGameRulesProxy", "m_pGameRules", -1}};
    return {g_GameRulesProxy, path, 1};
}

void RestoreGameRestart()
{
    if (!g_ForcedGameRestart)
        return;

    auto rules = GameRules();
    const bool value = false;
    if (schema_access::Write(&rules, "CCSGameRules", "m_bGameRestart", SCHEMA_BUILTIN_TYPE_BOOL, sizeof(value), &value, true))
        g_ForcedGameRestart = false;
}

// PostMessage and PrintText are adapted from CounterStrikeSharp.
// GPL-3.0-or-later; original notice in THIRD_PARTY_NOTICES.md.
void PostMessage(int32_t slot, INetworkMessageInternal* pNetMsg, const CNetMessage* data)
{
    CPlayerBitVec recipients;
    if (slot >= 0)
        recipients.Set(slot);

    g_pGameEventSystem->PostEventAbstract(CSplitScreenSlot(-1), false, slot >= 0 ? ABSOLUTE_PLAYER_LIMIT : -1,
                                          slot >= 0 ? reinterpret_cast<const uint64*>(recipients.Base()) : nullptr, pNetMsg, data, 0,
                                          NetChannelBufType_t::BUF_RELIABLE);
}

void PrintText(int32_t slot, int32_t destination, const char* message)
{
    if (!message)
        return;

    INetworkMessageInternal* pNetMsg = g_pNetworkMessages->FindNetworkMessagePartial("TextMsg");
    if (!pNetMsg)
        return;

    auto data = pNetMsg->AllocateMessage()->ToPB<CUserMessageTextMsg>();
    data->set_dest(destination);
    data->add_param(message);

    PostMessage(slot, pNetMsg, data);
    delete data;
}

void PrintHtml(int32_t slot, const char* message, int32_t duration)
{
    auto* manager = g_Events.GetManager();
    if (!manager || !message)
        return;

    auto* pNetMsg = g_pNetworkMessages->FindNetworkMessageById(GE_Source1LegacyGameEvent);
    if (!pNetMsg)
        return;

    auto* event = manager->CreateEvent("show_survival_respawn_status", true);
    if (!event)
        return;

    static const GameEventKeySymbol_t messageKey("loc_token");
    static const GameEventKeySymbol_t durationKey("duration");
    static const GameEventKeySymbol_t playerKey("userid");

    event->SetString(messageKey, message);
    event->SetInt(durationKey, duration);
    event->SetPlayer(playerKey, CPlayerSlot(slot));

    auto data = pNetMsg->AllocateMessage()->ToPB<CMsgSource1LegacyGameEvent>();
    if (manager->SerializeEvent(event, data))
        PostMessage(slot, pNetMsg, data);
    else
        logger::Write(LOG_ERROR, "Cannot serialize the center HTML message; it was not sent");

    manager->FreeEvent(event);
    delete data;
}
}  // namespace

void PrintToServer(const char* message)
{
    if (message)
        ConMsg("%s", message);
}

void PrintToClient(int32_t slot, int32_t destination, const char* message)
{
    if (slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT)
        return;

    PrintText(slot, destination, message);
}

void PrintToAllClients(int32_t destination, const char* message)
{
    PrintText(-1, destination, message);
}

void PrintCenterHtml(int32_t slot, const char* message, int32_t duration)
{
    if (slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT)
        return;

    PrintHtml(slot, message, duration);
}

void PrintCenterHtmlAll(const char* message, int32_t duration)
{
    PrintHtml(-1, message, duration);
}

void EnableHtmlHudFix()
{
    g_HtmlHudFixEnabled = true;
}

void UpdateHtmlHudFix()
{
    if (!g_HtmlHudFixEnabled)
        return;

    auto* globals = g_pEngineServer->GetServerGlobals();
    if (!globals || globals->curtime < g_NextHtmlHudFixUpdate)
        return;

    g_NextHtmlHudFixUpdate = globals->curtime + 0.5f;

    auto* system = GameEntitySystem();
    if (!system)
        return;

    if (!system->GetEntityInstance(CEntityHandle(static_cast<uint32_t>(g_GameRulesProxy))))
    {
        g_ForcedGameRestart = false;
        auto* proxy = EntityInstanceByClassIter_t("cs_gamerules").First();
        g_GameRulesProxy = proxy ? proxy->GetRefEHandle().ToInt() : -1;
    }

    auto rules = GameRules();
    bool warmup = false;
    int32_t winner = 0;
    float restartTime = 0;
    if (!schema_access::Read(&rules, "CCSGameRules", "m_bWarmupPeriod", SCHEMA_BUILTIN_TYPE_BOOL, sizeof(warmup), &warmup) ||
        !schema_access::Read(&rules, "CCSGameRules", "m_iRoundWinStatus", SCHEMA_BUILTIN_TYPE_INT32, sizeof(winner), &winner) ||
        !schema_access::Read(&rules, "CCSGameRules", "m_flRestartRoundTime", SCHEMA_BUILTIN_TYPE_FLOAT32, sizeof(restartTime),
                             &restartTime))
        return;

    if (warmup || winner > 0 || restartTime != 0.0f)
    {
        RestoreGameRestart();
        return;
    }

    bool restarting = false;
    if (!schema_access::Read(&rules, "CCSGameRules", "m_bGameRestart", SCHEMA_BUILTIN_TYPE_BOOL, sizeof(restarting), &restarting) ||
        restarting)
        return;

    restarting = true;
    g_ForcedGameRestart = schema_access::Write(&rules, "CCSGameRules", "m_bGameRestart", SCHEMA_BUILTIN_TYPE_BOOL, sizeof(restarting),
                                               &restarting, true);
}

void OnHtmlHudGameEvent(const char* name)
{
    if (!g_HtmlHudFixEnabled)
        return;

    if (std::strcmp(name, "round_end") == 0)
        RestoreGameRestart();
}

void ResetHtmlHudFix()
{
    g_GameRulesProxy = -1;
    g_ForcedGameRestart = false;
    g_NextHtmlHudFixUpdate = 0;
}

void ShutdownConsole()
{
    RestoreGameRestart();
    g_HtmlHudFixEnabled = false;
    ResetHtmlHudFix();
}
}  // namespace source2rust
