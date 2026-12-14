/**
 * =============================================================================
 * SourceMod
 * Copyright (C) 2004-2016 AlliedModders LLC.  All rights reserved.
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
 *
 * This file has been modified from its original form, under the GNU General
 * Public License, version 3.0.
 */
// Modified for Source2Rust.

#include "commands.hpp"
#include "voice.hpp"

#include "core_config.hpp"
#include "translations.hpp"
#include "../natives/console.hpp"
#include "../plugin.hpp"
#include "dispatch.hpp"
#include "interfaces/interfaces.h"

#include <algorithm>
#include <string>
#include <string_view>
#include <vector>

namespace source2rust
{
namespace
{
constexpr char ChatCommandPrefix[] = "rs_";

std::string CommandName(const char* name)
{
    std::string result = name ? name : "";
    for (char& character : result)
        if (character >= 'A' && character <= 'Z')
            character += 'a' - 'A';
    return result;
}

// CCommand splits an unquoted SteamID at each colon. Rejoin only contiguous
// selectors in the plugin view, leaving the engine command and raw text intact.
class CommandArguments
{
public:
    explicit CommandArguments(const CCommand& args) : view{args.ArgC(), args.ArgV(), args.GetCommandString(), args.ArgS()}
    {
        if (args.ArgC() < 6)
            return;

        std::string_view text = args.ArgS();
        if (text.find("#STEAM_") == text.npos && text.find("#[U:") == text.npos)
            return;

        // Each split selector occupies five tokens. Keep its c_str() stable until the callback returns.
        m_Selectors.reserve(args.ArgC() / 5);
        m_Values.reserve(args.ArgC());
        m_Values.push_back(args[0]);
        for (int i = 1; i < args.ArgC(); ++i)
        {
            m_Values.push_back(args[i]);
            const std::string_view token = args[i];
            const auto start = text.find(token);
            if (start == text.npos)
                return;
            text.remove_prefix(start + token.size());

            if (i + 4 >= args.ArgC() || (!token.starts_with("#STEAM_") && token != "#[U"))
                continue;
            if (std::string_view(args[i + 1]) != ":" || std::string_view(args[i + 3]) != ":")
                continue;

            const auto suffix = text.substr(0, text.find_first_of(" \t\r\n\""));
            if (suffix != std::string(":") + args[i + 2] + ":" + args[i + 4])
                continue;

            m_Selectors.emplace_back(token).append(suffix);
            m_Values.back() = m_Selectors.back().c_str();
            text.remove_prefix(suffix.size());
            i += 4;
        }

        view.count = static_cast<int32_t>(m_Values.size());
        view.values = m_Values.data();
    }

