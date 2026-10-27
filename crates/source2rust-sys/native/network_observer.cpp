#include "network_observer.hpp"
#include "adapters.hpp"
#include "bridge.hpp"
#include "rust_abi.hpp"
#include "sdk_abi.hpp"
#include <khook.hpp>
#include <google/protobuf/message.h>
#include <atomic>
#include <chrono>
#include <deque>
#include <mutex>
#include <thread>
#include <unordered_map>

namespace KHook { IKHook* __exported__khook = nullptr; }

namespace source2rust::raw_sdk
{
namespace
{
using namespace sdk_adapters;

const S2RTimerApi* timers = nullptr;
uint64_t next_token = 0;

template<class T, class... Args>
class ObserverHook : public KHook::Virtual<T, bool, Args...>
{
    using Base = KHook::Virtual<T, bool, Args...>;
public:
    using Base::Base;

    bool Installed()
    {
        std::lock_guard lock(this->_hooks_stored);
        return !this->_addr_hook_ids.empty();
    }

    void Stop()
    {
        this->ClearHooks();
        KHook::HookID_t id = KHook::INVALID_HOOK;
        {
            std::lock_guard lock(this->_hooks_stored);
            if (!this->_addr_hook_ids.empty())
                id = this->_addr_hook_ids.begin()->second;
        }
        if (id != KHook::INVALID_HOOK)
            KHook::RemoveHook(id, true);
    }
};

struct Event
{
    int slot;
    int message;
    bool outgoing;
    int buffer;
    uint64_t time_ns;
    bool worker;
    std::string name;
    std::vector<uint8_t> payload;

    size_t Bytes() const { return sizeof(Event) + name.size() + 1 + payload.size(); }
};

class Observer
{
public:
    Observer(uint32_t max_events, uint32_t max_bytes, NetworkObserverCallback callback, void* data, CallbackDrop release)
        : m_MaxEvents(max_events), m_MaxBytes(max_bytes), m_Callback(callback), m_Data(data), m_Release(release),
          m_Thread(std::this_thread::get_id()),
          m_Incoming(&INetworkMessageProcessingPreFilter::FilterMessage, this, &Observer::Incoming, nullptr),
          m_Outgoing(&CServerSideClientBase::SendNetMessage, this, &Observer::Outgoing, nullptr) {}

    bool Attach(CServerSideClientBase* sample, bool incoming, bool outgoing)
    {
        if (incoming)
            m_Incoming.AddGlobal(static_cast<INetworkMessageProcessingPreFilter*>(sample));
        if (outgoing)
            m_Outgoing.AddGlobal(sample);
        return (!incoming || m_Incoming.Installed()) && (!outgoing || m_Outgoing.Installed());
    }

    void Activate(uintptr_t timer)
    {
        m_Timer = timer;
        m_Owned = true;
        m_Active.store(true, std::memory_order_release);
    }

    void Stop()
    {
        if (m_Stopped)
            return;
        m_Stopped = true;
        m_Active.store(false, std::memory_order_release);
        m_Incoming.Stop();
        m_Outgoing.Stop();
        std::lock_guard lock(m_Mutex);
        m_Queue.clear();
        m_Bytes = 0;
    }

    void Release()
    {
        Stop();
        if (std::exchange(m_Owned, false))
        {
            m_Callback = nullptr;
            auto release = std::exchange(m_Release, nullptr);
            release(std::exchange(m_Data, nullptr));
        }
    }

    bool Retired() { return m_Stopped && !m_Owned && !m_Incoming.Installed() && !m_Outgoing.Installed(); }
    uintptr_t Timer() const { return m_Timer; }
    uint64_t Dropped() const { return m_Dropped.load(std::memory_order_relaxed); }

    bool Drain()
    {
        CallScope scope;
        size_t count;
        {
            std::lock_guard lock(m_Mutex);
            count = (std::min)(m_Queue.size(), size_t{256});
        }
        for (size_t i = 0; i < count && m_Active.load(std::memory_order_acquire); ++i)
        {
            Event event;
            {
                std::lock_guard lock(m_Mutex);
                if (m_Queue.empty())
                    break;
                m_Bytes -= m_Queue.front().Bytes();
                event = std::move(m_Queue.front());
                m_Queue.pop_front();
            }
            m_Callback(m_Data, event.slot, event.message, event.outgoing, event.buffer, event.time_ns, event.worker,
                event.name.c_str(), event.payload.data(), event.payload.size(), Dropped());
        }
        return m_Active.load(std::memory_order_acquire);
    }

private:
    KHook::Return<bool> Incoming(INetworkMessageProcessingPreFilter* client, const CNetMessage* message, INetChannel*)
    {
        Capture(static_cast<CServerSideClientBase*>(client), message, false, BUF_DEFAULT);
        return {KHook::Action::Ignore, false};
    }

    KHook::Return<bool> Outgoing(CServerSideClientBase* client, const CNetMessage* message, NetChannelBufType_t buffer)
    {
        Capture(client, message, true, buffer);
        return {KHook::Action::Ignore, false};
    }

