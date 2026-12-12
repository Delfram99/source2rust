#include "hooks.hpp"
#include "typed_hooks.hpp"

#include <cassert>
#include <chrono>
#include <cstdlib>
#include <cstring>
#include <functional>
#include <new>
#include <semaphore>

thread_local bool track_allocations = false;
thread_local std::size_t allocations = 0;

void* operator new(std::size_t size)
{
    if (track_allocations)
        ++allocations;
    void* memory = std::malloc(size ? size : 1);
    if (!memory)
        throw std::bad_alloc();
    std::memset(memory, 0xa5, size);
    return memory;
}

void operator delete(void* memory) noexcept
{
    std::free(memory);
}

void operator delete(void* memory, std::size_t) noexcept
{
    std::free(memory);
}

namespace KHook
{
IKHook* __exported__khook = nullptr;
}

struct DispatchGate
{
    std::binary_semaphore entered{0};
    std::binary_semaphore resume{0};
    std::binary_semaphore finished{0};
};

thread_local DispatchGate* dispatch_gate = nullptr;
bool reject_subscription = false;
std::weak_ptr<source2rust::raw_sdk::Callback> attempted_subscription;

namespace source2rust::raw_sdk
{
thread_local unsigned call_depth = 0;
bool collection_requested = false;

bool Available(const char*) noexcept
{
    return KHook::__exported__khook != nullptr;
}

void ScheduleHookCollection() noexcept
{
    collection_requested = true;
}

uint64_t Subscribe(std::shared_ptr<Callback> callback)
{
    attempted_subscription = callback;
    if (reject_subscription)
        return 0;
    callback->Attach();
    callback->Detach();
    throw std::runtime_error("registration failed after native attachment");
}

void Callback::DispatchCall(void (*invoke)(void*), void* data) const
{
    if (dispatch_gate)
    {
        dispatch_gate->entered.release();
        assert(dispatch_gate->resume.try_acquire_for(std::chrono::seconds(10)));
        const auto keep_alive = shared_from_this();
        return;
    }
    invoke(data);
}
}  // namespace source2rust::raw_sdk

class HookHost final : public KHook::IKHook
{
public:
    void* context = nullptr;
    void* pre = nullptr;
    void* post = nullptr;
    void* original = nullptr;
    void* current = nullptr;
    bool removed = false;
    KHook::HookID_t hook_id = 1;
    void (*notify_removed)(KHook::HookID_t) = nullptr;
    std::function<void()> on_remove;

    KHook::HookID_t SetupHook(void*, void*, void*, void*, void*, void*, void*, unsigned int, bool) override
    {
        std::abort();
    }

    KHook::HookID_t SetupVirtualHook(void** vtable, int index, void* ctx, void* on_removed, void* before, void* after, void*, void*, unsigned int, bool) override
    {
        context = ctx;
        notify_removed = reinterpret_cast<void (*)(KHook::HookID_t)>(on_removed);
        pre = before;
        post = after;
        original = vtable[index];
        removed = false;
        return hook_id;
    }

    void RemoveHook(KHook::HookID_t id, bool async, void (*)(KHook::HookID_t, void*), void*) override
    {
        assert(id == 1 && !async);
        removed = true;
        if (on_remove)
            on_remove();
    }

    void* GetContextPtr() override
    {
        return context;
    }

    void* GetOriginalFunction() override
    {
        return original;
    }

    void* GetOriginalValuePtr() override
    {
        return current;
    }

    void* GetOverrideValuePtr() override
    {
        return current;
    }

    void* GetCurrentValuePtr(bool) override
    {
        return current;
    }

    void DestroyReturnValue() override
    {
    }

    void* FindOriginal(void*) override
    {
        return original;
    }

    void* FindOriginalVirtual(void**, int) override
    {
        return original;
    }

    void* DoRecall(KHook::Action, void*, std::size_t, void*, void*) override
    {
        return original;
    }