    RSCommandArgs view;

private:
    std::vector<std::string> m_Selectors;
    std::vector<const char*> m_Values;
};

void CommandCallback(const CCommandContext& context, const CCommand& args)
{
    g_Commands.Execute(context, args);
}

void FrameworkCommand(const CCommandContext& context, const CCommand& args)
{
    if (context.GetPlayerSlot().Get() != -1)
        return;

    const std::string_view group = args[1];
    const std::string_view action = args[2];
    if (group == "ext")
    {
        if (args.ArgC() == 3 && action == "list")
            rs_extension_list();
        else
            ConMsg("[Source2Rust] Usage: rs ext list\n");
        return;
    }

    if (group == "plugins")
    {
        const bool nativeIdle = Source2RustPlugin::NativeCallsIdle();
        if (args.ArgC() == 2 || (args.ArgC() == 3 && action == "list"))
            rs_plugin_command("list", "", nativeIdle);
        else if (args.ArgC() == 4)
            rs_plugin_command(args[2], args[3], nativeIdle);
        else
            ConMsg("[Source2Rust] Usage: rs plugins list | load/unload/reload <ID|name|file>\n");
        return;
    }

    ConMsg("[Source2Rust] Usage: rs plugins list | load/unload/reload <ID|name|file>\n"
           "                    rs ext list\n");
}

}  // namespace

CommandManager g_Commands;

CommandManager::CommandManager()
    : m_DispatchHook(&ICvar::DispatchConCommand, this, &CommandManager::Hook_DispatchConCommand, &CommandManager::Hook_DispatchConCommandPost),
      m_ClientHook(&IServerGameClients::ClientCommand, this, &CommandManager::Hook_ClientCommand, &CommandManager::Hook_ClientCommandPost)
{
}

void CommandManager::Initialize()
{
    constexpr auto flags = FCVAR_RELEASE | FCVAR_GAMEDLL;
    ConVar_Register(flags);
    // The SDK clears its static registration list on unload, even if the library stays mapped.
    m_FrameworkCommand.emplace("rs", FrameworkCommand, "Manage Source2Rust plugins and list extensions (server console only)", flags);
    m_ShowActivity.emplace("rs_show_activity", flags, "Command activity: 1/2 anonymous/named for players, 4/8 for admins, 16 named for root", CoreConfig::DefaultShowActivity);
    m_ShowActivity->Set(g_CoreConfig.ShowActivity());
    m_DispatchHook.Add(g_pCVar);
    m_ClientHook.Add(g_pSource2GameClients);
}

void CommandManager::Shutdown()
{
    m_ClientHook.Detach();
    m_DispatchHook.Detach();
    m_Listeners.clear();
    m_Commands.clear();
    m_Frames.clear();
    m_ShowActivity.reset();
    m_FrameworkCommand.reset();
    ConVar_Unregister();
}

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
bool CommandManager::Register(const char* name, const char* description, RSCommandCallback callback, uint32_t flags, const char* group)
{
    const auto owner = rs_plugin_get_active();
    if (!name || !*name || !callback || !rs_plugin_can_register(owner) || (flags & ~ADMIN_FLAGS_ALL))
        return false;

    const auto key = CommandName(name);
    if (m_Commands.contains(key) || g_pCVar->FindConVar(name, true).IsValidRef())
        return false;

    // The engine keeps the name after UnregisterConCommandCallbacks; only a live callback conflicts.
    const auto existing = g_pCVar->FindConCommand(name, true);
    if (existing.IsValidRef() && existing.HasCallback())
        return false;

    auto& entry = m_Commands[key];
    entry.owner = owner;
    entry.callback = callback;
    entry.name = name;
    entry.description = description ? description : "";
    entry.flags = flags;
    entry.group = group ? group : "";
    entry.command = std::make_unique<ConCommand>(entry.name.c_str(), CommandCallback, entry.description.c_str(),
                                                 FCVAR_RELEASE | FCVAR_CLIENT_CAN_EXECUTE | FCVAR_LINKED_CONCOMMAND);
    return true;
}

bool CommandManager::Remove(const char* name)
{
    const auto owner = rs_plugin_get_active();
    if (!owner || !name || !*name)
        return false;

    const auto found = m_Commands.find(CommandName(name));
    if (found == m_Commands.end() || found->second.owner != owner)
        return false;

    // ConCommand destruction unregisters its engine callback, as on plugin unload.
    // Execute copies the callback and owner before calling into the plugin.
    m_Commands.erase(found);
    return true;
}

bool CommandManager::CheckAccess(int32_t slot, const char* name, uint32_t flags, bool overrideOnly) const
{
    if (!overrideOnly)
    {
        const auto key = CommandName(name);
        const auto found = m_Commands.find(key);
        if (found != m_Commands.end())
            return rs_admin_check_access(slot, key.c_str(), found->second.group.c_str(), found->second.flags);
    }
    return rs_admin_check_access(slot, name ? name : "", nullptr, flags);
}

bool CommandManager::AddListener(const char* name, int32_t mode, RSCommandListenerCallback callback)
{
    const auto owner = rs_plugin_get_active();
    if (!callback || !rs_plugin_can_register(owner) || (mode != EVENT_HOOK_PRE && mode != EVENT_HOOK_POST))
        return false;

    auto& listeners = m_Listeners[CommandName(name)];
    const Subscription entry{owner, mode, callback};
    if (std::find(listeners.begin(), listeners.end(), entry) != listeners.end())
        return false;
    listeners.push_back(entry);
    return true;
}

bool CommandManager::RemoveListener(const char* name, int32_t mode, RSCommandListenerCallback callback)
{
    const auto found = m_Listeners.find(CommandName(name));
    if (found == m_Listeners.end())
        return false;

    const bool removed = std::erase(found->second, Subscription{rs_plugin_get_active(), mode, callback}) != 0;
    if (found->second.empty())
        m_Listeners.erase(found);
    return removed;
}

void CommandManager::ClearPlugin(uintptr_t pluginId)
{
    std::erase_if(m_Commands, [pluginId](const auto& entry) { return entry.second.owner == pluginId; });
    for (auto iterator = m_Listeners.begin(); iterator != m_Listeners.end();)
    {
        std::erase_if(iterator->second, [pluginId](const auto& entry) { return entry.owner == pluginId; });
        if (iterator->second.empty())
            iterator = m_Listeners.erase(iterator);
        else
            ++iterator;
    }
}

void CommandManager::Execute(const CCommandContext& context, const CCommand& args, int32_t callingContext)
{
    const auto found = m_Commands.find(CommandName(args.Arg(0)));
    if (found == m_Commands.end())
        return;

    const int slot = context.GetPlayerSlot().Get();
    if (!rs_admin_check_access(slot, found->first.c_str(), found->second.group.c_str(), found->second.flags))
    {
        const char* text = FindPlayerTranslation("core", slot, "command.no_access");
        PrintToClient(slot, callingContext == COMMAND_CONTEXT_CHAT ? 3 : 2, text ? text : "You do not have access to this command.");
        return;
    }

    const auto callback = found->second.callback;
    const auto arguments = CommandArguments(args);
    ActivePluginScope scope(found->second.owner);
    callback(context.GetPlayerSlot().Get(), callingContext, &arguments.view);
}

int32_t CommandManager::Dispatch(const CCommandContext& context, const CCommand& args, int32_t mode, int32_t callingContext)
{
    const auto name = CommandName(args.Arg(0));
    const auto arguments = CommandArguments(args);
    int32_t result = HOOK_CONTINUE;
    for (const auto& key : {std::string(), name})
    {
        const auto found = m_Listeners.find(key);
        if (found == m_Listeners.end())
            continue;

        const auto snapshot = found->second;
        for (const auto& entry : snapshot)
        {
            if (entry.mode != mode)
                continue;

            const auto current = m_Listeners.find(key);
            if (current == m_Listeners.end() || std::find(current->second.begin(), current->second.end(), entry) == current->second.end())
                continue;

            ActivePluginScope scope(entry.owner);
            const auto action = entry.callback(context.GetPlayerSlot().Get(), callingContext, &arguments.view);
            result = (std::max) (result, action);
            if (action >= HOOK_STOP)
                return result;
        }
    }
    return result;
}

std::unique_ptr<CCommand> CommandManager::ParseChatCommand(const CCommand& args, bool& silent)
{
    if (V_stricmp(args.Arg(0), "say") && V_stricmp(args.Arg(0), "say_team"))
        return nullptr;

    std::string_view message = args.ArgS();
    if (message.size() >= 2 && message.front() == '"' && message.back() == '"')
        message = message.substr(1, message.size() - 2);
    bool silentTrigger = false;
    const auto prefixLength = g_CoreConfig.MatchChatTrigger(message, silentTrigger);
    if (!prefixLength)
        return nullptr;

    const std::string text(message.substr(prefixLength));
    auto command = std::make_unique<CCommand>();
    if (!command->Tokenize(text.c_str()) || !command->ArgC())
        return nullptr;

    const auto prefixed = ChatCommandPrefix + CommandName(command->Arg(0));
    if (m_Commands.contains(prefixed))
        command->Tokenize((ChatCommandPrefix + text).c_str());
    if (!m_Commands.contains(CommandName(command->Arg(0))))
        return nullptr;

    silent = silentTrigger;
    return command;
}

KHook::Return<void> CommandManager::Pre(const CCommandContext& context, const CCommand& args)
{
    const auto slot = context.GetPlayerSlot().Get();
    const bool nested = std::any_of(m_Frames.begin(), m_Frames.end(), [&](const auto& frame) { return frame.args == &args && frame.slot == slot; });
    const auto frameIndex = m_Frames.size();
    m_Frames.push_back({&args, slot, nested, nullptr});
    if (nested || !args.ArgC())
        return {KHook::Action::Ignore};

    if (Dispatch(context, args, EVENT_HOOK_PRE, COMMAND_CONTEXT_CONSOLE) >= HOOK_HANDLED)
        return {KHook::Action::Supersede};

    bool silent = false;
    m_Frames[frameIndex].chatCommand = ParseChatCommand(args, silent);
    if (silent)
        return {KHook::Action::Supersede};
    return {KHook::Action::Ignore};
}

KHook::Return<void> CommandManager::Post(const CCommandContext& context, const CCommand& args)
{
    if (m_Frames.empty() || m_Frames.back().args != &args || m_Frames.back().slot != context.GetPlayerSlot().Get())
        return {KHook::Action::Ignore};

    auto frame = std::move(m_Frames.back());
    m_Frames.pop_back();
    if (!frame.nested && args.ArgC())
    {
        if (frame.chatCommand)
        {
            const auto& command = *frame.chatCommand;
            if (Dispatch(context, command, EVENT_HOOK_PRE, COMMAND_CONTEXT_CHAT) < HOOK_HANDLED)
                Execute(context, command, COMMAND_CONTEXT_CHAT);
            Dispatch(context, command, EVENT_HOOK_POST, COMMAND_CONTEXT_CHAT);
        }
        Dispatch(context, args, EVENT_HOOK_POST, COMMAND_CONTEXT_CONSOLE);
    }
    return {KHook::Action::Ignore};
}

KHook::Return<void> CommandManager::Hook_DispatchConCommand(ICvar*, ConCommandRef, const CCommandContext& context, const CCommand& args)
{
    return Pre(context, args);
}

KHook::Return<void> CommandManager::Hook_DispatchConCommandPost(ICvar*, ConCommandRef, const CCommandContext& context, const CCommand& args)
{
    return Post(context, args);
}

KHook::Return<void> CommandManager::Hook_ClientCommand(IServerGameClients*, CPlayerSlot slot, const CCommand& args)
{
    voice::OnClientCommand(slot.Get(), args);
    return Pre(CCommandContext(CT_NO_TARGET, slot), args);
}

KHook::Return<void> CommandManager::Hook_ClientCommandPost(IServerGameClients*, CPlayerSlot slot, const CCommand& args)
{
    return Post(CCommandContext(CT_NO_TARGET, slot), args);
}

}  // namespace source2rust
