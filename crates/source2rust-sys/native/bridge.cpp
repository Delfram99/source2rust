#include "bridge.hpp"
#include "adapters.hpp"
#include "rust_abi.hpp"
#include "rust_abi_layout.inl"
#include "sdk_abi.hpp"
#include "sdk_bindings.hpp"
#include "callbacks.hpp"
#include "hooks.hpp"
#include "network_observer.hpp"

#include <interfaces/interfaces.h>

#include <algorithm>
#include <cstring>
#include <memory>
#include <unordered_map>
#include <stdexcept>

namespace KHook
{
IKHook* __exported__khook = nullptr;
}

namespace
{
struct ConVarCallback
{
    source2rust::sdk_adapters::ConVarChangeCallback call;
    void* data;
    source2rust::sdk_adapters::CallbackDrop release;
};

const S2RNativeConVarApi* native_convars = nullptr;
const S2RNativePluginContextApi* plugin_context = nullptr;

std::unordered_map<uint64_t, std::shared_ptr<source2rust::raw_sdk::Callback>> callbacks;
uint64_t next_callback = 0;

void InvokeCallback(void* data)
{
    const auto* call = static_cast<const source2rust::raw_sdk::CallbackCall*>(data);
    call->invoke(call->data);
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
    if (!api || !api->get_global || !api->sdk_abi || std::strcmp(api->sdk_abi, S2R_SDK_ABI) != 0)
    {
        host->log(LOG_ERROR, "SDK extension: host and extension were built against different SDK headers or the native engine service is missing");
        return false;
    }

#define S2R_GLOBAL(variable) variable = static_cast<decltype(variable)>(api->get_global(#variable))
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

    const auto* engine = static_cast<const S2REngineApi*>(host->get_interface("S2REngineApi", API_VERSION));
    if (engine && engine->query_interface)
    {
        g_pSource2Server = static_cast<ISource2Server*>(engine->query_interface("server", SOURCE2SERVER_INTERFACE_VERSION));
        g_pSource2GameClients = static_cast<ISource2GameClients*>(engine->query_interface("server", SOURCE2GAMECLIENTS_INTERFACE_VERSION));
        g_pSource2GameEntities = static_cast<ISource2GameEntities*>(engine->query_interface("server", SOURCE2GAMEENTITIES_INTERFACE_VERSION));
        g_pSource2ServerConfig = static_cast<ISource2ServerConfig*>(engine->query_interface("server", SOURCE2SERVERCONFIG_INTERFACE_VERSION));
        g_pGameTypes = static_cast<IGameTypes*>(engine->query_interface("engine", GAMETYPES_INTERFACE_VERSION));
        g_pResourceManifestRegistry = static_cast<IResourceManifestRegistry*>(engine->query_interface("engine", RESOURCEMANIFESTREGISTRY_INTERFACE_VERSION));
        g_pResourceHandleUtils = static_cast<IResourceHandleUtils*>(engine->query_interface("engine", RESOURCEHANDLEUTILS_INTERFACE_VERSION));
        g_pEngineServiceMgr = static_cast<IEngineServiceMgr*>(engine->query_interface("engine", ENGINESERVICEMGR_INTERFACE_VERSION));
        g_pHostStateMgr = static_cast<IHostStateMgr*>(engine->query_interface("engine", HOSTSTATEMGR_INTERFACE_VERSION));
        g_pScriptManager = static_cast<IScriptManager*>(engine->query_interface("vscript", SCRIPTMANAGER_INTERFACE_VERSION));
        g_pLocalize = static_cast<ILocalize*>(engine->query_interface("localize", LOCALIZE_INTERFACE_VERSION));
        g_pFlattenedSerializers = static_cast<IFlattenedSerializers*>(engine->query_interface("networksystem", FLATTENEDSERIALIZERS_INTERFACE_VERSION));
    }

    plugin_context = static_cast<const S2RNativePluginContextApi*>(api->get_global("S2RNativePluginContextApi"));
    KHook::__exported__khook = static_cast<KHook::IKHook*>(api->get_global("KHook::IKHook/" S2R_KHOOK_ABI));

    if constexpr (kBuiltinAdapters)
    {
        native_convars = static_cast<const S2RNativeConVarApi*>(host->get_interface("S2RNativeConVarApi001", API_VERSION));

        if (!source2rust::raw_sdk::InitializeNetworkObservers(host, api))
            host->log(LOG_WARN, "SDK extension: network observers unavailable (KHook or timers missing)");

        if (!source2rust::raw_sdk::Available("convar_callbacks"))
            host->log(LOG_WARN, "SDK extension: global ConVar callbacks unavailable (native ConVar service missing)");
    }

    if (kGeneratedListeners && !source2rust::raw_sdk::Available("callbacks"))
        host->log(LOG_WARN, "SDK extension: generated listeners unavailable (plugin context missing)");

    return true;
}

void Unload()
{
    source2rust::raw_sdk::NativeHooks().clear();
    if constexpr (kBuiltinAdapters)
        source2rust::raw_sdk::ShutdownNetworkObservers();

    callbacks.clear();
    plugin_context = nullptr;
    native_convars = nullptr;
    KHook::__exported__khook = nullptr;
}

void ClearPlugin(uintptr_t owner)
{
    source2rust::raw_sdk::ClearCallbacks(owner);
    source2rust::raw_sdk::CollectNativeHooks();

    if constexpr (kBuiltinAdapters)
        source2rust::raw_sdk::CollectNetworkObservers();
}

bool Busy()
{
    return source2rust::raw_sdk::Dispatching();
}
}  // namespace

