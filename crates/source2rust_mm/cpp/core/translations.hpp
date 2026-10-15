#pragma once

#include <filesystem>
#include <cstdint>
#include <map>
#include <string>
#include <string_view>

namespace source2rust
{

class TranslationManager
{
public:
    void Load(const std::filesystem::path& directory);
    void Clear();
    const char* Find(std::string_view catalog, std::string_view language, std::string_view key, std::string_view serverLanguage) const;

private:
    using Phrases = std::map<std::string, std::string, std::less<>>;
    using Catalog = std::map<std::string, Phrases, std::less<>>;
    std::map<std::string, Catalog, std::less<>> m_Catalogs;
};

extern TranslationManager g_Translations;

const char* FindTranslation(const char* catalog, const char* language, const char* key);
const char* FindPlayerTranslation(const char* catalog, int32_t slot, const char* key);

}  // namespace source2rust
