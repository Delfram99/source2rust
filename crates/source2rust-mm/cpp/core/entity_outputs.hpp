#pragma once

#include "rust_abi.hpp"

#include <map>
#include <memory>
#include <string>
#include <vector>

namespace source2rust
{
class EntityOutputManager
{
public:
    bool Hook(const char* classname, const char* output, int32_t mode, S2REntityOutputCallback callback);
    bool Unhook(const char* classname, const char* output, int32_t mode, S2REntityOutputCallback callback);
    void ClearPlugin(uintptr_t owner);
    void Clear();

    bool Empty() const
    {
        return m_Hooks.empty();
    }

    int32_t Dispatch(const S2REntityOutput& output, int32_t mode);

private:
    struct Subscription
    {
        uintptr_t owner;
        int32_t mode;
        S2REntityOutputCallback callback;
        bool operator==(const Subscription&) const = default;
    };

    using Subscriptions = std::vector<Subscription>;

    struct HookGroup
    {
        std::shared_ptr<const Subscriptions> subscriptions;
    };

    using OutputMap = std::map<std::string, std::shared_ptr<HookGroup>, std::less<>>;
    std::map<std::string, OutputMap, std::less<>> m_Hooks;
};

extern EntityOutputManager g_EntityOutputs;
}  // namespace source2rust
