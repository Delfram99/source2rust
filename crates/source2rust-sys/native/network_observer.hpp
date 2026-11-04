#pragma once

struct S2RHostApi;
struct S2RNativeEngineApi;

namespace source2rust::raw_sdk
{
bool InitializeNetworkObservers(const S2RHostApi* host, const S2RNativeEngineApi* engine);
bool NetworkObserversAvailable() noexcept;
void CollectNetworkObservers();
void ShutdownNetworkObservers();
}  // namespace source2rust::raw_sdk
