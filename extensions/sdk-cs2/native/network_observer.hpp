#pragma once

struct RSHostApi;
struct RSNativeEngineApi;

namespace source2rust::raw_sdk
{
bool InitializeNetworkObservers(const RSHostApi* host, const RSNativeEngineApi* engine);
bool NetworkObserversAvailable() noexcept;
void CollectNetworkObservers();
void ShutdownNetworkObservers();
}  // namespace source2rust::raw_sdk
