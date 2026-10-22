#include "translations.hpp"

#include "core_config.hpp"
#include "languages.hpp"
#include "logger.hpp"
#include "../natives/players.hpp"
#include "rust_abi.hpp"
#include <nlohmann/json.hpp>
#include <fstream>

namespace source2rust
{

namespace
{
std::string PathToUtf8(const std::filesystem::path& path)
{
    const auto text = path.u8string();
    return {text.begin(), text.end()};
}
}  // namespace

TranslationManager g_Translations;

void TranslationManager::Load(const std::filesystem::path& directory)
{
    Clear();
    auto warn = [](const std::filesystem::path& path, const std::string& reason)
    {
        logger::Write(LOG_WARN, ("Cannot load translations '" + PathToUtf8(path) + "': " + reason).c_str());
    };

    std::error_code ec;
    std::filesystem::directory_iterator catalogs(directory, ec);
    if (ec)
    {
        warn(directory, ec.message());
        return;
    }

    const std::filesystem::directory_iterator end;
    for (; catalogs != end; catalogs.increment(ec))
    {
        const auto& catalog = *catalogs;
        if (!catalog.is_directory(ec))
            continue;
        std::filesystem::directory_iterator files(catalog.path(), ec);
        if (ec)
        {
            warn(catalog.path(), ec.message());
            continue;
        }
        const auto catalogName = PathToUtf8(catalog.path().filename());
        for (; files != end; files.increment(ec))
        {
            const auto& file = *files;
            const auto path = file.path();
            if (path.extension() != ".jsonc" || !file.is_regular_file(ec))
                continue;
            const auto* language = FindLanguageCode(PathToUtf8(path.stem()));
            if (!language)
            {
                warn(path, "unknown language code");
                continue;
            }
            std::ifstream input(path);
            const auto data = nlohmann::json::parse(input, nullptr, false, true);
            if (data.is_discarded() || !data.is_object())
            {
                warn(path, "expected a JSON object (comments are allowed)");
                continue;
            }
            Phrases phrases;
            bool valid = true;
            for (const auto& [key, value] : data.items())
            {
                if (!value.is_string() || key.find('\0') != std::string::npos ||
                    value.get_ref<const std::string&>().find('\0') != std::string::npos)
                {
                    warn(path, "phrases must be strings without NUL bytes");
                    valid = false;
                    break;
                }
                phrases.emplace(key, value.get<std::string>());
            }
            if (!valid)
                continue;
            auto& locales = m_Catalogs[catalogName];
            if (!locales.emplace(language, std::move(phrases)).second)
                warn(path, "duplicate language; use one file per language code");
        }
        if (ec)
            warn(catalog.path(), ec.message());
    }
    if (ec)
        warn(directory, ec.message());
}

void TranslationManager::Clear()
{
    m_Catalogs.clear();
}

const char* TranslationManager::Find(std::string_view catalog, std::string_view language, std::string_view key,
                                     std::string_view serverLanguage) const
{
    const auto found = m_Catalogs.find(catalog);
    if (found == m_Catalogs.end())
        return nullptr;
    auto lookup = [&](std::string_view locale) -> const char*
    {
        const auto phrases = found->second.find(locale);
        if (phrases == found->second.end())
            return nullptr;
        const auto phrase = phrases->second.find(key);
        return phrase == phrases->second.end() ? nullptr : phrase->second.c_str();
    };
    const auto* code = FindLanguageCode(language);
    if (code && code != serverLanguage)
        if (const auto* value = lookup(code))
            return value;
    if (const auto* value = lookup(serverLanguage))
        return value;
    return serverLanguage == "en" ? nullptr : lookup("en");
}

const char* FindTranslation(const char* catalog, const char* language, const char* key)
{
    if (!catalog || !key)
        return nullptr;
    return g_Translations.Find(catalog, language ? language : "", key, g_CoreConfig.ServerLanguage());
}

const char* FindPlayerTranslation(const char* catalog, int32_t slot, const char* key)
{
    return FindTranslation(catalog, GetPlayerLanguage(slot), key);
}

}  // namespace source2rust
