#include "commands.hpp"

#include "../core/commands.hpp"
#include "interfaces/interfaces.h"
#include "engine2/ivengineserver2.h"

namespace source2rust
{
bool RegisterCommand(const char* name, const char* description, S2RCommandCallback callback, uint32_t flags, const char* group)
{
    return g_Commands.Register(name, description, callback, flags, group);
}

bool RemoveCommand(const char* name)
{
    return g_Commands.Remove(name);
}

bool CheckCommandAccess(int32_t slot, const char* name, uint32_t flags, bool overrideOnly)
{
    return g_Commands.CheckAccess(slot, name, flags, overrideOnly);
}

bool AddCommandListener(const char* name, int32_t mode, S2RCommandListenerCallback callback)
{
    return g_Commands.AddListener(name, mode, callback);
}

bool RemoveCommandListener(const char* name, int32_t mode, S2RCommandListenerCallback callback)
{
    return g_Commands.RemoveListener(name, mode, callback);
}

void ClientCommand(int32_t slot, const char* command)
{
    if (!command || slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT)
        return;
    g_pEngineServer->ClientCommand(CPlayerSlot(slot), "%s", command);
}

void FakeClientCommand(int32_t slot, const char* command)
{
    if (!command || slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT)
        return;

    CCommand args;
    if (!args.Tokenize(command) || !args.ArgC())
        return;

    const auto handle = g_pCVar->FindConCommand(args.Arg(0));
    const CCommandContext context(CT_NO_TARGET, CPlayerSlot(slot));
    if (handle.IsValidRef())
        g_pCVar->DispatchConCommand(handle, context, args);
    else
        g_pSource2GameClients->ClientCommand(CPlayerSlot(slot), args);
}

void ClearPluginCommands(uintptr_t pluginId)
{
    g_Commands.ClearPlugin(pluginId);
}

}  // namespace source2rust
