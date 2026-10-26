// SPDX-License-Identifier: GPL-3.0-only
// KHook dispatch adapted from CounterStrikeSharp's src/core/dynamic_hook.cpp.
// Copyright Michael (Roflmuffin) Wilson and contributors. Modified for Source2Rust.

#include "native_functions.hpp"

#include "dispatch.hpp"
#include "logger.hpp"
#include "source2rust_ffi.hpp"

#include <khook.hpp>
#include <algorithm>
#include <array>
#include <atomic>
#include <cstring>
#include <map>
#include <limits>
#include <memory>
#include <thread>
#include <unordered_map>
#include <vector>

namespace source2rust::native_functions
{
namespace
{
std::thread::id g_GameThread;
thread_local unsigned g_DispatchDepth;

struct DispatchScope
{
    DispatchScope() { ++g_DispatchDepth; }
    ~DispatchScope() { --g_DispatchDepth; }
};

size_t TypeSize(S2RNativeType type)
{
    switch (type)
    {
        case S2RNativeType::Void:
            return 0;
        case S2RNativeType::Bool:
        case S2RNativeType::Int8:
        case S2RNativeType::UInt8:
            return 1;
        case S2RNativeType::Int16:
        case S2RNativeType::UInt16:
            return 2;
        case S2RNativeType::Int32:
        case S2RNativeType::UInt32:
        case S2RNativeType::Float32:
            return 4;
        case S2RNativeType::Int64:
        case S2RNativeType::UInt64:
        case S2RNativeType::Float64:
        case S2RNativeType::Pointer:
            return 8;
    }
    return 0;
}

template <size_t Size>
void CopyValue(void* to, void* from)
{
    std::memcpy(to, from, Size);
}

void DestroyValue(void*)
{
}

void* SaveReturnValue(S2RNativeType type, S2RNativeValue value, KHook::Action action, bool original = false, bool recall = false)
{
    const size_t size = TypeSize(type);
    void* copy = nullptr;
    switch (size)
    {
        case 1:
            copy = reinterpret_cast<void*>(&CopyValue<1>);
            break;
        case 2:
            copy = reinterpret_cast<void*>(&CopyValue<2>);
            break;
        case 4:
            copy = reinterpret_cast<void*>(&CopyValue<4>);
            break;
        case 8:
            copy = reinterpret_cast<void*>(&CopyValue<8>);
            break;
    }
    if (recall)
        return KHook::DoRecall(action, &value, size, copy, reinterpret_cast<void*>(&DestroyValue));
    KHook::SaveReturnValue(action, &value, size, copy, reinterpret_cast<void*>(&DestroyValue), original);
    return nullptr;
}

struct Subscription
{
    uint64_t id;
    uint64_t function;
    uintptr_t owner;
    bool post;
    void* instance;
    bool enabled = true;
    void* data;
    S2RNativeHookCallback callback;
    S2RNativeHookDrop release = nullptr;

    ~Subscription()
    {
        if (release)
        {
            ActivePluginScope active(owner);
            release(data);
        }
    }
};

using Subscribers = std::vector<std::shared_ptr<Subscription>>;

struct State
{
    enum Phase : uint32_t
    {
        Pre,
        Post,
        Original,
        Return,
        PhaseCount,
    };

    struct Installation
    {
        State* state;
        void* signature;
        KHook::HookID_t id = KHook::INVALID_HOOK;
        std::atomic<bool> enabled{true};
        std::atomic<bool> removed{false};

        explicit Installation(State* state)
            : state(state),
              signature(s2r_native_signature_create(state->types.data(), state->types.size(), state->result))
        {
        }

        ~Installation()
        {
            s2r_native_signature_destroy(signature);
        }
    };

    void* address;
    void** vtable = nullptr;
    size_t index = 0;
    std::vector<S2RNativeType> types;
    S2RNativeType result;
    void* signature;
    std::shared_ptr<Installation> hook;
    size_t references = 0;
    std::shared_ptr<const Subscribers> subscribers = std::make_shared<Subscribers>();

    State(void* address, const S2RNativeType* arguments, size_t count, S2RNativeType result)
        : address(address),
          result(result),
          signature(nullptr)
    {
        if (count)
            types.assign(arguments, arguments + count);
        signature = s2r_native_signature_create(arguments, count, result);
    }

