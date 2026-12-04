#pragma once

#include <cstdint>

struct RSHostApi;
struct RSNativePluginContextApi;

namespace source2rust::raw_sdk
{
void InitializeNetworkObservers(const RSHostApi* host, const RSNativePluginContextApi* context);
bool NetworkObserversAvailable() noexcept;
void CollectNetworkObservers();
void ClearPluginNetworkObservers(uintptr_t owner);
void ShutdownNetworkObservers();
}  // namespace source2rust::raw_sdk
