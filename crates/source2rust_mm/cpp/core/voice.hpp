#pragma once

#include <cstdint>

class CCommand;

namespace source2rust::voice
{
uint8_t GetFlags(int slot);
void SetFlags(int slot, uint8_t flags);
uint8_t GetOverride(int receiver, int sender);
void SetOverride(int receiver, int sender, uint8_t value);
void OnClientCommand(int slot, const CCommand& args);
void ClearClient(int slot);
void Shutdown();
}  // namespace source2rust::voice
