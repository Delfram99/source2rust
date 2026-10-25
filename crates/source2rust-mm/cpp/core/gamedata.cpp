/**
 * =============================================================================
 * CS2Fixes
 * Copyright (C) 2023-2026 Source2ZE
 * =============================================================================
 *
 * This program is free software; you can redistribute it and/or modify it under
 * the terms of the GNU General Public License, version 3.0, as published by the
 * Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
 * FOR A PARTICULAR PURPOSE.  See the GNU General Public License for more
 * details.
 *
 * You should have received a copy of the GNU General Public License along with
 * this program.  If not, see <http://www.gnu.org/licenses/>.
 */
// Modified for Source2Rust.

#include "gamedata.hpp"

#include <nlohmann/json.hpp>

#include "memory.hpp"
#include "logger.hpp"
#include "utils/module.hpp"
#include "utils/utils.hpp"
#include "rust_abi.hpp"

#include <algorithm>
#include <cctype>
#include <cerrno>
#include <cstdlib>
#include <fstream>
#include <limits>
#include <sstream>
#include <stdexcept>
#include <vector>

namespace source2rust
{
namespace
{

bool IsCString(const nlohmann::ordered_json& value)
{
    return value.is_string() && value.get_ref<const std::string&>().find('\0') == std::string::npos;
}

bool NormalizeSignature(std::string& pattern)
{
    if (pattern.starts_with('@'))
        return pattern.size() > 1 && pattern.find('\0') == std::string::npos;
    if (pattern.starts_with("\\x"))
    {
        std::string bytes;
        for (std::size_t i = 0; i < pattern.size(); i += 4)
        {
            if (i + 4 > pattern.size() || pattern.substr(i, 2) != "\\x")
                return false;
            const auto byte = pattern.substr(i + 2, 2);
            if (!bytes.empty())
                bytes += ' ';
            bytes += byte == "2A" || byte == "2a" ? "?" : byte;
        }
        pattern = std::move(bytes);
    }
    std::istringstream input(pattern);
    std::string normalized;
    std::string token;
    bool hasByte = false;
    while (input >> token)
    {
        if (token == "?" || token == "??")
            token = "?";
        else if (token.size() == 2 && std::isxdigit(static_cast<unsigned char>(token[0])) &&
                 std::isxdigit(static_cast<unsigned char>(token[1])))
            hasByte = true;
        else
            return false;

        if (!normalized.empty())
            normalized += ' ';
        normalized += token;
    }
    pattern = std::move(normalized);
    return hasByte;
}

// Gamedata values must stay strings: the engine's KeyValues loader converts
// numeric tokens, changing values such as "00042", "1.000" and signature "00".
class GameDataKeyValuesReader
{
public:
    explicit GameDataKeyValuesReader(std::string_view text) : m_Text(text)
    {
    }

    nlohmann::ordered_json Read()
    {
        const auto root = Next();
        if (root.kind != Kind::Text || Next().kind != Kind::Open)
            Fail("expected a named root followed by '{'");

        auto data = nlohmann::ordered_json::object();
        std::vector<nlohmann::ordered_json*> sections{&data};
        while (!sections.empty())
        {
            auto key = Next();
            if (key.kind == Kind::Close)
            {
                sections.pop_back();
                continue;
            }
            if (key.kind != Kind::Text)
                Fail("expected a key or '}'");
            auto value = Next();
            if (value.kind != Kind::Open && value.kind != Kind::Text)
                Fail("expected a value or '{' after key '" + key.text + "'");
            auto& field = (*sections.back())[key.text];
            if (value.kind == Kind::Open)
            {
                field = nlohmann::ordered_json::object();
                sections.push_back(&field);
            }
            else
                field = std::move(value.text);
        }
        if (Next().kind != Kind::End)
            Fail("expected a single root; file directives are not supported");
        return root.text == "Games" ? nlohmann::ordered_json{{"Games", std::move(data)}} : std::move(data);
    }

private:
    enum class Kind
    {
        Text,
        Open,
        Close,
        End
    };

    struct Token
    {
        Kind kind;
        std::string text;
    };

    [[noreturn]] void Fail(const std::string& message) const
    {
        const auto line = 1 + std::count(m_Text.begin(), m_Text.begin() + m_Position, '\n');
        throw std::runtime_error("KeyValues line " + std::to_string(line) + ": " + message);
    }

