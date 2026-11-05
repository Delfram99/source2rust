#include "hooks.hpp"

#include <cassert>
#include <cstdlib>
#include <cstring>
#include <new>

void* operator new(std::size_t size)
{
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

namespace source2rust::raw_sdk
{
thread_local unsigned call_depth = 0;

void Callback::DispatchCall(void (*)(void*), void*) const
{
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

    KHook::HookID_t SetupHook(void*, void*, void*, void*, void*, void*, void*, unsigned int, bool) override
    {
        std::abort();
    }

    KHook::HookID_t SetupVirtualHook(void** vtable, int index, void* ctx, void*, void* before, void* after, void*, void*, unsigned int, bool) override
    {
        context = ctx;
        pre = before;
        post = after;
        original = vtable[index];
        removed = false;
        return 1;
    }

    void RemoveHook(KHook::HookID_t id, bool async, void (*)(KHook::HookID_t, void*), void*) override
    {
        assert(id == 1 && !async);
        removed = true;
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

    virtual R Read()
    {
        ++calls;
        return R{};
    }
};

template <class R>
struct ReturnStorage : KHook::Virtual<Target<R>, R>
{
    static R* Get(void* context)
    {
        return static_cast<KHook::Virtual<Target<R>, R>*>(context)->*&ReturnStorage::_fake_return;
    }
};

template <class R>
void Check(HookHost& host)
{
    using Method = R (Target<R>::*)();
    Target<R> target;
    {
        source2rust::raw_sdk::NativeHook<Method> hook(&Target<R>::Read, &target, false, true, false, nullptr, nullptr, nullptr);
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
        if constexpr (std::is_void_v<R>)
        {
            (target.*pre)();
            (target.*post)();
        }
        else
        {
            assert((target.*pre)() == R{});
            assert((target.*post)() == R{});
        }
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

int main()
{
    HookHost host;
    KHook::__exported__khook = &host;
    Check<bool>(host);
    Check<int>(host);
    Check<void*>(host);
    Check<Record>(host);
    Check<void>(host);
}
