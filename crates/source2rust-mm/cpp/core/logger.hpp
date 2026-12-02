#pragma once

#include <cstdint>

namespace source2rust::logger
{

void EnableConsoleColors() noexcept;
void Initialize(const char* gameDirectory);
void SetConsoleEcho(bool enabled) noexcept;
void MapStart(const char* mapName);
void FlushGameLog();
void Shutdown();
void Write(std::uint32_t level, const char* message) noexcept;
void LogAction(int32_t client, int32_t target, const char* message);
bool BlockGameLog(const char* message);
bool WriteFile(const char* path, const char* message, bool tagged) noexcept;

}  // namespace source2rust::logger
