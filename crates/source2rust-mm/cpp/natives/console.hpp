#pragma once

#include <cstdint>

class IGameEventSystem;

namespace source2rust
{
extern IGameEventSystem* g_pGameEventSystem;

void PrintToServer(const char* message);
void PrintToClient(int32_t slot, int32_t destination, const char* message);
void PrintToAllClients(int32_t destination, const char* message);
void PrintCenterHtml(int32_t slot, const char* message, int32_t duration);
void PrintCenterHtmlAll(const char* message, int32_t duration);
void EnableHtmlHudFix();

void UpdateHtmlHudFix();
void OnHtmlHudGameEvent(const char* name);
void ResetHtmlHudFix();
void ShutdownConsole();
}  // namespace source2rust
