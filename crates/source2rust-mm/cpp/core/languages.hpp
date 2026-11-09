#pragma once

#include <string_view>

namespace source2rust
{

struct Language
{
    const char* code;
    const char* engineName;
};

inline constexpr Language kLanguages[] = {
    {"bg",     "bulgarian" },
    {"cs",     "czech"     },
    {"da",     "danish"    },
    {"de",     "german"    },
    {"el",     "greek"     },
    {"en",     "english"   },
    {"es",     "spanish"   },
    {"es-419", "latam"     },
    {"fi",     "finnish"   },
    {"fr",     "french"    },
    {"hu",     "hungarian" },
    {"id",     "indonesian"},
    {"it",     "italian"   },
    {"ja",     "japanese"  },
    {"ko",     "koreana"   },
    {"nl",     "dutch"     },
    {"no",     "norwegian" },
    {"pl",     "polish"    },
    {"pt",     "portuguese"},
    {"pt-br",  "brazilian" },
    {"ro",     "romanian"  },
    {"ru",     "russian"   },
    {"sv",     "swedish"   },
    {"th",     "thai"      },
    {"tr",     "turkish"   },
    {"uk",     "ukrainian" },
    {"vi",     "vietnamese"},
    {"zh-cn",  "schinese"  },
    {"zh-tw",  "tchinese"  },
};

inline bool LanguageEquals(std::string_view left, std::string_view right)
{
    if (left.size() != right.size())
        return false;
    for (std::size_t i = 0; i < left.size(); ++i)
    {
        char c = left[i];
        if (c >= 'A' && c <= 'Z')
            c += 'a' - 'A';
        if (c == '_')
            c = '-';
        if (c != right[i])
            return false;
    }
    return true;
}

inline const char* FindLanguageCode(std::string_view name)
{
    for (const auto& language : kLanguages)
        if (LanguageEquals(name, language.code) || LanguageEquals(name, language.engineName))
            return language.code;
    if (LanguageEquals(name, "schinese-pw"))
        return "zh-cn";
    if (LanguageEquals(name, "es-la"))
        return "es-419";
    return nullptr;
}

}  // namespace source2rust
