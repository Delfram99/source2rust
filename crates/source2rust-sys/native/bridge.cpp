#include "bridge.hpp"
#include "adapters.hpp"
#include "rust_abi.hpp"
#include "rust_abi_layout.inl"
#include "sdk_abi.hpp"
#include <interfaces/interfaces.h>
#include <cstring>
#include <memory>

namespace
{
struct ConVarCallback
{
    source2rust::sdk_adapters::ConVarChangeCallback call;
    void* data;
    source2rust::sdk_adapters::CallbackDrop release;
};

const S2RNativeConVarApi* native_convars = nullptr;

void ConVarChanged(void* context, void* ref, int32_t slot, const char* value, const char* oldValue, void* userInfo)
{
    source2rust::raw_sdk::CallScope scope;
    auto* callback = static_cast<ConVarCallback*>(context);
    callback->call(callback->data, static_cast<ConVarRefAbstract*>(ref), slot, value, oldValue, static_cast<ConVarUserInfoSet_t*>(userInfo));
}

void DropConVarCallback(void* context)
{
    source2rust::raw_sdk::CallScope scope;
    std::unique_ptr<ConVarCallback> callback(static_cast<ConVarCallback*>(context));
    callback->release(callback->data);
}

bool Load(const S2RHostApi* host)
{
    if (!host || host->version != static_cast<int>(API_VERSION))
        return false;
    auto* api = static_cast<const S2RNativeEngineApi*>(host->get_interface("S2RNativeEngineApi001", API_VERSION));
    if (!api || !api->sdk_abi || std::strcmp(api->sdk_abi, S2R_SDK_ABI) != 0)
        return false;
#define S2R_GLOBAL(variable) variable = static_cast<decltype(variable)>(api->get_global(#variable)); if (!variable) return false
    S2R_GLOBAL(g_pCVar);
    S2R_GLOBAL(g_pSchemaSystem);
    S2R_GLOBAL(g_pEngineServer);
    S2R_GLOBAL(g_pNetworkServerService);
    S2R_GLOBAL(g_pNetworkMessages);
    S2R_GLOBAL(g_pNetworkSystem);
    S2R_GLOBAL(g_pFullFileSystem);
    S2R_GLOBAL(g_pResourceSystem);
    S2R_GLOBAL(g_pGameResourceServiceServer);
#undef S2R_GLOBAL
    native_convars = static_cast<const S2RNativeConVarApi*>(host->get_interface("S2RNativeConVarApi001", API_VERSION));
    if (!native_convars)
        return false;
    return true;
}

void Unload() { native_convars = nullptr; }
void ClearPlugin(uintptr_t) {}
bool Busy() { return source2rust::raw_sdk::Dispatching(); }
}

namespace source2rust::sdk_adapters
{
uintptr_t ICvar_InstallGlobalChangeCallback(ICvar* self, ConVarChangeCallback callback, void* data, CallbackDrop release)
{
    if (!native_convars || !self || !callback || !release)
        return 0;
    auto context = std::make_unique<ConVarCallback>(ConVarCallback{callback, data, release});
    const auto token = native_convars->hook_global(self, &ConVarChanged, context.get(), &DropConVarCallback);
    if (token)
        context.release();
    return token;
}

bool ICvar_RemoveGlobalChangeCallback(ICvar* self, uintptr_t token)
{
    return native_convars && native_convars->unhook(self, token);
}
}

namespace source2rust::raw_sdk
{
thread_local unsigned call_depth = 0;
}

#ifdef _WIN32
#include "generated/windows.inc"
#else
#include "generated/linux.inc"
#endif

extern "C" const S2RExtensionApi* s2r_sdk_extension_api(uint32_t version)
{
    static const S2RExtensionApi api{sizeof(S2RExtensionApi), EXTENSION_ABI_VERSION, &Load, &Unload,
                                   &source2rust::raw_sdk::GetInterface, &Busy, &ClearPlugin};
    return version == EXTENSION_ABI_VERSION ? &api : nullptr;
}
