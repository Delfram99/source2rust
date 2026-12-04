#include "network_observer.hpp"
#include "adapters.hpp"
#include "hooks.hpp"
#include "rust_abi.hpp"
#include "sdk_abi.hpp"

#include <khook.hpp>
#include <google/protobuf/message.h>

#include <algorithm>
#include <array>
#include <atomic>
#include <chrono>
#include <deque>
#include <iterator>
#include <map>
#include <memory>
#include <mutex>
#include <optional>
#include <stdexcept>
#include <string>
#include <thread>
#include <unordered_map>
#include <utility>
#include <vector>

namespace source2rust::raw_sdk
{
namespace
{
using namespace sdk_adapters;

constexpr size_t max_subscribers = 64;
const RSTimerApi* timers = nullptr;
const RSNativePluginContextApi* plugin_context = nullptr;

template <class T, class R, class... Args>
class ObserverHook : public KHook::Virtual<T, R, Args...>
{
    using Base = KHook::Virtual<T, R, Args...>;

public:
    template <class Method, class Owner, class Handler>
    ObserverHook(Method method, Owner* owner, Handler handler) : Base(method, owner, handler, nullptr)
    {
        *this->_fake_return = R{};
    }

    bool Install(T* sample)
    {
        this->AddGlobal(sample);
        std::lock_guard lock(this->_hooks_stored);
        return !this->_addr_hook_ids.empty();
    }
};

struct Metadata
{
    int slot;
    int user_id;
    uint64_t steam_id;
    int message;
    bool outgoing;
    int buffer;
    uint64_t time_ns;
    bool worker;
    std::string name;
};

struct Event
{
    std::shared_ptr<const Metadata> metadata;
    std::shared_ptr<const std::vector<uint8_t>> payload;

    size_t Bytes() const
    {
        return sizeof(Event) + sizeof(Metadata) + metadata->name.size() + 1 + (payload ? payload->size() : 0);
    }
};

class Observer
{
public:
    Observer(uintptr_t owner, bool incoming, bool outgoing, bool payload, int message_id, uint32_t max_events, uint32_t max_bytes, NetworkObserverCallback callback, void* data,
             CallbackDrop release)
        : m_Owner(owner),
          m_Incoming(incoming),
          m_Outgoing(outgoing),
          m_Payload(payload),
          m_Message(message_id),
          m_MaxEvents(max_events),
          m_MaxBytes(max_bytes),
          m_Callback(callback),
          m_Data(data),
          m_Release(release)
    {
    }

    bool Active() const
    {
        return m_Active.load(std::memory_order_acquire);
    }

    bool WantsPayload() const
    {
        return m_Payload;
    }

    uintptr_t Owner() const
    {
        return m_Owner;
    }

    bool Observes(bool outgoing) const
    {
        return outgoing ? m_Outgoing : m_Incoming;
    }

    bool Matches(bool outgoing, int message) const
    {
        return Active() && Observes(outgoing) && (m_Message == -1 || m_Message == message);
    }

    void Drop()
    {
        m_Dropped.fetch_add(1, std::memory_order_relaxed);
    }

    bool Reserve(size_t bytes)
    {
        if (!Active())
            return false;

        auto budget = m_Budget.load(std::memory_order_relaxed);
        for (unsigned attempt = 0; attempt < 8; ++attempt)
        {
            if (static_cast<uint32_t>(budget) >= m_MaxEvents || bytes > m_MaxBytes - (budget >> 32))
                break;

            if (m_Budget.compare_exchange_weak(budget, budget + (uint64_t(bytes) << 32) + 1, std::memory_order_relaxed))
                return true;
        }

        Drop();
        return false;
    }

    void ReleaseBudget(size_t bytes)
    {
        m_Budget.fetch_sub((uint64_t(bytes) << 32) + 1, std::memory_order_relaxed);
    }

    void Commit(size_t reserved, const Event* event) noexcept
    {
        try
        {
            std::unique_lock lock(m_Mutex, std::try_to_lock);
            if (lock.owns_lock() && Active() && event)
            {
                m_Queue.push_back(*event);
                return;
            }
        }
        catch (...)
        {
        }

        ReleaseBudget(reserved);
        if (Active())
            Drop();
    }

