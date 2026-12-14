#pragma once

#include "source2rust_ffi.hpp"

#include <cstddef>
#include <cstdint>
#include <cstring>
#include <vector>

namespace source2rust
{

struct ListenerCollector
{
    static constexpr std::size_t kStackSize = 128;

    const void* callbacksStack[kStackSize];
    std::uintptr_t ownersStack[kStackSize];
    std::vector<const void*> callbacksHeap;
    std::vector<std::uintptr_t> ownersHeap;
    const void* const* callbacks;
    const std::uintptr_t* owners;
    std::size_t total;

    explicit ListenerCollector(int32_t listenerId) : callbacks(callbacksStack), owners(ownersStack), total(rs_listener_collect(listenerId, callbacksStack, ownersStack, kStackSize))
    {
        if (total > kStackSize)
        {
            const std::size_t capacity = total;
            callbacksHeap.resize(capacity);
            ownersHeap.resize(capacity);

            const std::size_t collected = rs_listener_collect(listenerId, callbacksHeap.data(), ownersHeap.data(), capacity);
            total = collected < capacity ? collected : capacity;
            callbacks = callbacksHeap.data();
            owners = ownersHeap.data();
        }
    }

    template <typename Fn>
    Fn Callback(std::size_t index) const
    {
        // The Linux release toolchain uses libstdc++ 10, which lacks std::bit_cast.
        static_assert(sizeof(Fn) == sizeof(callbacks[index]));
        Fn callback;
        std::memcpy(&callback, &callbacks[index], sizeof(callback));
        return callback;
    }
};

class ActivePluginScope
{
public:
    explicit ActivePluginScope(std::uintptr_t pluginId) : m_Previous(rs_plugin_set_active(pluginId))
    {
    }

    ~ActivePluginScope()
    {
        rs_plugin_set_active(m_Previous);
    }

    ActivePluginScope(const ActivePluginScope&) = delete;
    ActivePluginScope& operator=(const ActivePluginScope&) = delete;

private:
    std::uintptr_t m_Previous;
};

template <typename Fn, typename... Args>
inline void RSDispatchListeners(int32_t listenerId, Args... args)
{
    if (rs_listener_count(listenerId) == 0)
        return;

    ListenerCollector listeners(listenerId);

    for (std::size_t index = 0; index < listeners.total; ++index)
    {
        ActivePluginScope scope(listeners.owners[index]);
        listeners.Callback<Fn>(index)(args...);
    }
}

template <typename Fn, typename... Args>
inline int32_t RSDispatchHook(int32_t listenerId, Args... args)
{
    if (rs_listener_count(listenerId) == 0)
        return HOOK_CONTINUE;

    ListenerCollector listeners(listenerId);
    int32_t result = HOOK_CONTINUE;
    for (std::size_t index = 0; index < listeners.total; ++index)
    {
        ActivePluginScope scope(listeners.owners[index]);
        const int32_t action = listeners.Callback<Fn>(index)(args...);
        if (action > result)
            result = action;
        if (action == HOOK_STOP)
            break;
    }
    return result;
}

}  // namespace source2rust
