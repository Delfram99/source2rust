#include "bridge.hpp"
#include "adapters.hpp"
#include "rust_abi.hpp"
#include "rust_abi_layout.inl"
#include "sdk_abi.hpp"
#include "callbacks.hpp"
#include "network_observer.hpp"
#include <khook.hpp>
#include <interfaces/interfaces.h>
#include <cstring>
#include <memory>
#include <unordered_map>

namespace
{
struct ConVarCallback
{
    source2rust::sdk_adapters::ConVarChangeCallback call;
    void* data;
    source2rust::sdk_adapters::CallbackDrop release;
};

const S2RNativeConVarApi* native_convars = nullptr;
const S2RNativeFunctionApi* native_functions = nullptr;
std::unordered_map<uint64_t, std::shared_ptr<source2rust::raw_sdk::Callback>> callbacks;
uint64_t next_callback = 0;

int32_t InvokeCallback(void* data, S2RNativeCall* arguments)
{
    auto callback = *static_cast<std::shared_ptr<source2rust::raw_sdk::Callback>*>(data);
    const auto* call = reinterpret_cast<const source2rust::raw_sdk::CallbackCall*>(arguments->arguments[1].bits);
    callback->Invoke(*call);
    return HOOK_HANDLED;
}

void DropCallback(void* data)
{
    source2rust::raw_sdk::CallScope scope;
    std::unique_ptr<std::shared_ptr<source2rust::raw_sdk::Callback>> callback(
        static_cast<std::shared_ptr<source2rust::raw_sdk::Callback>*>(data));
    (*callback)->Close();
}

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
    native_functions = static_cast<const S2RNativeFunctionApi*>(host->get_interface("S2RNativeFunctionApi", API_VERSION));
    if (!native_functions || !native_functions->create_virtual || !native_functions->close || !native_functions->hook || !native_functions->unhook)
        return false;
    return source2rust::raw_sdk::InitializeNetworkObservers(host, api);
}

void Unload()
{
    source2rust::raw_sdk::ShutdownNetworkObservers();
    native_functions = nullptr;
    native_convars = nullptr;
}
void ClearPlugin(uintptr_t) { source2rust::raw_sdk::CollectNetworkObservers(); }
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

uint64_t Subscribe(std::shared_ptr<Callback> callback)
{
    if (!native_functions || !callback->m_Release || next_callback == UINT64_MAX)
        return 0;
    const auto token = ++next_callback;
    auto* gateway = callback->Gateway();
    const S2RNativeType arguments[]{S2RNativeType::Pointer, S2RNativeType::Pointer};
    const auto function = native_functions->create_virtual(*reinterpret_cast<void***>(gateway),
        KHook::GetVtableIndex(&CallbackGateway::Run), gateway, arguments, 2, S2RNativeType::Void);
    if (!function)
        return 0;
    struct FunctionGuard
    {
        uint64_t function;
        ~FunctionGuard() { if (function) native_functions->close(function); }
    } guard{function};
    auto retained = std::make_unique<std::shared_ptr<Callback>>(callback);
    callback->m_Token = token;
    callbacks.emplace(token, callback);
    callback->m_Hook = native_functions->hook(function, false, retained.get(), &InvokeCallback, &DropCallback);
    if (!callback->m_Hook)
    {
        callbacks.erase(token);
        return 0;
    }
    retained.release();
    callback->m_Attached = true;
    try
    {
        callback->Attach();
        callback->m_Owned = true;
        callback->m_Active = true;
        callback->m_Function = function;
        guard.function = 0;
        return token;
    }
    catch (...)
    {
        callback->Close();
        throw;
    }
}

bool Unsubscribe(uint64_t token)
{
    const auto found = callbacks.find(token);
    if (found == callbacks.end())
        return false;
    auto callback = found->second;
    if (!native_functions->unhook(callback->Hook()))
        return false;
    callback->Close();
    return true;
}

void Callback::Close() noexcept
{
    CallScope scope;
    if (!m_Attached)
        return;
    m_Active = false;
    m_Attached = false;
    Detach();
    callbacks.erase(m_Token);
    if (m_Function)
        native_functions->close(std::exchange(m_Function, 0));
    if (!m_Depth)
        Release();
}

void Callback::Release()
{
    if (m_Owned)
    {
        m_Owned = false;
        auto* data = std::exchange(m_Data, nullptr);
        m_Release(data);
    }
}

void Callback::DispatchCall(void (*invoke)(void*), void* data) const
{
    if (std::this_thread::get_id() != m_Thread || !m_Active)
        return;
    const auto keep_alive = shared_from_this();
    CallScope scope;
    const CallbackCall call{invoke, data};
    // Volatile prevents devirtualization: the host patches this vtable slot.
    auto* volatile gateway = Gateway();
    gateway->Run(&call);
}

void Callback::Invoke(const CallbackCall& call)
{
    if (!m_Active)
        return;
    ++m_Depth;
    try
    {
        call.invoke(call.data);
    }
    catch (...)
    {
        if (!--m_Depth && !m_Active)
            Release();
        throw;
    }
    if (!--m_Depth && !m_Active)
        Release();
}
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
