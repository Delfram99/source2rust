#pragma once

#include "rust_abi.hpp"

namespace source2rust
{
bool RegisterCommand(const char* name, const char* description, S2RCommandCallback callback, uint32_t flags, const char* group);
bool RemoveCommand(const char* name);
bool CheckCommandAccess(int32_t slot, const char* name, uint32_t flags, bool overrideOnly);
bool AddCommandListener(const char* name, int32_t mode, S2RCommandListenerCallback callback);
bool RemoveCommandListener(const char* name, int32_t mode, S2RCommandListenerCallback callback);
void ClientCommand(int32_t slot, const char* command);
void FakeClientCommand(int32_t slot, const char* command);
void ClearPluginCommands(uintptr_t pluginId);
}  // namespace source2rust