    Token Next()
    {
        while (m_Position < m_Text.size())
        {
            if (std::isspace(static_cast<unsigned char>(m_Text[m_Position])))
                ++m_Position;
            else if (m_Text.substr(m_Position, 2) == "//")
            {
                const auto end = m_Text.find('\n', m_Position);
                m_Position = end == std::string_view::npos ? m_Text.size() : end;
            }
            else if (m_Text.substr(m_Position, 2) == "/*")
            {
                const auto end = m_Text.find("*/", m_Position + 2);
                if (end == std::string_view::npos)
                    Fail("unterminated comment");
                m_Position = end + 2;
            }
            else
                break;
        }
        if (m_Position == m_Text.size())
            return {Kind::End, {}};
        const char first = m_Text[m_Position++];
        if (first == '{')
            return {Kind::Open, {}};
        if (first == '}')
            return {Kind::Close, {}};
        if (first != '"')
        {
            const auto start = m_Position - 1;
            while (m_Position < m_Text.size() && !std::isspace(static_cast<unsigned char>(m_Text[m_Position])) &&
                   m_Text[m_Position] != '{' && m_Text[m_Position] != '}' && m_Text[m_Position] != '"' &&
                   m_Text.substr(m_Position, 2) != "//" && m_Text.substr(m_Position, 2) != "/*")
                ++m_Position;
            return {Kind::Text, std::string(m_Text.substr(start, m_Position - start))};
        }
        std::string value;
        while (m_Position < m_Text.size())
        {
            const char ch = m_Text[m_Position++];
            if (ch == '"')
                return {Kind::Text, std::move(value)};
            if (ch == '\\' && m_Position < m_Text.size())
            {
                const char escaped = m_Text[m_Position];
                switch (escaped)
                {
                    case 'n':
                        value += '\n';
                        ++m_Position;
                        continue;
                    case 'r':
                        value += '\r';
                        ++m_Position;
                        continue;
                    case 't':
                        value += '\t';
                        ++m_Position;
                        continue;
                    case '"':
                    case '\\':
                        value += escaped;
                        ++m_Position;
                        continue;
                    default:
                        break;  // Keep unknown escapes, including signature bytes such as \x48.
                }
            }
            value += ch;
        }
        Fail("unterminated string");
    }

