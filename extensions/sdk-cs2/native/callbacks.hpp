#pragma once

#include "bridge.hpp"

#include <cstdint>
#include <memory>
#include <thread>
#include <type_traits>
#include <utility>
#include <atomic>
#include <mutex>
#include <condition_variable>

namespace source2rust::raw_sdk
{
struct CallbackCall
{
    void (*invoke)(void*);
    void* data;
};

class Callback : public std::enable_shared_from_this<Callback>
{
public:
    Callback(void* data, void (*release)(void*), bool any_thread = false) : m_Data(data), m_Release(release), m_Thread(std::this_thread::get_id()), m_AnyThread(any_thread)
    {
    }

    virtual ~Callback() = default;
    virtual void Attach() = 0;
    virtual void Detach() noexcept = 0;

    void* Data() const
    {
        return m_Data;
    }

    void Close() noexcept;
    void Invoke(const CallbackCall& call);

    bool Active() const
    {
        return m_Active;
    }

    template <class F>
    void Dispatch(F&& invoke) const
    {
        DispatchCall([](void* data) { (*static_cast<std::remove_reference_t<F>*>(data))(); }, std::addressof(invoke));
    }

private:
    friend uint64_t Subscribe(std::shared_ptr<Callback> callback);
    friend bool Unsubscribe(uint64_t token);
    friend void ClearCallbacks(uintptr_t owner) noexcept;

    void DispatchCall(void (*invoke)(void*), void* data) const;
    void Release();

    void* m_Data;
    void (*m_Release)(void*);
    std::thread::id m_Thread;
    uintptr_t m_Owner = 0;
    uint64_t m_Token = 0;
    unsigned m_Depth = 0;

    std::atomic<bool> m_Active{false};
    bool m_Attached = false;
    bool m_Owned = false;
    const bool m_AnyThread;
    mutable std::mutex m_WorkerMutex;
    mutable std::condition_variable m_WorkerDone;
    mutable unsigned m_Workers = 0;
};

// On success the registration owns data. The native owner must outlive it.
uint64_t Subscribe(std::shared_ptr<Callback> callback);
bool Unsubscribe(uint64_t token);
void ClearCallbacks(uintptr_t owner) noexcept;
}  // namespace source2rust::raw_sdk
