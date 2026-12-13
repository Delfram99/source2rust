#pragma once

#include <cstddef>
#include <cstdint>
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
    static constexpr std::int32_t DefaultShowActivity = 13;

    bool Load(const char* gameDirectory, char* error, std::size_t maxlen);
    std::size_t MatchChatTrigger(std::string_view message, bool& silent) const;
    bool FollowCS2ServerGuidelines() const;
    const char* ServerLanguage() const;
    std::int32_t ShowActivity() const;
    bool UnlockConCommands() const;
    bool UnlockConVars() const;
    bool HtmlHudFix() const;
    bool PluginHotReload() const;
    bool LoggingEnabled() const;
    LogMode LoggingMode() const;
    const std::string& LogTimeFormat() const;

private:
    std::vector<std::string> m_PublicChatTriggers{"!"};
    std::vector<std::string> m_SilentChatTriggers{"/"};
    bool m_FollowCS2ServerGuidelines = true;
    const char* m_ServerLanguage = "en";
    std::int32_t m_ShowActivity = DefaultShowActivity;
    bool m_UnlockConCommands = false;
    bool m_UnlockConVars = false;
    bool m_HtmlHudFix = false;
    bool m_PluginHotReload = false;
    bool m_LoggingEnabled = true;
    LogMode m_LogMode = LogMode::Daily;
    std::string m_LogTimeFormat = "%m/%d/%Y - %H:%M:%S";
};

extern CoreConfig g_CoreConfig;

}  // namespace source2rust