    ~State()
    {
        s2r_native_signature_destroy(signature);
    }

    auto Key() const { return std::pair(reinterpret_cast<uintptr_t>(vtable ? static_cast<void*>(vtable + index) : address), vtable != nullptr); }

    S2RNativeValue Call(void* target, const S2RNativeValue* values)
    {
        std::array<void*, NATIVE_MAX_ARGUMENTS> arguments{};
        for (size_t i = 0; i < types.size(); ++i)
            arguments[i] = const_cast<S2RNativeValue*>(&values[i]);
        S2RNativeValue value{};
        s2r_native_signature_call(signature, target, &value, arguments.data());
        return value;
    }

    int32_t Dispatch(S2RNativeCall& frame)
    {
        // Native calls on engine workers still reach the original, but never enter a Rust plugin.
        if (std::this_thread::get_id() != g_GameThread || (frame.post && KHook::WasOriginalFunctionSkipped()))
            return HOOK_CONTINUE;
        // Copy the shared snapshot, not its vector. Unhooking during dispatch marks entries disabled.
        const auto snapshot = subscribers;
        const auto instance = types.empty() ? 0 : frame.arguments[0].bits;
        int32_t action = HOOK_CONTINUE;
        for (const auto& subscription : *snapshot)
        {
            if (!subscription->enabled || subscription->post != frame.post ||
                (subscription->instance && instance != reinterpret_cast<uintptr_t>(subscription->instance)))
                continue;
            ActivePluginScope active(subscription->owner);
            action = (std::max) (action, subscription->callback(subscription->data, &frame));
            if (action >= HOOK_STOP)
                break;
        }
        return action;
    }

    static void Removed(KHook::HookID_t)
    {
        KHook::GetContext<Installation>()->removed.store(true, std::memory_order_release);
    }

    static void InvokeHook(void* context, uint32_t phase, void* resultBuffer, void** arguments)
    {
        auto& installation = *static_cast<Installation*>(context);
        auto& state = *installation.state;
        S2RNativeValue value{};
        const size_t returnSize = TypeSize(state.result);
        const size_t resultSlotSize = state.result == S2RNativeType::Float32 ? 4 : 8;
        if (phase == Return)
        {
            if (auto* current = KHook::GetCurrentValuePtr(true); current && returnSize)
                std::memcpy(&value, current, returnSize);
            // This releases KHook's lock. Use only local copies after it: removal may now free the state.
            KHook::DestroyReturnValue();
        }
        else if (phase == Original)
        {
            s2r_native_signature_call(state.signature, KHook::GetOriginalFunction(), &value, arguments);
            SaveReturnValue(state.result, value, KHook::Action::Ignore, true);
        }
        else
        {
            std::array<S2RNativeValue, NATIVE_MAX_ARGUMENTS> values{};
            for (size_t i = 0; i < state.types.size(); ++i)
                std::memcpy(&values[i], arguments[i], TypeSize(state.types[i]));
            S2RNativeCall frame{values.data(), {}, phase == Post, false, false};
            if (frame.post && returnSize)
                if (auto* current = KHook::GetCurrentValuePtr())
                    std::memcpy(&frame.result, current, returnSize);

            const auto action = installation.enabled.load(std::memory_order_relaxed) ? state.Dispatch(frame) : HOOK_CONTINUE;
            const auto nativeAction = action >= HOOK_HANDLED ? KHook::Action::Supersede
                                      : frame.return_changed ? KHook::Action::Override
                                                             : KHook::Action::Ignore;
            if (!frame.post)
            {
                // Another installation may own KHook's return callback; keep our scope through Post with recall.
                DispatchScope scope;
                auto* next = SaveReturnValue(state.result, frame.result, nativeAction, false, true);
                state.Call(next, values.data());
            }
            else
                SaveReturnValue(state.result, frame.result, nativeAction);
        }
        // libffi requires an ffi_arg-sized result slot for integral scalar returns.
        if (returnSize)
            std::memcpy(resultBuffer, &value, resultSlotSize);
    }