    void SetTimer(uintptr_t timer)
    {
        m_Timer = timer;
    }

    void Activate()
    {
        m_Owned = true;
        m_Active.store(true, std::memory_order_release);
    }

    void Release()
    {
        m_Active.store(false, std::memory_order_release);

        {
            std::lock_guard lock(m_Mutex);
            for (const auto& event : m_Queue)
                ReleaseBudget(event.Bytes());
            m_Queue.clear();
        }

        if (std::exchange(m_Owned, false))
        {
            m_Callback = nullptr;
            auto release = std::exchange(m_Release, nullptr);
            release(std::exchange(m_Data, nullptr));
        }
    }

    void Stop()
    {
        m_Active.store(false, std::memory_order_release);
    }

    bool Owned() const
    {
        return m_Owned;
    }

    uintptr_t Timer() const
    {
        return m_Timer;
    }

    uint64_t Dropped() const
    {
        return m_Dropped.load(std::memory_order_relaxed);
    }

    bool Drain()
    {
        CallScope scope;

        for (size_t i = 0; i < 256 && Active(); ++i)
        {
            Event event;
            {
                std::lock_guard lock(m_Mutex);
                if (m_Queue.empty())
                    break;

                event = std::move(m_Queue.front());
                m_Queue.pop_front();
            }

            struct BudgetGuard
            {
                Observer* observer;
                size_t bytes;

                ~BudgetGuard()
                {
                    observer->ReleaseBudget(bytes);
                }
            } budget{this, event.Bytes()};

            const auto& m = *event.metadata;
            m_Callback(m_Data, m.slot, m.user_id, m.steam_id, m.message, m.outgoing, m.buffer, m.time_ns, m.worker, m.name.c_str(), event.payload ? event.payload->data() : nullptr,
                       event.payload ? event.payload->size() : 0, Dropped());
        }

        return Active();
    }

private:
    const uintptr_t m_Owner;
    const bool m_Incoming;
    const bool m_Outgoing;
    const bool m_Payload;
    const int m_Message;
    const size_t m_MaxEvents;
    const size_t m_MaxBytes;

    NetworkObserverCallback m_Callback;
    void* m_Data;
    CallbackDrop m_Release;

    std::atomic<bool> m_Active{false};
    std::atomic<uint64_t> m_Dropped{0};
    std::mutex m_Mutex;
    std::deque<Event> m_Queue;
    std::atomic<uint64_t> m_Budget{0};

    uintptr_t m_Timer = 0;
    bool m_Owned = false;
};

using Observers = std::vector<std::shared_ptr<Observer>>;

class Source
{
public:
    bool Full() const
    {
        const auto current = std::atomic_load(&m_Observers);
        return current && current->size() == max_subscribers && std::all_of(current->begin(), current->end(), [](const auto& entry) { return entry->Active(); });
    }

    bool Add(CServerSideClientBase* sample, const std::shared_ptr<Observer>& observer)
    {
        auto next = std::make_shared<Observers>();
        if (auto current = std::atomic_load(&m_Observers))
            for (const auto& entry : *current)
                if (entry->Active())
                    next->push_back(entry);

        if (observer->Observes(false) && !EnsureHook(m_Incoming, sample, &INetworkMessageProcessingPreFilter::FilterMessage, &Source::Incoming))
            return false;
        if (observer->Observes(true) && !EnsureHook(m_Outgoing, sample, &CServerSideClientBase::SendNetMessage, &Source::Outgoing))
            return false;

        next->push_back(observer);
        observer->Activate();
        std::atomic_store_explicit(&m_Observers, std::shared_ptr<const Observers>(std::move(next)), std::memory_order_release);
        return true;
    }