namespace source2rust::sdk_adapters
{
uintptr_t ICvar_InstallGlobalChangeCallback(ICvar* self, ConVarChangeCallback callback, void* data, CallbackDrop release)
{
    if (!native_convars || !native_convars->hook_global || !self || !callback || !release)
        return 0;

    auto context = std::make_unique<ConVarCallback>(ConVarCallback{callback, data, release});
    const auto token = native_convars->hook_global(self, &ConVarChanged, context.get(), &DropConVarCallback);
    if (token)
        context.release();

    return token;
}

bool ICvar_RemoveGlobalChangeCallback(ICvar* self, uintptr_t token)
{
    return native_convars && native_convars->unhook && native_convars->unhook(self, token);
}
}  // namespace source2rust::sdk_adapters

namespace source2rust::raw_sdk
{
thread_local unsigned call_depth = 0;

bool Available(const char* service) noexcept
{
    if (std::strcmp(service, "typed_hooks") == 0)
        return KHook::__exported__khook && Available("callbacks");
    if (std::strcmp(service, "network_observer") == 0)
        return kBuiltinAdapters && NetworkObserversAvailable();

    if (std::strcmp(service, "callbacks") == 0)
        return plugin_context && plugin_context->active && plugin_context->can_register && plugin_context->invoke;

    if (std::strcmp(service, "convar_callbacks") == 0)
        return native_convars && native_convars->hook_global && native_convars->unhook;

    return false;
}

uint64_t Subscribe(std::shared_ptr<Callback> callback)
{
    if (!Available("callbacks") || !callback->m_Release || next_callback == UINT64_MAX)
        return 0;

    const auto owner = plugin_context->active();
    if (!plugin_context->can_register(owner))
        return 0;

    const auto token = ++next_callback;
    callbacks.emplace(token, callback);

    callback->m_Token = token;
    callback->m_Owner = owner;
    callback->m_Attached = true;

    try
    {
        callback->Attach();
        callback->m_Active = true;
        callback->m_Owned = true;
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
    if (plugin_context->active() != callback->m_Owner)
        throw std::logic_error("subscription belongs to another plugin");

    if (!callback->Active())
        return false;

    callback->Close();
    return true;
}

void ClearCallbacks(uintptr_t owner) noexcept
{
    while (true)
    {
        const auto found = std::find_if(callbacks.begin(), callbacks.end(), [owner](const auto& entry) { return entry.second->m_Owner == owner; });
        if (found == callbacks.end())
            return;

        auto callback = found->second;
        callback->Close();
    }
}

void Callback::Close() noexcept
{
    CallScope scope;

    m_Active = false;
    if (std::exchange(m_Attached, false))
        Detach();

    {
        std::unique_lock lock(m_WorkerMutex);
        m_WorkerDone.wait(lock, [&] { return m_Workers == 0; });
    }

    callbacks.erase(m_Token);

    if (!m_Depth)
        Release();
}

void Callback::Release()
{
    if (m_Owned)
    {
        m_Owned = false;
        auto* data = std::exchange(m_Data, nullptr);
        plugin_context->invoke(m_Owner, m_Release, data);
    }
}

void Callback::DispatchCall(void (*invoke)(void*), void* data) const
{
    if (!Active())
        return;

    const auto keep_alive = shared_from_this();
    CallScope scope;

    if (std::this_thread::get_id() != m_Thread)
    {
        if (!m_AnyThread)
            return;
        {
            std::lock_guard lock(m_WorkerMutex);
            if (!Active())
                return;
            ++m_Workers;
        }

        struct WorkerScope
        {
            const Callback* owner;

            ~WorkerScope()
            {
                std::lock_guard lock(owner->m_WorkerMutex);
                if (!--owner->m_Workers)
                    owner->m_WorkerDone.notify_all();
            }
        } worker{this};

        invoke(data);
        return;
    }

    const CallbackCall call{invoke, data};
    const_cast<Callback*>(this)->Invoke(call);
}

void Callback::Invoke(const CallbackCall& call)
{
    if (!m_Active)
        return;

    ++m_Depth;
    try
    {
        plugin_context->invoke(m_Owner, &InvokeCallback, const_cast<CallbackCall*>(&call));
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
}  // namespace source2rust::raw_sdk

#include S2R_BINDINGS_INCLUDE

extern "C" const S2RExtensionApi* s2r_sdk_extension_api(uint32_t version)
{
    static const S2RExtensionApi api{sizeof(S2RExtensionApi), EXTENSION_ABI_VERSION, &Load, &Unload, &source2rust::raw_sdk::GetInterface, &Busy, &ClearPlugin};

    return version == EXTENSION_ABI_VERSION ? &api : nullptr;
}