    void SaveReturnValue(KHook::Action action, void*, std::size_t, void*, void*, bool) override
    {
        assert(action == KHook::Action::Ignore);
    }

    void* LookupSignature(void*, std::size_t, const char*) override
    {
        return nullptr;
    }

    bool WasOriginalFunctionSkipped() override
    {
        return false;
    }
};

template <class R>
struct Target
{
    int calls = 0;
    int expected_input = 0;

    virtual R Read(int input)
    {
        assert(input == expected_input);
        assert(source2rust::raw_sdk::call_depth != 0);
        ++calls;
        if constexpr (!std::is_void_v<R>)
            return R{};
    }
};

template <class R>
struct ReturnStorage : KHook::Virtual<Target<R>, R, int>
{
    static std::size_t EmptyContextAllocations()
    {
        using Contexts = decltype(ReturnStorage::_context_ptrs);
        const Contexts empty;
        allocations = 0;
        track_allocations = true;
        {
            Contexts copy;
            copy = empty;
        }
        track_allocations = false;
        return allocations;
    }

    static R* Get(void* context)
    {
        return static_cast<KHook::Virtual<Target<R>, R, int>*>(context)->*&ReturnStorage::_fake_return;
    }
};

template <class R>
void Check(HookHost& host, bool after, bool global)
{
    using Method = R (Target<R>::*)(int);
    Target<R> target;
    target.expected_input = after ? 7 : 9;
    const auto empty_context_allocations = ReturnStorage<R>::EmptyContextAllocations();

    struct Expected
    {
        bool after;
        unsigned calls = 0;
    } expected{after};

    const auto callback = +[](void* data, bool post, Target<R>*, int* input, R*)
    {
        auto& expected = *static_cast<Expected*>(data);
        assert(post == expected.after);
        assert(*input == 7);
        if (!post)
            *input = 9;
        ++expected.calls;
        return 0;
    };
    {
        source2rust::raw_sdk::NativeHook<Method> hook(&Target<R>::Read, &target, global, after, false, callback, &expected, nullptr);
        hook.Attach();
        if constexpr (!std::is_void_v<R>)
        {
            auto* storage = ReturnStorage<R>::Get(host.context);
            // Inspect bytes before reading bool or pointer values from freshly allocated storage.
            if constexpr (std::is_scalar_v<R>)
                for (std::size_t i = 0; i < sizeof(R); ++i)
                    assert(reinterpret_cast<const unsigned char*>(storage)[i] == 0);
            assert(*storage == R{});
            host.current = storage;
        }
        auto pre = KHook::BuildMFP<Method>(host.pre);
        auto post = KHook::BuildMFP<Method>(host.post);
        allocations = 0;
        track_allocations = true;
        if constexpr (std::is_void_v<R>)
        {
            (target.*pre)(7);
            (target.*post)(7);
        }
        else
        {
            assert((target.*pre)(7) == R{});
            assert((target.*post)(7) == R{});
        }
        track_allocations = false;
        assert(allocations == 2 * empty_context_allocations);
        assert(expected.calls == 1);
        assert(target.calls == 1);
        hook.Detach();
    }
    assert(host.removed);
    assert(source2rust::raw_sdk::call_depth == 0);
}

struct Record
{
    int value;
    bool operator==(const Record&) const = default;
};

