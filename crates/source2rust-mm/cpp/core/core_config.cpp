#include "core_config.hpp"

#include "utils/utils.hpp"
#include "languages.hpp"

#include <nlohmann/json.hpp>

#include <algorithm>
#include <cctype>
#include <filesystem>
#include <fstream>
#include <utility>

namespace source2rust
{

CoreConfig g_CoreConfig;

namespace
{
bool IsKeyword(const nlohmann::json& value, std::string_view keyword)
{
    const auto* text = value.get_ptr<const std::string*>();
    return text && std::equal(text->begin(), text->end(), keyword.begin(), keyword.end(), [](unsigned char ch, char expected) { return std::tolower(ch) == expected; });
}
}  // namespace

bool CoreConfig::Load(const char* gameDirectory, char* error, std::size_t maxlen)
{
    const auto path = std::filesystem::path(gameDirectory) / "addons/source2rust/configs/core.jsonc";
    auto fail = [&](const std::string& message)
    {
        utils::SetError(error, maxlen, ("Source2Rust core config '" + path.string() + "': " + message).c_str());
        return false;
    };

    CoreConfig config;
    std::ifstream file(path);
    if (!file)
    {
        std::error_code ec;
        if (std::filesystem::exists(path, ec) || ec)
            return fail("could not open file");

        auto example = path;
        example += ".example";
        if (!std::filesystem::exists(example, ec))
        {
            if (ec)
                return fail("could not access example config: " + ec.message());
            *this = std::move(config);
            return true;
        }

        std::filesystem::copy_file(example, path, std::filesystem::copy_options::none, ec);
        if (ec)
            return fail("could not create config from example: " + ec.message());
        file.open(path);
        if (!file)
            return fail("could not open config created from example");
    }

    std::error_code ec;
    if (!std::filesystem::is_regular_file(path, ec))
        return fail("expected a regular file");

    const auto data = nlohmann::json::parse(file, nullptr, false, true);
    if (data.is_discarded() || !data.is_object())
        return fail("expected a JSON object (comments are allowed)");

    auto readTriggers = [&](const char* key, std::vector<std::string>& triggers)
    {
        const auto entry = data.find(key);
        if (entry == data.end())
            return true;
        if (!entry->is_array())
            return fail(std::string(key) + " must be an array of strings");

        triggers.clear();
        triggers.reserve(entry->size());
        for (const auto& value : *entry)
        {
            if (!value.is_string())
                return fail(std::string(key) + " must contain only strings");
            const auto& trigger = value.get_ref<const std::string&>();
            if (trigger.empty() || trigger.find('\0') != std::string::npos)
                return fail(std::string(key) + " contains an empty prefix or a NUL byte; use [] to disable it");
            triggers.push_back(trigger);
        }
        return true;
    };

    if (!readTriggers("public_chat_trigger", config.m_PublicChatTriggers) || !readTriggers("silent_chat_trigger", config.m_SilentChatTriggers))
        return false;

    auto readBool = [&](const char* key, bool& value)
    {
        const auto entry = data.find(key);
        if (entry == data.end())
            return true;
        if (!entry->is_boolean())
            return fail(std::string(key) + " must be true or false");
        value = entry->get<bool>();
        return true;
    };

    if (!readBool("follow_cs2_server_guidelines", config.m_FollowCS2ServerGuidelines) || !readBool("unlock_con_commands", config.m_UnlockConCommands) ||
        !readBool("unlock_con_vars", config.m_UnlockConVars) || !readBool("html_hud_fix", config.m_HtmlHudFix) || !readBool("plugin_hot_reload", config.m_PluginHotReload) ||
        !readBool("logging", config.m_LoggingEnabled))
        return false;

    if (const auto activity = data.find("show_activity"); activity != data.end())
    {
        const auto* positive = activity->get_ptr<const nlohmann::json::number_unsigned_t*>();
        const auto* signedValue = activity->get_ptr<const nlohmann::json::number_integer_t*>();
        if (positive ? !std::in_range<std::int32_t>(*positive) : !signedValue || !std::in_range<std::int32_t>(*signedValue))
            return fail("show_activity must be a signed 32-bit integer");

        config.m_ShowActivity = activity->get<std::int32_t>();
    }

    if (const auto mode = data.find("log_mode"); mode != data.end())
    {
        if (IsKeyword(*mode, "map"))
            config.m_LogMode = LogMode::Map;
        else if (IsKeyword(*mode, "game"))
            config.m_LogMode = LogMode::Game;
        else if (!IsKeyword(*mode, "daily"))
            return fail("log_mode must be daily, map or game");
    }

    if (const auto format = data.find("log_time_format"); format != data.end() && !IsKeyword(*format, "default"))
    {
        if (!format->is_string())
            return fail("log_time_format must be a strftime format string");
        const auto& value = format->get_ref<const std::string&>();
        if (value.empty() || value.find_first_of("\r\n") != value.npos || value.find('\0') != value.npos)
            return fail("log_time_format must be a non-empty, single-line format");

        constexpr std::string_view directives = "aAbBcCdDeFgGhHIjmMprRSTuUVwWxXyYzZ%";
        for (auto pos = value.find('%'); pos != value.npos; pos = value.find('%', pos + 1))
            if (++pos == value.size() || directives.find(value[pos]) == directives.npos)
                return fail("log_time_format contains an unsupported strftime directive");
        config.m_LogTimeFormat = value;
    }

    if (const auto language = data.find("server_language"); language != data.end())
    {
        if (!language->is_string())
            return fail("server_language must be a language code such as en");
        config.m_ServerLanguage = FindLanguageCode(language->get_ref<const std::string&>());
        if (!config.m_ServerLanguage)
            return fail("server_language is not a supported CS2 language");
    }

    *this = std::move(config);
    return true;
}

std::size_t CoreConfig::MatchChatTrigger(std::string_view message, bool& silent) const
{
    std::size_t length = 0;
    silent = false;
    for (const auto& trigger : m_PublicChatTriggers)
        if (trigger.size() > length && message.starts_with(trigger))
            length = trigger.size();

    for (const auto& trigger : m_SilentChatTriggers)
        if (trigger.size() >= length && message.starts_with(trigger))
        {
            length = trigger.size();
            silent = true;
        }

    return length;
}

bool CoreConfig::FollowCS2ServerGuidelines() const
{
    return m_FollowCS2ServerGuidelines;
}

const char* CoreConfig::ServerLanguage() const
{
    return m_ServerLanguage;
}

std::int32_t CoreConfig::ShowActivity() const
{
    return m_ShowActivity;
}

bool CoreConfig::UnlockConCommands() const
{
    return m_UnlockConCommands;
}

bool CoreConfig::UnlockConVars() const
{
    return m_UnlockConVars;
}

bool CoreConfig::HtmlHudFix() const
{
    return m_HtmlHudFix;
}

bool CoreConfig::PluginHotReload() const
{
    return m_PluginHotReload;
}

bool CoreConfig::LoggingEnabled() const
{
    return m_LoggingEnabled;
}

LogMode CoreConfig::LoggingMode() const
{
    return m_LogMode;
}

const std::string& CoreConfig::LogTimeFormat() const
{
    return m_LogTimeFormat;
}

}  // namespace source2rust
