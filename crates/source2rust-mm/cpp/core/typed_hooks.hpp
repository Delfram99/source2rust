#pragma once

#include <khook.hpp>
#include <cstdint>
#include <mutex>

struct S2RTypedHookApi;

namespace source2rust
{
template <class C, class R, class... Args>
class PluginHook final : public KHook::Virtual<C, R, Args...>
{
public:
    using KHook::Virtual<C, R, Args...>::Virtual;

    void Detach()
    {
        this->ClearHooks();
        std::lock_guard lock(this->_hooks_stored);
        this->_hook_ids_addr.clear();
        this->_addr_hook_ids.clear();
    }
};
}  // namespace source2rust

namespace source2rust::typed_hooks
{
void Initialize(S2RTypedHookApi& api);
void Collect();
bool Dispatching();
void Shutdown();
void EntityDeleted(int32_t handle);
void MapEnd();
void MapStart();
}  // namespace source2rust::typed_hooks