void CheckConcurrentCollection(HookHost& host, bool shutdown)
{
    using namespace source2rust::raw_sdk;
    using Method = int (Target<int>::*)(int);
    Target<int> target;
    target.expected_input = 7;
    auto hook = std::make_shared<NativeHook<Method>>(&Target<int>::Read, &target, false, false, true, nullptr, nullptr, nullptr);
    hook->Attach();
    NativeHooks().push_back(hook);
    std::weak_ptr<Callback> owner = hook;
    hook.reset();

    DispatchGate gate;
    unsigned removals = 0;
    bool retained = false;
    host.on_remove = [&]
    {
        ++removals;
        retained = !owner.expired();
        gate.resume.release();
        assert(gate.finished.try_acquire_for(std::chrono::seconds(10)));
    };

    std::exception_ptr error;
    const auto pre = KHook::BuildMFP<Method>(host.pre);
    std::thread worker(
        [&]
        {
            dispatch_gate = &gate;
            try
            {
                (target.*pre)(7);
            }
            catch (...)
            {
                error = std::current_exception();
            }
            dispatch_gate = nullptr;
            gate.finished.release();
        });
    assert(gate.entered.try_acquire_for(std::chrono::seconds(10)));
    if (shutdown)
        ClearNativeHooks();
    else
        CollectNativeHooks();
    worker.join();
    host.on_remove = {};

    assert(retained && !error);
    assert(removals == 1 && owner.expired());
    assert(target.calls == 1 && NativeHooks().empty());
}

void CheckDeferredCollection(HookHost& host)
{
    using namespace source2rust::raw_sdk;
    using Method = int (Target<int>::*)(int);
    Target<int> target;
    target.expected_input = 7;
    auto callback = +[](void* data, bool, Target<int>*, int*, int*)
    {
        CallScope generated_call;
        CollectNativeHooks();
        assert(!static_cast<HookHost*>(data)->removed);
        return 0;
    };
    auto hook = std::make_shared<NativeHook<Method>>(&Target<int>::Read, &target, false, false, false, callback, &host, nullptr);
    hook->Attach();
    NativeHooks().push_back(hook);
    hook.reset();

    const auto pre = KHook::BuildMFP<Method>(host.pre);
    (target.*pre)(7);
    assert(!host.removed);
    CollectNativeHooks();
    assert(host.removed && NativeHooks().empty());
}

void CheckFailedRegistration(HookHost& host, bool reject)
{
    using namespace source2rust::raw_sdk;
    Target<int> target;
    reject_subscription = reject;
    collection_requested = false;
    auto callback = +[](void*, bool, Target<int>*, int*, int*)
    {
        return 0;
    };
    auto release = +[](void*)
    {
        std::abort();
    };
    {
        CallScope outer_call;
        CallScope generated_call;
        try
        {
            assert(SubscribeNativeHook(&Target<int>::Read, &target, false, false, true, callback, nullptr, release) == 0);
            assert(reject);
        }
        catch (const std::runtime_error&)
        {
            assert(!reject);
        }
        CollectNativeHooks();
        assert(attempted_subscription.expired() == reject);
        assert(collection_requested == !reject);
        if (!reject)
            assert(!host.removed);
    }
    CollectNativeHooks();
    assert(attempted_subscription.expired() && NativeHooks().empty());
    if (!reject)
        assert(host.removed);
}

void CheckMetamodUnload(HookHost& host)
{
    Target<int> target;
    {
        source2rust::PluginHook<Target<int>, int, int> hook(&Target<int>::Read);
        hook.Add(&target);
        assert(hook.IsActive());
        hook.Detach();
        assert(!hook.IsActive() && !host.removed);
        assert(host.notify_removed);

        host.hook_id = 2;
        hook.AddGlobal(&target);
        host.notify_removed(1);
        host.notify_removed = nullptr;
        hook.AddGlobal(&target);
        assert(hook.IsActive() && !host.notify_removed);
        hook.Detach();
    }
    assert(!host.removed);
    host.hook_id = 1;
}

int main()
{
    HookHost host;
    KHook::__exported__khook = &host;
    CheckMetamodUnload(host);
    for (const bool post : {false, true})
        for (const bool global : {false, true})
        {
            Check<bool>(host, post, global);
            Check<int>(host, post, global);
            Check<void*>(host, post, global);
            Check<Record>(host, post, global);
            Check<void>(host, post, global);
        }
    CheckConcurrentCollection(host, false);
    CheckConcurrentCollection(host, true);
    CheckDeferredCollection(host);
    CheckFailedRegistration(host, true);
    CheckFailedRegistration(host, false);
}