    bool Collect() noexcept
    {
        auto current = std::atomic_load(&m_Observers);
        const auto needed = [&](bool outgoing)
        {
            return current && std::any_of(current->begin(), current->end(), [outgoing](const auto& entry) { return entry->Active() && entry->Observes(outgoing); });
        };
        if (!needed(false))
            m_Incoming.reset();
        if (!needed(true))
            m_Outgoing.reset();
        if (!m_Incoming && !m_Outgoing)
            return true;

        if (std::any_of(current->begin(), current->end(), [](const auto& entry) { return !entry->Active(); }))
        {
            try
            {
                auto next = std::make_shared<Observers>();
                std::copy_if(current->begin(), current->end(), std::back_inserter(*next), [](const auto& entry) { return entry->Active(); });
                std::atomic_store(&m_Observers, std::shared_ptr<const Observers>(std::move(next)));
            }
            catch (const std::bad_alloc&)
            {
                // Inactive entries cannot capture. The next subscription also compacts this snapshot.
            }
        }
        return false;
    }

private:
    bool EnsureHook(auto& hook, CServerSideClientBase* sample, auto method, auto handler)
    {
        if (hook || hook.emplace(method, this, handler).Install(sample))
            return true;

        hook.reset();
        return false;
    }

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
        const auto snapshot = std::atomic_load_explicit(&m_Observers, std::memory_order_acquire);
        if (!snapshot || !message)
            return;

        struct Reservation
        {
            Observer* observer = nullptr;
            size_t bytes = 0;

            ~Reservation()
            {
                if (observer)
                    observer->Commit(bytes, nullptr);
            }

            void Commit(const Event& event)
            {
                auto* target = std::exchange(observer, nullptr);
                target->Commit(bytes, &event);
            }
        };

        std::array<Reservation, max_subscribers> reservations;
        size_t count = 0;

        try
        {
            const int id = message->GetMessageId();
            bool wants_payload = false;
            bool interested = false;

            for (const auto& observer : *snapshot)
                if (observer->Matches(outgoing, id))
                {
                    interested = true;
                    wants_payload |= observer->WantsPayload();
                }

            if (!interested)
                return;

            const auto* info = message->GetNetMessage();
            const char* name = info ? info->GetName() : nullptr;
            size_t name_size = 0;
            if (name)
                while (name_size < 256 && name[name_size])
                    ++name_size;

            const auto* proto = wants_payload ? static_cast<const google::protobuf::Message*>(message->AsProto()) : nullptr;
            const size_t payload_size = proto ? proto->ByteSizeLong() : 0;
            bool capture_payload = false;

            for (const auto& observer : *snapshot)
            {
                if (!observer->Matches(outgoing, id))
                    continue;

                if (name_size == 256 || (observer->WantsPayload() && (!proto || payload_size > 1024 * 1024)))
                {
                    observer->Drop();
                    continue;
                }

                const size_t bytes = sizeof(Event) + sizeof(Metadata) + name_size + 1 + (observer->WantsPayload() ? payload_size : 0);
                if (observer->Reserve(bytes))
                {
                    reservations[count].observer = observer.get();
                    reservations[count++].bytes = bytes;
                    capture_payload |= observer->WantsPayload();
                }
            }

            if (!count)
                return;

            auto metadata = std::make_shared<Metadata>(
                Metadata{client->GetPlayerSlot().Get(), client->GetUserID().Get(), client->GetClientSteamID().ConvertToUint64(), id, outgoing, buffer,
                         static_cast<uint64_t>(std::chrono::duration_cast<std::chrono::nanoseconds>(std::chrono::steady_clock::now().time_since_epoch()).count()),
                         std::this_thread::get_id() != m_Thread, std::string(name ? name : "", name_size)});

            std::shared_ptr<std::vector<uint8_t>> payload;
            if (capture_payload)
            {
                payload = std::make_shared<std::vector<uint8_t>>(payload_size);
                if (payload_size && !proto->SerializePartialToArray(payload->data(), static_cast<int>(payload_size)))
                    payload.reset();
            }

            for (size_t i = 0; i < count; ++i)
            {
                auto& reservation = reservations[i];
                if (!reservation.observer->WantsPayload() || payload)
                    reservation.Commit(Event{metadata, reservation.observer->WantsPayload() ? payload : nullptr});
            }
        }
        catch (...)
        {
            // Reservations release their budgets and count failed captures.
            if (!count)
                for (const auto& observer : *snapshot)
                    if (observer->Active())
                        observer->Drop();
        }
    }

