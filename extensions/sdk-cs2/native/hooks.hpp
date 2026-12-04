#pragma once

#include "callbacks.hpp"
#include <khook.hpp>
#include <algorithm>
#include <mutex>
#include <unordered_map>
#include <vector>
#include <stdexcept>

namespace source2rust::raw_sdk
{
class NativeHookRegistration : public Callback
{
public:
    using Callback::Callback;
    virtual void Remove() noexcept = 0;
};

inline std::vector<std::shared_ptr<NativeHookRegistration>>& NativeHooks()
{
    static std::vector<std::shared_ptr<NativeHookRegistration>> hooks;
    return hooks;
}

void ScheduleHookCollection() noexcept;

inline void CollectNativeHooks()
{
    if (!Dispatching())
        std::erase_if(NativeHooks(),
                      [](const auto& hook)
                      {
                          if (hook->Active())
                              return false;
                          hook->Remove();
                          return true;
                      });
}

inline void ClearNativeHooks()
{
    for (const auto& hook : NativeHooks())
        hook->Remove();
    NativeHooks().clear();
}

inline uint64_t RegisterNativeHook(std::shared_ptr<NativeHookRegistration> hook)
{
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
        ScheduleHookCollection();
        throw;
    }
}

inline void RemoveInstalledHooks(std::mutex& mutex, std::unordered_map<KHook::HookID_t, void*>& addresses, std::unordered_map<void*, KHook::HookID_t>& ids) noexcept
{
    while (true)
    {
        KHook::HookID_t id;
        void* address;
        {
            std::lock_guard lock(mutex);
            if (addresses.empty())
                return;
            id = addresses.begin()->first;
            address = addresses.begin()->second;
        }

        KHook::RemoveHook(id, false);

        std::lock_guard lock(mutex);
        ids.erase(address);
        addresses.erase(id);
    }
}

template <class C, class R, class Method, class... Args>
class NativeHookImpl final : public NativeHookRegistration
{
    using Hook = KHook::Virtual<C, R, Args...>;

    class Installation : public Hook
    {
    public:
        Installation(uint32_t index, NativeHookImpl* owner, bool post) : Hook(index, &Pre, post ? &Post : nullptr), m_Owner(owner)
        {
            if constexpr (!std::is_void_v<R>)
                *this->_fake_return = R{};
        }

        bool Installed()
        {
            std::lock_guard lock(this->_hooks_stored);
            return !this->_addr_hook_ids.empty();
        }

        void Remove() noexcept
        {
            RemoveInstalledHooks(this->_hooks_stored, this->_hook_ids_addr, this->_addr_hook_ids);
        }

    private:
        static KHook::Return<R> Pre(C* self, Args... args)
        {
            auto& owner = *KHook::GetContext<Installation>()->m_Owner;
            CallScope scope;
            return KHook::Recall(owner.m_Method, owner.Invoke(false, self, args...), self, args...);
        }

        static KHook::Return<R> Post(C* self, Args... args)
        {
            return KHook::GetContext<Installation>()->m_Owner->Invoke(true, self, args...);
        }

        NativeHookImpl* m_Owner;
    };

public:
    using Class = C;
    using Result = R;
    using Function = int (*)(void*, bool, C*, std::add_pointer_t<std::remove_reference_t<Args>>..., R*);

    NativeHookImpl(Method method, C* sample, bool global, bool post, bool any_thread, Function function, void* data, void (*release)(void*))
        : NativeHookRegistration(data, release, any_thread),
          m_Method(method),
          m_Sample(sample),
          m_Global(global),
          m_Post(post),
          m_Function(function),
          m_Hook(KHook::GetVtableIndex(method), this, post)
    {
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
        ScheduleHookCollection();
    }

    void Remove() noexcept override
    {
        m_Hook.ClearHooks();
        m_Hook.Remove();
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
    if (!Available("typed_hooks") || !sample || !function || !release)
        return 0;

    if constexpr (std::is_void_v<R> ||
                  (std::is_default_constructible_v<R> && std::is_copy_constructible_v<R> && std::is_copy_assignable_v<R> && std::is_nothrow_destructible_v<R>) )
    {
        return RegisterNativeHook(std::make_shared<NativeHook<Method>>(method, sample, global, post, any_thread, function, data, release));
    }
    return 0;
}
}  // namespace source2rust::raw_sdk