    void Capture(CServerSideClientBase* client, const CNetMessage* message, bool outgoing, int buffer) noexcept
    {
        if (!m_Active.load(std::memory_order_acquire))
            return;
        try
        {
            std::unique_lock lock(m_Mutex, std::try_to_lock);
            if (!lock.owns_lock())
            {
                ++m_Dropped;
                return;
            }
            if (!m_Active.load(std::memory_order_acquire))
                return;
            if (!message || m_Queue.size() >= m_MaxEvents)
            {
                ++m_Dropped;
                return;
            }
            const auto* proto = static_cast<const google::protobuf::Message*>(message->AsProto());
            const char* name = message->GetName();
            size_t name_size = 0;
            if (name)
                while (name_size < 256 && name[name_size]) ++name_size;
            const size_t size = proto ? proto->ByteSizeLong() : 0;
            if (!proto || name_size == 256 || size > 1024 * 1024 ||
                sizeof(Event) + name_size + 1 + size > m_MaxBytes - m_Bytes)
            {
                ++m_Dropped;
                return;
            }
            Event event{client->GetPlayerSlot().Get(), message->GetMessageId(), outgoing, buffer,
                static_cast<uint64_t>(std::chrono::duration_cast<std::chrono::nanoseconds>(
                    std::chrono::steady_clock::now().time_since_epoch()).count()),
                std::this_thread::get_id() != m_Thread, std::string(name ? name : "", name_size), std::vector<uint8_t>(size)};
            if (size && !proto->SerializePartialToArray(event.payload.data(), static_cast<int>(size)))
            {
                ++m_Dropped;
                return;
            }
            const auto bytes = event.Bytes();
            m_Queue.push_back(std::move(event));
            m_Bytes += bytes;
        }
        catch (...)
        {
            ++m_Dropped;
        }
    }

    const size_t m_MaxEvents;
    const size_t m_MaxBytes;
    NetworkObserverCallback m_Callback;
    void* m_Data;
    CallbackDrop m_Release;
    const std::thread::id m_Thread;
    std::atomic<bool> m_Active{false};
    std::atomic<uint64_t> m_Dropped{0};
    std::mutex m_Mutex;
    std::deque<Event> m_Queue;
    size_t m_Bytes = 0;
    uintptr_t m_Timer = 0;
    bool m_Owned = false;
    bool m_Stopped = false;
    ObserverHook<INetworkMessageProcessingPreFilter, const CNetMessage*, INetChannel*> m_Incoming;
    ObserverHook<CServerSideClientBase, const CNetMessage*, NetChannelBufType_t> m_Outgoing;
};

std::unordered_map<uint64_t, std::shared_ptr<Observer>> observers;

bool Drain(uintptr_t, void* data)
{
    CollectNetworkObservers();
    return (*static_cast<std::shared_ptr<Observer>*>(data))->Drain();
}

void Release(void* data)
{
    CallScope scope;
    std::unique_ptr<std::shared_ptr<Observer>> observer(static_cast<std::shared_ptr<Observer>*>(data));
    (*observer)->Release();
}
}

bool InitializeNetworkObservers(const S2RHostApi* host, const S2RNativeEngineApi* engine)
{
    auto* hook = static_cast<KHook::IKHook*>(engine->get_global("KHook::IKHook/" S2R_KHOOK_ABI));
    auto* api = static_cast<const S2RTimerApi*>(host->get_interface("S2RTimerApi", API_VERSION));
    if (!hook || !api || !api->create_timer || !api->kill_timer)
        return false;
    timers = api;
    KHook::__exported__khook = hook;
    return true;
}

void CollectNetworkObservers()
{
    std::erase_if(observers, [](auto& entry) { return entry.second->Retired(); });
}

void ShutdownNetworkObservers()
{
    // Plugin-owned timers have released their callbacks. KHook destruction joins any remaining native calls.
    observers.clear();
    timers = nullptr;
    KHook::__exported__khook = nullptr;
}
}

namespace source2rust::sdk_adapters
{
uint64_t NetworkObserver_Subscribe(CServerSideClientBase* sample, bool incoming, bool outgoing,
    uint32_t max_events, uint32_t max_bytes, NetworkObserverCallback callback, void* data, CallbackDrop release)
{
    using namespace raw_sdk;
    CollectNetworkObservers();
    if (!timers || !sample || (!incoming && !outgoing) || !callback || !release || next_token == UINT64_MAX ||
        !max_events || max_events > 65536 || max_bytes < 256 || max_bytes > 64 * 1024 * 1024)
        return 0;
    auto observer = std::make_shared<Observer>(max_events, max_bytes, callback, data, release);
    auto retained = std::make_unique<std::shared_ptr<Observer>>(observer);
    const auto token = ++next_token;
    observers.emplace(token, observer);
    try
    {
        if (observer->Attach(sample, incoming, outgoing))
        {
            const auto timer = timers->create_timer(0, &Drain, retained.get(), TIMER_FLAG_REPEAT, &Release);
            if (timer)
            {
                retained.release();
                observer->Activate(timer);
                return token;
            }
        }
        observer->Stop();
        return 0;
    }
    catch (...)
    {
        observer->Stop();
        throw;
    }
}

bool NetworkObserver_Unsubscribe(uint64_t token)
{
    using namespace raw_sdk;
    const auto found = observers.find(token);
    if (found == observers.end() || !timers)
        return false;
    auto observer = found->second;
    if (!timers->kill_timer(observer->Timer()))
        return false;
    observer->Stop();
    return true;
}

uint64_t NetworkObserver_Dropped(uint64_t token)
{
    const auto found = raw_sdk::observers.find(token);
    return found == raw_sdk::observers.end() ? 0 : found->second->Dropped();
}
}