    const std::thread::id m_Thread = std::this_thread::get_id();
    std::shared_ptr<const Observers> m_Observers;
    std::optional<ObserverHook<INetworkMessageProcessingPreFilter, bool, const CNetMessage*, INetChannel*>> m_Incoming;
    std::optional<ObserverHook<CServerSideClientBase, bool, const CNetMessage*, NetChannelBufType_t>> m_Outgoing;
};

std::map<std::pair<uintptr_t, uintptr_t>, Source> sources;
std::unordered_map<uint64_t, std::shared_ptr<Observer>> observers;

bool Drain(uintptr_t, void* data)
{
    return (*static_cast<std::shared_ptr<Observer>*>(data))->Drain();
}

void Release(void* data)
{
    CallScope scope;
    std::unique_ptr<std::shared_ptr<Observer>> observer(static_cast<std::shared_ptr<Observer>*>(data));
    observers.erase((*observer)->Timer());
    ScheduleHookCollection();
    (*observer)->Release();
}
}  // namespace

void InitializeNetworkObservers(const RSHostApi* host, const RSNativePluginContextApi* context)
{
    timers = static_cast<const RSTimerApi*>(host->get_interface("RSTimerApi", API_VERSION));
    plugin_context = context;
}

bool NetworkObserversAvailable() noexcept
{
    return timers && timers->create_timer && timers->kill_timer && plugin_context && plugin_context->active;
}

void CollectNetworkObservers()
{
    for (auto it = sources.begin(); it != sources.end();)
        if (it->second.Collect())
            it = sources.erase(it);
        else
            ++it;
}

void ClearPluginNetworkObservers(uintptr_t owner)
{
    for (const auto& [_, observer] : observers)
        if (observer->Owner() == owner)
            observer->Stop();

    CollectNetworkObservers();
}

void ShutdownNetworkObservers()
{
    // KHook removal waits for the complete native invocation, including its return adapter.
    sources.clear();
    observers.clear();

    timers = nullptr;
    plugin_context = nullptr;
}
}  // namespace source2rust::raw_sdk

namespace source2rust::sdk_adapters
{
uint64_t NetworkObserver_Subscribe(CServerSideClientBase* sample, bool incoming, bool outgoing, bool payload, int message_id, uint32_t max_events, uint32_t max_bytes,
                                   NetworkObserverCallback callback, void* data, CallbackDrop release)
{
    using namespace raw_sdk;

    if (!Available("network_observer") || !sample || (!incoming && !outgoing) || !callback || !release || message_id < -1 || !max_events || max_events > 65536 || max_bytes < 256 ||
        max_bytes > 64 * 1024 * 1024)
        return 0;

    const auto key = std::pair(reinterpret_cast<uintptr_t>(*reinterpret_cast<void***>(static_cast<INetworkMessageProcessingPreFilter*>(sample))),
                               reinterpret_cast<uintptr_t>(*reinterpret_cast<void***>(sample)));
    auto source = sources.find(key);
    if (source != sources.end() && source->second.Full())
        return 0;

    auto observer = std::make_shared<Observer>(plugin_context->active(), incoming, outgoing, payload, message_id, max_events, max_bytes, callback, data, release);
    auto retained = std::make_unique<std::shared_ptr<Observer>>(observer);
    const auto timer = timers->create_timer(0, &Drain, retained.get(), TIMER_FLAG_REPEAT, &Release);
    if (!timer)
        return 0;
    retained.release();
    observer->SetTimer(timer);

    // Until Activate succeeds the caller owns data. An inactive timer expires on its first frame.
    observers.emplace(timer, observer);
    if (source == sources.end())
        source = sources.try_emplace(key).first;

    if (source->second.Add(sample, observer))
        return timer;

    timers->kill_timer(timer);
    return 0;
}

bool NetworkObserver_Unsubscribe(uint64_t token)
{
    using namespace raw_sdk;

    const auto found = observers.find(token);
    if (found == observers.end() || !timers || !found->second->Owned())
        return false;

    auto observer = found->second;
    if (!timers->kill_timer(observer->Timer()))
        throw std::logic_error("subscription belongs to another plugin or is already cancelling");

    observer->Stop();
    return true;
}

uint64_t NetworkObserver_Dropped(uint64_t token)
{
    const auto found = raw_sdk::observers.find(token);
    return found == raw_sdk::observers.end() ? 0 : found->second->Dropped();
}
}  // namespace source2rust::sdk_adapters
