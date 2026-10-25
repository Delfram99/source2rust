#pragma once

#include <cstddef>
#include <string>
#include <string_view>
#include <vector>

namespace source2rust
{

class CoreConfig
{
public:
    bool Load(const char* gameDirectory, char* error, std::size_t maxlen);
    std::size_t MatchChatTrigger(std::string_view message, bool& silent) const;
    bool FollowCS2ServerGuidelines() const;
    const char* ServerLanguage() const;
    bool UnlockConCommands() const;
    bool UnlockConVars() const;
    bool PluginHotReload() const;

private:
    std::vector<std::string> m_PublicChatTriggers{"!"};
    std::vector<std::string> m_SilentChatTriggers{"/"};
    bool m_FollowCS2ServerGuidelines = true;
    const char* m_ServerLanguage = "en";
    bool m_UnlockConCommands = true;
    bool m_UnlockConVars = true;
    bool m_PluginHotReload = false;
};

extern CoreConfig g_CoreConfig;

}  // namespace source2rust
