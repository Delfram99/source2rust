#include "../plugin.hpp"

#include "dispatch.hpp"
#include "convars.hpp"
#include "core_config.hpp"
#include "languages.hpp"
#include "translations.hpp"
#include "voice.hpp"
#include "user_messages.hpp"
#include "sdk/schema.hpp"
#include "entity2/entitysystem.h"
#include "entity2/entityinstance.h"
#include "interfaces/interfaces.h"
#include "ehandle.h"
#include "cstrike15_usermessages.pb.h"

#include <limits>

namespace source2rust
{

const char* Source2RustPlugin::ClientLanguage(int slot) const
{
    if (slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT || !m_Clients[slot].language)
        return g_CoreConfig.ServerLanguage();
    return m_Clients[slot].language;
}

void Source2RustPlugin::QueryClientLanguage(int slot)
{
    auto& client = m_Clients[slot];
    if (!client.connected || client.fake || client.languagePending)
        return;
    client.languagePending = g_ConVars.QueryClientLanguage(slot,
        [](int32_t slot, int32_t status, const char*, const char* value, void*)
        {
            auto& client = gPlugin.m_Clients[slot];
            client.languagePending = false;
            if (status == 0 && client.connected && value)
                client.language = FindLanguageCode(value);
        });
}

KHook::Return<void> Source2RustPlugin::Hook_OnClientConnected(IServerGameClients*, CPlayerSlot slot, const char*, uint64, const char*,
                                                              const char*, bool fakePlayer)
{
    m_PendingAuthentications -= m_Clients[slot.Get()].pendingAuth;
    voice::ClearClient(slot.Get());
    m_Clients[slot.Get()] = {.connected = true, .pendingAuth = !fakePlayer, .fake = fakePlayer};
    m_PendingAuthentications += !fakePlayer;
    g_UserMessages.ConnectClient(slot.Get());
    s2r_admin_connect(slot.Get(), fakePlayer);
    S2RDispatchListeners<void (*)(int32_t)>(LISTENER_ON_CLIENT_CONNECTED, slot.Get());

    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ClientPutInServer(IServerGameClients*, CPlayerSlot slot, const char*, ClientPutInServerType_t, uint64)
{
    m_Clients[slot.Get()].connected = true;
    m_Clients[slot.Get()].inGame = true;
    g_UserMessages.ConnectClient(slot.Get());
    S2RDispatchListeners<void (*)(int32_t)>(LISTENER_ON_CLIENT_PUT_IN_SERVER, slot.Get());

    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ClientDisconnect(IServerGameClients*, CPlayerSlot slot, ENetworkDisconnectionReason reason,
                                                             const char*, uint64, const char*)
{
    S2RDispatchListeners<void (*)(int32_t, int32_t)>(LISTENER_ON_CLIENT_DISCONNECT, slot.Get(), static_cast<int32_t>(reason));
    g_UserMessages.DisconnectClient(slot.Get());
    g_ConVars.ClearClient(slot.Get());
    voice::ClearClient(slot.Get());
    m_PendingAuthentications -= m_Clients[slot.Get()].pendingAuth;
    m_Clients[slot.Get()] = {};
    s2r_admin_disconnect(slot.Get());

    return {KHook::Action::Ignore};
}

KHook::Return<bool> Source2RustPlugin::Hook_ClientConnect(IServerGameClients*, CPlayerSlot slot, const char* name, uint64 xuid,
                                                          const char* networkId, bool, CBufferString* rejectReason)
{
    if (!s2r_listener_count(LISTENER_ON_CLIENT_CONNECT))
        return {KHook::Action::Ignore};

    ListenerCollector listeners(LISTENER_ON_CLIENT_CONNECT);
    for (std::size_t i = 0; i < listeners.total; ++i)
    {
        ActivePluginScope scope(listeners.owners[i]);
        if (!reinterpret_cast<bool (*)(int32_t, const char*, uint64_t, const char*)>(listeners.callbacks[i])(slot.Get(), name, xuid,
                                                                                                             networkId))
        {
            rejectReason->Clear();
            const auto* reason = FindTranslation("core", nullptr, "connection.rejected");
            rejectReason->Insert(0, reason ? reason : "Connection rejected by the server.");
            return {KHook::Action::Supersede, false};
        }
    }
    return {KHook::Action::Ignore};
}

KHook::Return<bool> Source2RustPlugin::Hook_ClientConnectPost(IServerGameClients*, CPlayerSlot slot, const char*, uint64, const char*, bool,
                                                              CBufferString*)
{
    S2RDispatchListeners<void (*)(int32_t, bool)>(LISTENER_ON_CLIENT_CONNECT_POST, slot.Get(), KHook::GetCurrentReturn<bool>());
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ClientDisconnectPost(IServerGameClients*, CPlayerSlot slot, ENetworkDisconnectionReason reason,
                                                                 const char*, uint64, const char*)
{
    S2RDispatchListeners<void (*)(int32_t, int32_t)>(LISTENER_ON_CLIENT_DISCONNECT_POST, slot.Get(), static_cast<int32_t>(reason));
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ClientActive(IServerGameClients*, CPlayerSlot slot, bool loadGame, const char*, uint64)
{
    m_Clients[slot.Get()].inGame = true;
    S2RDispatchListeners<void (*)(int32_t, bool)>(LISTENER_ON_CLIENT_ACTIVE, slot.Get(), loadGame);
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ClientFullyConnect(IServerGameClients*, CPlayerSlot slot)
{
    QueryClientLanguage(slot.Get());
    S2RDispatchListeners<void (*)(int32_t)>(LISTENER_ON_CLIENT_FULLY_CONNECT, slot.Get());
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ClientSettingsChanged(IServerGameClients*, CPlayerSlot slot)
{
    S2RDispatchListeners<void (*)(int32_t)>(LISTENER_ON_CLIENT_SETTINGS_CHANGED, slot.Get());
    return {KHook::Action::Ignore};
}

KHook::Return<void> Source2RustPlugin::Hook_ClientVoice(IServerGameClients*, CPlayerSlot slot)
{
    S2RDispatchListeners<void (*)(int32_t)>(LISTENER_ON_CLIENT_VOICE, slot.Get());
    return {KHook::Action::Ignore};
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
KHook::Return<void> Source2RustPlugin::Hook_ClientSvcUserMessage(IServerGameClients*, CPlayerSlot slot, int type, uint32 size,
                                                               const void* buffer)
{
    if (type != CS_UM_CustomHudClicked || !s2r_listener_count(LISTENER_ON_CUSTOM_HUD_CLICKED))
        return {KHook::Action::Ignore};

    CCSUsrMsg_CustomHudClicked message;
    if (!buffer || size > static_cast<uint32>((std::numeric_limits<int>::max)()) || !message.ParseFromArray(buffer, static_cast<int>(size)))
        return {KHook::Action::Ignore};

    const auto handle = CEntityHandle::FromPackedInt(message.custom_hud_layout());
    if (handle.IsValid())
        S2RDispatchListeners<void (*)(int32_t, int32_t, const char*)>(LISTENER_ON_CUSTOM_HUD_CLICKED, slot.Get(), handle.ToInt(),
                                                                    message.button_id().c_str());
    return {KHook::Action::Ignore};
}

void Source2RustPlugin::UpdateClientListeners(bool simulating)
{
    const bool auth = m_PendingAuthentications != 0;
    const bool buttons = simulating && s2r_listener_count(LISTENER_ON_PLAYER_BUTTONS_CHANGED) != 0;
    if (!auth && !buttons)
    {
        m_ButtonsPolling = false;
        return;
    }

    auto* system = GameEntitySystem();

    for (int slot = 0; slot < ABSOLUTE_PLAYER_LIMIT; ++slot)
    {
        auto& client = m_Clients[slot];
        if (!client.connected)
            continue;

        if (auth && client.pendingAuth && g_pEngineServer->IsClientFullyAuthenticated(CPlayerSlot(slot)))
        {
            const auto* steamId = g_pEngineServer->GetClientSteamID(CPlayerSlot(slot));
            if (!steamId)
                continue;
            client.pendingAuth = false;
            --m_PendingAuthentications;
            s2r_admin_authenticate(slot, steamId->ConvertToUint64());
            S2RDispatchListeners<void (*)(int32_t, uint64_t)>(LISTENER_ON_CLIENT_AUTHENTICATED, slot, steamId->ConvertToUint64());
        }
        if (!buttons || !system)
            continue;

        static const auto pawnField = schema::GetOffset("CCSPlayerController", hash_32_fnv1a_const("CCSPlayerController"), "m_hPlayerPawn",
                                                        hash_32_fnv1a_const("m_hPlayerPawn"));
        static const auto movementField = schema::GetOffset("CBasePlayerPawn", hash_32_fnv1a_const("CBasePlayerPawn"),
                                                            "m_pMovementServices", hash_32_fnv1a_const("m_pMovementServices"));
        static const auto buttonsField = schema::GetOffset("CPlayer_MovementServices", hash_32_fnv1a_const("CPlayer_MovementServices"),
                                                           "m_nButtons", hash_32_fnv1a_const("m_nButtons"));
        static const auto statesField = schema::GetOffset("CInButtonState", hash_32_fnv1a_const("CInButtonState"), "m_pButtonStates",
                                                          hash_32_fnv1a_const("m_pButtonStates"));
        if (!pawnField.field || !movementField.field || !buttonsField.field || !statesField.field)
            continue;

        auto* controller = system->GetPlayerController(CPlayerSlot(slot));
        if (!controller)
            continue;

        const auto handle = *reinterpret_cast<CEntityHandle*>(reinterpret_cast<char*>(controller) + pawnField.offset);
        auto* pawn = system->GetEntityInstance(handle);
        if (!pawn)
        {
            client.pawn = -1;
            client.buttons = 0;
            continue;
        }

        auto* movement = *reinterpret_cast<char**>(reinterpret_cast<char*>(pawn) + movementField.offset);
        if (!movement)
            continue;
        const uint64_t current = *reinterpret_cast<uint64_t*>(movement + buttonsField.offset + statesField.offset);

        const uint64_t previous = m_ButtonsPolling && client.pawn == static_cast<int32_t>(handle.ToInt()) ? client.buttons : current;
        client.pawn = handle.ToInt();
        client.buttons = current;
        if (current != previous)
            S2RDispatchListeners<void (*)(int32_t, uint64_t, uint64_t)>(LISTENER_ON_PLAYER_BUTTONS_CHANGED, slot, current & ~previous,
                                                                        previous & ~current);
    }
    m_ButtonsPolling = buttons;
}

}  // namespace source2rust