    bool EnsureHook()
    {
        if (hook)
            return true;
        auto installation = std::make_shared<Installation>(this);
        if (!installation->signature)
            return false;
        std::array<void*, PhaseCount> callbacks{};
        for (uint32_t i = 0; i < callbacks.size(); ++i)
        {
            callbacks[i] = s2r_native_signature_closure(installation->signature, installation.get(), i, &InvokeHook);
            if (!callbacks[i])
                return false;
        }
#ifdef _WIN32
        const unsigned stackSize = 32 + (types.size() > 4 ? static_cast<unsigned>(types.size() - 4) * 8 : 0);
#else
        const unsigned stackSize = static_cast<unsigned>(types.size()) * 8;
#endif
        installation->id = vtable
            ? KHook::SetupVirtualHook(vtable, static_cast<int>(index), installation.get(), reinterpret_cast<void*>(&Removed),
                                     callbacks[Pre], callbacks[Post], callbacks[Return], callbacks[Original], stackSize, true)
            : KHook::SetupHook(address, installation.get(), reinterpret_cast<void*>(&Removed), callbacks[Pre], callbacks[Post],
                               callbacks[Return], callbacks[Original], stackSize, true);
        if (installation->id == KHook::INVALID_HOOK)
            return false;
        hook = std::move(installation);
        return true;
    }
};

struct Function
{
    uintptr_t owner;
    std::shared_ptr<State> state;
    void* instance;
};

struct Retired
{
    std::shared_ptr<State> state;
    std::shared_ptr<State::Installation> installation;
};

uint64_t g_NextHandle = 0;
uintptr_t g_UnloadingPlugin = 0;
std::unordered_map<uint64_t, Function> g_Functions;
std::map<std::pair<uintptr_t, bool>, std::shared_ptr<State>> g_States;
std::vector<Retired> g_Retired;

void Retire(const std::shared_ptr<State>& state)
{
    if (!state->hook)
        return;
    g_Retired.push_back({state, state->hook});
    auto installation = std::move(state->hook);
    installation->enabled.store(false, std::memory_order_relaxed);
    KHook::RemoveHook(installation->id, true);
}

Function* Find(uint64_t handle)
{
    const auto it = g_Functions.find(handle);
    return it != g_Functions.end() && it->second.owner == s2r_plugin_get_active() ? &it->second : nullptr;
}

template <typename Predicate>
void RemoveSubscribers(const std::shared_ptr<State>& state, Predicate predicate)
{
    const auto snapshot = state->subscribers;
    if (std::none_of(snapshot->begin(), snapshot->end(), predicate))
        return;
    auto next = std::make_shared<Subscribers>();
    next->reserve(snapshot->size());
    for (const auto& subscription : *snapshot)
        if (predicate(subscription))
            subscription->enabled = false;
        else
            next->push_back(subscription);
    state->subscribers = std::move(next);
    if (state->subscribers->empty())
        Retire(state);
}

}  // namespace

bool Dispatching()
{
    return g_DispatchDepth != 0;
}

static uint64_t CreateFunction(void* address, const S2RNativeType* arguments, size_t count, S2RNativeType result,
                               void** vtable, size_t index, void* instance)
{
    const auto owner = s2r_plugin_get_active();
    if (!s2r_plugin_can_register(owner) || owner == g_UnloadingPlugin || !address || count > NATIVE_MAX_ARGUMENTS || (count && !arguments) ||
        static_cast<uint32_t>(result) > static_cast<uint32_t>(S2RNativeType::Pointer))
        return 0;
    for (size_t i = 0; i < count; ++i)
        if (arguments[i] == S2RNativeType::Void || !TypeSize(arguments[i]))
            return 0;
    try
    {
        const auto key = std::pair(reinterpret_cast<uintptr_t>(vtable ? static_cast<void*>(vtable + index) : address), vtable != nullptr);
        auto it = g_States.find(key);
        std::shared_ptr<State> state;
        if (it != g_States.end())
        {
            state = it->second;
            if (state->result != result || state->types.size() != count ||
                (count && !std::equal(state->types.begin(), state->types.end(), arguments)))
                return 0;
        }
        else
        {
            state = std::make_shared<State>(address, arguments, count, result);
            state->vtable = vtable;
            state->index = index;
            if (!state->signature)
                return 0;
            g_States.emplace(key, state);
        }
        const auto handle = ++g_NextHandle;
        g_Functions.emplace(handle, Function{owner, state, instance});
        ++state->references;
        return handle;
    }
    catch (const std::exception& error)
    {
        logger::Write(LOG_ERROR, error.what());
        return 0;
    }
}

uint64_t Create(void* address, const S2RNativeType* arguments, size_t count, S2RNativeType result)
{
    return CreateFunction(address, arguments, count, result, nullptr, 0, nullptr);
}

uint64_t CreateVirtual(void** vtable, size_t index, void* instance, const S2RNativeType* arguments, size_t count, S2RNativeType result)
{
    if (!vtable || index > static_cast<size_t>((std::numeric_limits<int>::max)()) ||
        count == 0 || !arguments || arguments[0] != S2RNativeType::Pointer)
        return 0;
    return CreateFunction(vtable[index], arguments, count, result, vtable, index, instance);
}

void Close(uint64_t handle)
{
    auto* function = Find(handle);
    if (!function)
        return;
    auto state = function->state;
    g_Functions.erase(handle);
    --state->references;
    if (state->references == 0)
    {
        g_States.erase(state->Key());
        Retire(state);
    }
    // Remove ownership before releasing captures: destructors can close handles or create new functions.
    RemoveSubscribers(state,
                      [handle](const auto& subscription)
                      {
                          return subscription->function == handle;
                      });
}

bool Invoke(uint64_t handle, const S2RNativeValue* arguments, S2RNativeValue* result, bool bypass)
{
    auto* function = Find(handle);
    if (!function || !result || (!arguments && !function->state->types.empty()))
        return false;
    const auto state = function->state;
    if (function->instance && arguments[0].bits != reinterpret_cast<uintptr_t>(function->instance))
        return false;
    void* target = state->vtable
        ? (bypass ? KHook::FindOriginalVirtual(state->vtable, static_cast<int>(state->index)) : state->vtable[state->index])
        : (bypass ? KHook::FindOriginal(state->address) : state->address);
    *result = state->Call(target, arguments);
    return true;
}

uint64_t Hook(uint64_t handle, bool post, void* data, S2RNativeHookCallback callback, S2RNativeHookDrop release)
{
    auto* function = Find(handle);
    if (!function || !s2r_plugin_can_register(function->owner) || function->owner == g_UnloadingPlugin || !callback || !release)
        return 0;
    try
    {
        auto& state = *function->state;
        if (!state.EnsureHook())
            return 0;
        const auto id = ++g_NextHandle;
        auto subscription = std::make_shared<Subscription>(Subscription{id, handle, function->owner, post, function->instance, true, data, callback, nullptr});
        auto next = std::make_shared<Subscribers>(*state.subscribers);
        next->push_back(subscription);
        // Ownership transfers only after all fallible work has completed.
        subscription->release = release;
        state.subscribers = std::move(next);
        return id;
    }
    catch (const std::exception& error)
    {
        logger::Write(LOG_ERROR, error.what());
        return 0;
    }
}

bool Unhook(uint64_t id)
{
    const auto owner = s2r_plugin_get_active();
    for (auto& [address, state] : g_States)
    {
        const auto matches = [id, owner](const auto& subscription)
        {
            return subscription->id == id && subscription->owner == owner;
        };
        if (std::any_of(state->subscribers->begin(), state->subscribers->end(), matches))
        {
            // Keep the state alive across reentrant capture destruction.
            const auto current = state;
            RemoveSubscribers(current, matches);
            return true;
        }
    }
    return false;
}

void ClearPlugin(uintptr_t owner)
{
    ActivePluginScope active(owner);
    // Capture destructors must not recreate registrations while their library is unloading.
    g_UnloadingPlugin = owner;
    std::vector<uint64_t> handles;
    for (const auto& [id, function] : g_Functions)
        if (function.owner == owner)
            handles.push_back(id);
    for (const auto handle : handles)
        Close(handle);
    // Unload runs outside plugin callbacks. Wait before the plugin's code can be unmapped.
    for (const auto& retired : g_Retired)
        KHook::RemoveHook(retired.installation->id, false);
    CollectRetired();
    g_UnloadingPlugin = 0;
}

void Initialize()
{
    g_GameThread = std::this_thread::get_id();
}

void CollectRetired()
{
    std::erase_if(g_Retired,
                  [](const auto& retired)
                  {
                      return retired.installation->removed.load(std::memory_order_acquire);
                  });
}

void Shutdown()
{
    for (const auto& retired : g_Retired)
        KHook::RemoveHook(retired.installation->id, false);
    g_Retired.clear();
}
}  // namespace source2rust::native_functions