    std::string_view m_Text;
    size_t m_Position = 0;
};

}  // namespace

CGameData g_GameData;

bool CGameData::Init(const char* gameDirectory, char* error, std::size_t maxlen)
{
    const auto path = std::filesystem::path(gameDirectory) / "addons/source2rust/gamedata/gamedata.jsonc";
    return LoadFile(gameDirectory, path, error, maxlen);
}

bool CGameData::LoadFile(const char* gameDirectory, const std::filesystem::path& path, char* error, std::size_t maxlen)
{
    auto fail = [&](const std::string& message)
    {
        utils::SetError(error, maxlen, ("Source2Rust gamedata '" + path.string() + "': " + message).c_str());
        return false;
    };

    std::ifstream file(path, std::ios::binary);
    if (!file)
        return fail("could not open file");

    auto data = nlohmann::ordered_json::object();
    const bool keyValues = path.extension() == ".kv";
    if (keyValues)
    {
        const std::string text((std::istreambuf_iterator<char>(file)), std::istreambuf_iterator<char>());
        if (text.find('\0') != std::string::npos)
            return fail("KeyValues document contains a NUL byte");
        std::string_view input(text);
        if (input.starts_with("\xef\xbb\xbf"))
            input.remove_prefix(3);
        try
        {
            data = GameDataKeyValuesReader(input).Read();
        }
        catch (const std::runtime_error& exception)
        {
            return fail(exception.what());
        }
    }
    else if (path.extension() == ".jsonc" || path.extension() == ".json")
        data = nlohmann::ordered_json::parse(file, nullptr, false, true);
    else
        return fail("supported gamedata extensions are .jsonc, .json and .kv");
    if (file.bad())
        return fail("could not read file");
    if (data.is_discarded() || !data.is_object())
        return fail("expected a JSON object");

    // Matching SourceMod game sections apply in file order.
    std::vector<const nlohmann::ordered_json*> sections;
    if (const auto games = data.find("Games"); games != data.end())
    {
        if (!games->is_object())
            return fail("Games must be an object");
        for (const auto& [name, entry] : games->items())
            if (name == "*" || name == "#default" || name == "csgo")
            {
                if (!entry.is_object())
                    return fail("Games/" + name + " must be an object");
                sections.push_back(&entry);
            }
        if (sections.empty())
            return fail("Games has no *, #default or csgo section");
    }
    else
        sections.push_back(&data);

#ifdef _WIN32
    constexpr auto platform = "windows";
#else
    constexpr auto platform = "linux";
#endif
    const std::string platform64 = std::string(platform) + "64";

    CGameData gamedata;
    gamedata.m_GameDirectory = gameDirectory;
    for (const auto* selected : sections)
        for (const auto& [section, entries] : selected->items())
        {
            if ((section != "Offsets" && section != "Signatures" && section != "Keys") || !entries.is_object())
                return fail("invalid section '" + section + "'");

            for (const auto& [name, entry] : entries.items())
            {
                if (name.find('\0') != std::string::npos)
                    return fail("entry names must not contain NUL bytes");
                if (section == "Keys" && entry.is_string())
                {
                    if (!IsCString(entry))
                        return fail("key '" + name + "' must not contain NUL bytes");
                    gamedata.m_Keys.insert_or_assign(name, entry.get<std::string>());
                    continue;
                }
                if (!entry.is_object())
                    return fail("entry '" + name + "' must be an object");
                auto value = entry.find(platform64);
                if (value == entry.end())
                    value = entry.find(platform);
                if (value == entry.end())
                    continue;

                if (section == "Keys")
                {
                    if (!IsCString(*value))
                        return fail("key '" + name + "' must be a string without NUL bytes for " + platform);
                    gamedata.m_Keys.insert_or_assign(name, value->get<std::string>());
                }
                else if (section == "Offsets")
                {
                    if (keyValues && value->is_string())
                    {
                        const auto& text = value->get_ref<const std::string&>();
                        char* end;
                        errno = 0;
                        const auto offset = std::strtoll(text.c_str(), &end, 0);
                        if (text.empty() || end != text.c_str() + text.size() || errno == ERANGE ||
                            offset < (std::numeric_limits<int>::min)() || offset > (std::numeric_limits<int>::max)())
                            return fail("offset '" + name + "' must be an int32");
                        gamedata.m_Offsets.insert_or_assign(name, static_cast<int>(offset));
                        continue;
                    }
                    if (!value->is_number_integer())
                        return fail("offset '" + name + "' must be an int32 for " + platform);
                    if (value->is_number_unsigned())
                    {
                        if (value->get<uint64_t>() > static_cast<uint64_t>((std::numeric_limits<int>::max)()))
                            return fail("offset '" + name + "' is outside the int32 range");
                    }
                    else if (const auto offset = value->get<int64_t>();
                             offset < (std::numeric_limits<int>::min)() || offset > (std::numeric_limits<int>::max)())
                        return fail("offset '" + name + "' is outside the int32 range");
                    gamedata.m_Offsets.insert_or_assign(name, value->get<int>());
                }
                else
                {
                    const auto library = entry.find("library");
                    if (library != entry.end() && (!IsCString(*library) || library->get_ref<const std::string&>().empty()))
                        return fail("signature '" + name + "' requires a non-empty library name without NUL bytes");
                    if (!value->is_string())
                        return fail("signature '" + name + "' must be a string for " + platform);

                    auto pattern = value->get<std::string>();
                    if (!NormalizeSignature(pattern))
                        return fail("signature '" + name + "' must contain hex bytes and ? wildcards, or an @symbol");
                    gamedata.m_Signatures.insert_or_assign(
                        name, Signature{library == entry.end() ? "server" : library->get<std::string>(), std::move(pattern)});
                }
            }
        }
    *this = std::move(gamedata);
    return true;
}

int CGameData::GetOffset(std::string_view name) const
{
    int value = -1;
    GetOffset(name, value);
    return value;
}

bool CGameData::GetOffset(std::string_view name, int& value) const
{
    const auto found = m_Offsets.find(name);
    if (found == m_Offsets.end())
        return false;
    value = found->second;
    return true;
}

const char* CGameData::GetSignature(std::string_view name) const
{
    const auto found = m_Signatures.find(name);
    return found == m_Signatures.end() ? nullptr : found->second.pattern.c_str();
}

const char* CGameData::GetLibrary(std::string_view name) const
{
    const auto found = m_Signatures.find(name);
    return found == m_Signatures.end() ? nullptr : found->second.library.c_str();
}

const char* CGameData::GetKeyValue(std::string_view name) const
{
    const auto found = m_Keys.find(name);
    return found == m_Keys.end() ? nullptr : found->second.c_str();
}

void* CGameData::ResolveSignature(std::string_view name, char* error, std::size_t maxlen) const
{
    const auto found = m_Signatures.find(name);
    if (found == m_Signatures.end())
    {
        utils::SetError(error, maxlen, ("Source2Rust gamedata is missing signature '" + std::string(name) + "'").c_str());
        return nullptr;
    }

    const auto& signature = found->second;
    if (signature.address)
        return signature.address;
    const auto directory = signature.library == "server" || signature.library == "client" ? m_GameDirectory
                                                                                          : (m_GameDirectory / "..").lexically_normal();
    const auto library = signature.library == "engine" ? "engine2" : signature.library;
    auto path = directory / MODULE_DIR / (MODULE_PREFIX + library + MODULE_EXT);
    const auto modulePath = path.make_preferred().string();
    utils::SigError status = utils::SIG_NOT_FOUND;
    void* address = signature.pattern.starts_with('@')
                        ? utils::CModule::FindSymbol(modulePath.c_str(), signature.pattern.c_str() + 1)
                        : utils::CModule(modulePath.c_str()).FindSignature(signature.pattern.c_str(), status);
    if (status == utils::SIG_FOUND_MULTIPLE)
        logger::Write(LOG_WARN,
                      ("Signature '" + found->first + "' occurs multiple times in '" + modulePath + "'; using the first match").c_str());
    if (!address)
    {
        const auto message = status == utils::SIG_MODULE_NOT_FOUND
                                 ? "Source2Rust could not find loaded module '" + modulePath + "'"
                                 : "Source2Rust could not find signature '" + found->first + "' in '" + modulePath + "'";
        utils::SetError(error, maxlen, message.c_str());
    }
    signature.address = address;
    return address;
}

}  // namespace source2rust
