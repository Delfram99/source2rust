#pragma once

#include <ISmmPlugin.h>
#include "typed_hooks.hpp"
#include <engine2/isource2server.h>
#include <icvar.h>
#include "rust_abi.hpp"

#include <map>
#include <memory>
#include <optional>
#include <string>
#include <vector>

namespace source2rust
{

class CommandManager
{
public:
    CommandManager();
    void Initialize();
    void Shutdown();
    bool Register(const char* name, const char* description, RSCommandCallback callback, uint32_t flags, const char* group);
    bool Remove(const char* name);
    bool CheckAccess(int32_t slot, const char* name, uint32_t flags, bool overrideOnly) const;
    bool AddListener(const char* name, int32_t mode, RSCommandListenerCallback callback);
    bool RemoveListener(const char* name, int32_t mode, RSCommandListenerCallback callback);
    void ClearPlugin(uintptr_t pluginId);
    void Execute(const CCommandContext& context, const CCommand& args, int32_t callingContext = COMMAND_CONTEXT_CONSOLE);

private:
    struct Command
    {
        uintptr_t owner;
        RSCommandCallback callback;
        std::string name;
        std::string description;
        std::string group;
        uint32_t flags = 0;
        std::unique_ptr<ConCommand> command;
    };

    struct Subscription
    {
        uintptr_t owner;
        int32_t mode;
        RSCommandListenerCallback callback;
        bool operator==(const Subscription&) const = default;
    };

    struct DispatchFrame
    {
        const CCommand* args;
        int32_t slot;
        bool nested;
        std::unique_ptr<CCommand> chatCommand;
    };

    int32_t Dispatch(const CCommandContext& context, const CCommand& args, int32_t mode, int32_t callingContext);
    std::unique_ptr<CCommand> ParseChatCommand(const CCommand& args, bool& silent);
    KHook::Return<void> Pre(const CCommandContext& context, const CCommand& args);
    KHook::Return<void> Post(const CCommandContext& context, const CCommand& args);
    KHook::Return<void> Hook_DispatchConCommand(ICvar*, ConCommandRef, const CCommandContext&, const CCommand&);
    KHook::Return<void> Hook_DispatchConCommandPost(ICvar*, ConCommandRef, const CCommandContext&, const CCommand&);
    KHook::Return<void> Hook_ClientCommand(IServerGameClients*, CPlayerSlot, const CCommand&);
    KHook::Return<void> Hook_ClientCommandPost(IServerGameClients*, CPlayerSlot, const CCommand&);

    std::optional<ConCommand> m_FrameworkCommand;
    std::optional<CConVar<int32>> m_ShowActivity;
    std::map<std::string, Command, std::less<>> m_Commands;
    std::map<std::string, std::vector<Subscription>, std::less<>> m_Listeners;
    std::vector<DispatchFrame> m_Frames;
    PluginHook<ICvar, void, ConCommandRef, const CCommandContext&, const CCommand&> m_DispatchHook;
    PluginHook<IServerGameClients, void, CPlayerSlot, const CCommand&> m_ClientHook;
};

extern CommandManager g_Commands;

}  // namespace source2rust
