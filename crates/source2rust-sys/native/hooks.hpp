#pragma once

#include "callbacks.hpp"
#include <khook.hpp>
#include <algorithm>
#include <vector>
#include <stdexcept>

namespace source2rust::raw_sdk
{
inline std::vector<std::shared_ptr<Callback>>& NativeHooks()
{
    static std::vector<std::shared_ptr<Callback>> hooks;
    return hooks;
}

inline void CollectNativeHooks(bool inside_call = false)
{
    if (call_depth <= static_cast<unsigned>(inside_call))
        std::erase_if(NativeHooks(), [](const auto& hook) { return !hook->Active(); });
}

template <class C, class R, class Method, class... Args>
class NativeHookImpl final : public Callback
{
    using Hook = KHook::Virtual<C, R, Args...>;

    class Installation : public Hook
    {
    public:
        explicit Installation(uint32_t index) : Hook(index, static_cast<typename Hook::fnCallback>(nullptr), static_cast<typename Hook::fnCallback>(nullptr))
        {
            if constexpr (!std::is_void_v<R>)
                *this->_fake_return = R{};
        }

        bool Installed()
        {
            std::lock_guard lock(this->_hooks_stored);
            return !this->_addr_hook_ids.empty();
        }
    };

public:
    using Class = C;
    using Result = R;
    using Function = int (*)(void*, bool, C*, std::add_pointer_t<std::remove_reference_t<Args>>..., R*);

    NativeHookImpl(Method method, C* sample, bool global, bool post, bool any_thread, Function function, void* data, void (*release)(void*))
        : Callback(data, release, any_thread),
          m_Method(method),
          m_Sample(sample),
          m_Global(global),
          m_Post(post),
          m_Function(function),
          m_Hook(KHook::GetVtableIndex(method))
    {
        m_Hook.AddContext(this, &NativeHookImpl::Pre, &NativeHookImpl::Post);
    }

    void Attach() override
    {
        if (m_Global)
            m_Hook.AddGlobal(m_Sample);
        else
            m_Hook.Add(m_Sample);
        if (!m_Hook.Installed())
            throw std::runtime_error("virtual hook installation failed");
    }

    void Detach() noexcept override
    {
        m_Hook.ClearHooks();
    }

private:
    KHook::Return<R> Invoke(bool post, C* self, Args&... args)
    {
        auto result = []
        {
            if constexpr (std::is_void_v<R>)
                return KHook::Return<R>{KHook::Action::Ignore};
            else
                return KHook::Return<R>{KHook::Action::Ignore, {}};
        }();
        if constexpr (!std::is_void_v<R>)
            if (post)
                result.ret = KHook::GetCurrentReturn<R>();

        if (post == m_Post)
            Dispatch(
                [&]
                {
                    R* output = nullptr;
                    if constexpr (!std::is_void_v<R>)
                        output = &result.ret;
                    const int action = m_Function(Data(), post, self, std::addressof(args)..., output);
                    if (action >= 0 && action <= 2)
                        result.action = static_cast<KHook::Action>(action);
                });
        return result;
    }

    KHook::Return<R> Pre(C* self, Args... args)
    {
        CallScope scope;
        return KHook::Recall(m_Method, Invoke(false, self, args...), self, args...);
    }

    KHook::Return<R> Post(C* self, Args... args)
    {
        return Invoke(true, self, args...);
    }

    Method m_Method;
    C* m_Sample;
    bool m_Global;
    bool m_Post;
    Function m_Function;
    Installation m_Hook;
};

template <class Method>
struct NativeHookTraits;

template <class C, class R, class... Args>
struct NativeHookTraits<R (C::*)(Args...)>
{
    using Class = C;
    using Result = R;
    using Function = int (*)(void*, bool, C*, std::add_pointer_t<std::remove_reference_t<Args>>..., R*);
    using Type = NativeHookImpl<C, R, R (C::*)(Args...), Args...>;
};

template <class C, class R, class... Args>
struct NativeHookTraits<R (C::*)(Args...) const> : NativeHookTraits<R (C::*)(Args...)>
{
    using Type = NativeHookImpl<C, R, R (C::*)(Args...) const, Args...>;
};
template <class Method>
using NativeHook = typename NativeHookTraits<Method>::Type;

template <class Method>
uint64_t SubscribeNativeHook(Method method, typename NativeHookTraits<Method>::Class* sample, bool global, bool post, bool any_thread,
                             typename NativeHookTraits<Method>::Function function, void* data, void (*release)(void*))
{
    using R = typename NativeHookTraits<Method>::Result;
    if (!KHook::__exported__khook || !sample || !function || !release)
        return 0;

    if constexpr (std::is_void_v<R> ||
                  (std::is_default_constructible_v<R> && std::is_copy_constructible_v<R> && std::is_copy_assignable_v<R> && std::is_nothrow_destructible_v<R>) )
    {
        CollectNativeHooks(true);
        auto hook = std::make_shared<NativeHook<Method>>(method, sample, global, post, any_thread, function, data, release);
        auto& hooks = NativeHooks();
        hooks.push_back(hook);
        try
        {
            const auto token = Subscribe(hook);
            if (!token)
                std::erase(hooks, hook);
            return token;
        }
        catch (...)
        {
            std::erase(hooks, hook);
            throw;
        }
    }
    return 0;
}
}  // namespace source2rust::raw_sdk
