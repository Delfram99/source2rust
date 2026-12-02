#pragma once

#include <cstddef>
#include <string>
#include <string_view>
#include <vector>

namespace source2rust
{

enum class LogMode
{
    Daily,
    Map,
    Game
};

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
    bool LoggingEnabled() const;
    LogMode LoggingMode() const;
    const std::string& LogTimeFormat() const;

private:
    std::vector<std::string> m_PublicChatTriggers{"!"};
    std::vector<std::string> m_SilentChatTriggers{"/"};
    bool m_FollowCS2ServerGuidelines = true;
    const char* m_ServerLanguage = "en";
    bool m_UnlockConCommands = true;
    bool m_UnlockConVars = true;
    bool m_PluginHotReload = false;
    bool m_LoggingEnabled = true;
    LogMode m_LogMode = LogMode::Daily;
    std::string m_LogTimeFormat = "%m/%d/%Y - %H:%M:%S";
};

extern CoreConfig g_CoreConfig;

}  // namespace source2rust
