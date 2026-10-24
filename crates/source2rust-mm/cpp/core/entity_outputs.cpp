#include "entity_outputs.hpp"

#include "dispatch.hpp"
#include <algorithm>
#include <array>

namespace source2rust
{
EntityOutputManager g_EntityOutputs;

bool EntityOutputManager::Hook(const char* classname, const char* output, int32_t mode, S2REntityOutputCallback callback)
{
    const auto owner = s2r_plugin_get_active();
    if (!classname || !*classname || !output || !*output || !s2r_plugin_can_register(owner) || !callback || (mode != EVENT_HOOK_PRE && mode != EVENT_HOOK_POST))
        return false;

    auto& group = m_Hooks[classname][output];
    if (!group)
        group = std::make_shared<HookGroup>();
    auto subscriptions = group->subscriptions ? std::make_shared<Subscriptions>(*group->subscriptions) : std::make_shared<Subscriptions>();
    const Subscription entry{owner, mode, callback};
    if (std::find(subscriptions->begin(), subscriptions->end(), entry) != subscriptions->end())
        return false;

    subscriptions->push_back(entry);
    group->subscriptions = std::move(subscriptions);
    return true;
}

bool EntityOutputManager::Unhook(const char* classname, const char* output, int32_t mode, S2REntityOutputCallback callback)
{
    if (!classname || !output)
        return false;
    const auto classIt = m_Hooks.find(classname);
    if (classIt == m_Hooks.end())
        return false;
    const auto outputIt = classIt->second.find(output);
    if (outputIt == classIt->second.end())
        return false;

    auto subscriptions = std::make_shared<Subscriptions>(*outputIt->second->subscriptions);
    if (!std::erase(*subscriptions, Subscription{s2r_plugin_get_active(), mode, callback}))
        return false;
    outputIt->second->subscriptions = std::move(subscriptions);
    if (outputIt->second->subscriptions->empty())
        classIt->second.erase(outputIt);
    if (classIt->second.empty())
        m_Hooks.erase(classIt);
    return true;
}

void EntityOutputManager::ClearPlugin(uintptr_t owner)
{
    for (auto classIt = m_Hooks.begin(); classIt != m_Hooks.end();)
    {
        auto& outputs = classIt->second;
        for (auto it = outputs.begin(); it != outputs.end();)
        {
            auto subscriptions = std::make_shared<Subscriptions>(*it->second->subscriptions);
            std::erase_if(*subscriptions,
                          [owner](const auto& entry)
                          {
                              return entry.owner == owner;
                          });
            it->second->subscriptions = std::move(subscriptions);
            if (it->second->subscriptions->empty())
                it = outputs.erase(it);
            else
                ++it;
        }
        if (outputs.empty())
            classIt = m_Hooks.erase(classIt);
        else
            ++classIt;
    }
}

void EntityOutputManager::Clear()
{
    for (auto& [classname, outputs] : m_Hooks)
        for (auto& [name, group] : outputs)
            group->subscriptions.reset();
    m_Hooks.clear();
}

// Adapted from CounterStrikeSharp's DetourFireOutputInternal.
// GPL-3.0-or-later; see THIRD_PARTY_NOTICES.md.
int32_t EntityOutputManager::Dispatch(const S2REntityOutput& output, int32_t mode)
{
    struct Match
    {
        std::shared_ptr<HookGroup> group;
        std::shared_ptr<const Subscriptions> snapshot;
    };

    std::array<Match, 4> matches;
    size_t count = 0;
    const auto matchClass = [&](const char* classname)
    {
        const auto classIt = m_Hooks.find(classname);
        if (classIt == m_Hooks.end())
            return;
        for (const char* name : {output.name, "*"})
        {
            const auto found = classIt->second.find(name);
            if (found == classIt->second.end())
                continue;
            const auto& group = found->second;
            if (std::any_of(matches.begin(), matches.begin() + count,
                            [&](const auto& match)
                            {
                                return match.group == group;
                            }))
                continue;
            matches[count++] = {group, group->subscriptions};
        }
    };
    matchClass("*");
    matchClass(output.class_name);

    int32_t result = HOOK_CONTINUE;
    for (size_t i = 0; i < count; ++i)
    {
        const auto& [group, snapshot] = matches[i];
        for (const auto& subscription : *snapshot)
        {
            if (subscription.mode != mode)
                continue;
            const auto& current = group->subscriptions;
            if (!current)
                break;
            if (current != snapshot && std::find(current->begin(), current->end(), subscription) == current->end())
                continue;

            ActivePluginScope scope(subscription.owner);
            const auto action = subscription.callback(&output);
            if (mode == EVENT_HOOK_PRE)
            {
                if (action >= HOOK_STOP)
                    return HOOK_STOP;
                result = (std::max) (result, action);
            }
        }
    }
    return result;
}
}  // namespace source2rust
