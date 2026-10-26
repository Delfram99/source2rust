#pragma once

#include "bridge.hpp"
#include <cstdint>
#include <memory>
#include <thread>
#include <type_traits>
#include <utility>

namespace source2rust::raw_sdk
{
struct CallbackCall
{
    void (*invoke)(void*);
    void* data;
};

// The host hooks this fixed signature to enter the owning plugin's context.
// The empty original remains callable while installation/removal is pending.
class CallbackGateway
{
public:
    virtual void Run(const CallbackCall*) {}
};

class Callback : public std::enable_shared_from_this<Callback>
{
public:
    Callback(void* data, void (*release)(void*)) : m_Data(data), m_Release(release), m_Thread(std::this_thread::get_id()) {}
    virtual ~Callback() = default;
    virtual void Attach() = 0;
    virtual void Detach() noexcept = 0;

    void* Data() const { return m_Data; }
    void Close() noexcept;
    void Invoke(const CallbackCall& call);
    CallbackGateway* Gateway() const { return &m_Gateway; }
    uint64_t Hook() const { return m_Hook; }
    template<class F> void Dispatch(F&& invoke) const
    {
        DispatchCall([](void* data) { (*static_cast<std::remove_reference_t<F>*>(data))(); }, std::addressof(invoke));
    }

private:
    friend uint64_t Subscribe(std::shared_ptr<Callback> callback);
    void DispatchCall(void (*invoke)(void*), void* data) const;
    void Release();
    void* m_Data;
    void (*m_Release)(void*);
    std::thread::id m_Thread;
    mutable CallbackGateway m_Gateway;
    uint64_t m_Token = 0;
    uint64_t m_Hook = 0;
    uint64_t m_Function = 0;
    unsigned m_Depth = 0;
    bool m_Active = false;
    bool m_Attached = false;
    bool m_Owned = false;
};

// On success the registration owns data. The native owner must outlive it.
uint64_t Subscribe(std::shared_ptr<Callback> callback);
bool Unsubscribe(uint64_t token);
}
