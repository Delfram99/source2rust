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

const RSEngineApi* engine = nullptr;
bool collection_scheduled = false;
const RSNativeConVarApi* native_convars = nullptr;
const RSNativePluginContextApi* plugin_context = nullptr;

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

bool Load(const RSHostApi* host)
{
    if (!host || host->version != static_cast<int>(API_VERSION))
        return false;

    auto* api = static_cast<const RSNativeEngineApi*>(host->get_interface("RSNativeEngineApi001", API_VERSION));
    if (!api || !api->get_global || !api->sdk_abi || std::strcmp(api->sdk_abi, RS_SDK_ABI) != 0)
    {
        host->log(LOG_ERROR, "SDK extension: host and extension were built against different SDK headers or the native engine service is missing");
        return false;
    }

#define RS_GLOBAL(variable) variable = static_cast<decltype(variable)>(api->get_global(#variable))
    RS_GLOBAL(g_pCVar);
    RS_GLOBAL(g_pSchemaSystem);
    RS_GLOBAL(g_pEngineServer);
    RS_GLOBAL(g_pNetworkServerService);
    RS_GLOBAL(g_pNetworkMessages);
    RS_GLOBAL(g_pNetworkSystem);
    RS_GLOBAL(g_pFullFileSystem);
    RS_GLOBAL(g_pResourceSystem);
    RS_GLOBAL(g_pGameResourceServiceServer);
    RS_GLOBAL(g_pSource2Server);
    RS_GLOBAL(g_pSource2GameClients);
    RS_GLOBAL(g_pSource2GameEntities);
    RS_GLOBAL(g_pEngineServiceMgr);
#undef RS_GLOBAL

    engine = static_cast<const RSEngineApi*>(host->get_interface("RSEngineApi", API_VERSION));
    if (engine && engine->query_interface)
    {
        g_pSource2ServerConfig = static_cast<ISource2ServerConfig*>(engine->query_interface("server", SOURCE2SERVERCONFIG_INTERFACE_VERSION));
        g_pGameTypes = static_cast<IGameTypes*>(engine->query_interface("engine", GAMETYPES_INTERFACE_VERSION));
        g_pResourceManifestRegistry = static_cast<IResourceManifestRegistry*>(engine->query_interface("engine", RESOURCEMANIFESTREGISTRY_INTERFACE_VERSION));
        g_pResourceHandleUtils = static_cast<IResourceHandleUtils*>(engine->query_interface("engine", RESOURCEHANDLEUTILS_INTERFACE_VERSION));
        g_pHostStateMgr = static_cast<IHostStateMgr*>(engine->query_interface("engine", HOSTSTATEMGR_INTERFACE_VERSION));
        g_pScriptManager = static_cast<IScriptManager*>(engine->query_interface("vscript", SCRIPTMANAGER_INTERFACE_VERSION));
        g_pLocalize = static_cast<ILocalize*>(engine->query_interface("localize", LOCALIZE_INTERFACE_VERSION));
        g_pFlattenedSerializers = static_cast<IFlattenedSerializers*>(engine->query_interface("networksystem", FLATTENEDSERIALIZERS_INTERFACE_VERSION));
    }

    plugin_context = static_cast<const RSNativePluginContextApi*>(api->get_global("RSNativePluginContextApi"));
    KHook::__exported__khook = static_cast<KHook::IKHook*>(api->get_global("KHook::IKHook/" RS_KHOOK_ABI));

    if constexpr (kBuiltinAdapters)
    {
        native_convars = static_cast<const RSNativeConVarApi*>(host->get_interface("RSNativeConVarApi001", API_VERSION));

        source2rust::raw_sdk::InitializeNetworkObservers(host, plugin_context);
        if (!source2rust::raw_sdk::Available("network_observer"))
            host->log(LOG_WARN, "SDK extension: network observers unavailable (native hook, scheduler or plugin context missing)");

        if (!source2rust::raw_sdk::Available("convar_callbacks"))
            host->log(LOG_WARN, "SDK extension: global ConVar callbacks unavailable (native ConVar service missing)");
    }

    if (kGeneratedListeners && !source2rust::raw_sdk::Available("callbacks"))
        host->log(LOG_WARN, "SDK extension: generated listeners unavailable (plugin context missing)");

    return true;
}

void Unload()
{
    source2rust::raw_sdk::ClearNativeHooks();
    if constexpr (kBuiltinAdapters)
        source2rust::raw_sdk::ShutdownNetworkObservers();

    callbacks.clear();
    plugin_context = nullptr;
    native_convars = nullptr;
    engine = nullptr;
    KHook::__exported__khook = nullptr;
}

void ClearPlugin(uintptr_t owner)
{
    source2rust::raw_sdk::ClearCallbacks(owner);
    source2rust::raw_sdk::CollectNativeHooks();

    if constexpr (kBuiltinAdapters)
        source2rust::raw_sdk::ClearPluginNetworkObservers(owner);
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

void ScheduleHookCollection() noexcept
{
    // Removing KHook registrations waits for in-flight calls, including a callback cancelling itself.
    // On plugin unload, ClearPlugin collects before the host discards that owner's frame tasks.
    if (!collection_scheduled)
        collection_scheduled = engine->next_frame(
            [](void*)
            {
                CollectNativeHooks();
                if constexpr (kBuiltinAdapters)
                    CollectNetworkObservers();
            },
            nullptr, [](void*) { collection_scheduled = false; });
}

bool Available(const char* service) noexcept
{
    const bool native_hooks = KHook::__exported__khook && engine && engine->next_frame;
    if (std::strcmp(service, "typed_hooks") == 0)
        return native_hooks && Available("callbacks");
    if (std::strcmp(service, "network_observer") == 0)
        return kBuiltinAdapters && native_hooks && NetworkObserversAvailable();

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

#include RS_BINDINGS_INCLUDE

extern "C" const RSExtensionApi* rs_sdk_extension_api(uint32_t version)
{
    static const RSExtensionApi api{sizeof(RSExtensionApi), EXTENSION_ABI_VERSION, &Load, &Unload, &source2rust::raw_sdk::GetInterface, &Busy, &ClearPlugin};

    return version == EXTENSION_ABI_VERSION ? &api : nullptr;
}
