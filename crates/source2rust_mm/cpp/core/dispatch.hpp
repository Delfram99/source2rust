#pragma once

#include "source2rust_ffi.hpp"

#include <vector>

namespace source2rust
{

struct ListenerCollector
{
    static constexpr int32_t kStackSize = 128;

    const void* callbacksStack[kStackSize];
    std::vector<const void*> callbacksHeap;
    const void** callbacks;
    int32_t total;

    explicit ListenerCollector(int32_t listenerId)
        : callbacks(callbacksStack),
          total(s2r_listener_collect(listenerId, callbacksStack, kStackSize))
    {
        if (total > kStackSize)
        {
            const int32_t capacity = total;
            callbacksHeap.resize(capacity);

            const int32_t collected = s2r_listener_collect(listenerId, callbacksHeap.data(), capacity);
            total = collected < capacity ? collected : capacity;
            callbacks = callbacksHeap.data();
        }
    }
};

template <typename Fn, typename... Args>
inline void S2RDispatchListeners(int32_t listenerId, Args... args)
{
    if (s2r_listener_count(listenerId) == 0)
        return;

    ListenerCollector listeners(listenerId);

    for (int32_t index = 0; index < listeners.total; ++index)
        reinterpret_cast<Fn>(listeners.callbacks[index])(args...);
}

}  // namespace source2rust
