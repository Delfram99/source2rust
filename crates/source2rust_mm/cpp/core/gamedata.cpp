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
#include "utils/module.hpp"
#include "utils/utils.hpp"
#include "tier0/dbg.h"

#include <cctype>
#include <fstream>
#include <limits>
#include <sstream>

namespace source2rust
{
namespace
{

bool NormalizeSignature(std::string& pattern)
{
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

}  // namespace

CGameData g_GameData;

bool CGameData::Init(const char* gameDirectory, char* error, std::size_t maxlen)
{
    const auto path = std::filesystem::path(gameDirectory) / "addons/source2rust/gamedata/gamedata.jsonc";
    auto fail = [&](const std::string& message)
    {
        utils::SetError(error, maxlen, ("Source2Rust gamedata '" + path.string() + "': " + message).c_str());
        return false;
    };

    std::ifstream file(path);
    if (!file)
        return fail("could not open file");

    const auto data = nlohmann::json::parse(file, nullptr, false, true);
    if (data.is_discarded() || !data.is_object())
        return fail("expected a JSON object");

#ifdef _WIN32
    constexpr auto platform = "windows";
#else
    constexpr auto platform = "linux";
#endif

    CGameData gamedata;
    gamedata.m_GameDirectory = gameDirectory;
    for (const auto& [section, entries] : data.items())
    {
        if ((section != "Offsets" && section != "Signatures") || !entries.is_object())
            return fail("invalid section '" + section + "'");

        for (const auto& [name, entry] : entries.items())
        {
            if (!entry.is_object())
                return fail("entry '" + name + "' must be an object");
            const auto value = entry.find(platform);
            if (value == entry.end())
                continue;

            if (section == "Offsets")
            {
                if (!value->is_number_integer() || *value < 0 || *value > (std::numeric_limits<int>::max)())
                    return fail("offset '" + name + "' must be a non-negative int32 for " + platform);
                gamedata.m_Offsets.emplace(name, value->get<int>());
            }
            else
            {
                const auto library = entry.find("library");
                if (library == entry.end() || !library->is_string() || library->get_ref<const std::string&>().empty())
                    return fail("signature '" + name + "' requires a library");
                if (!value->is_string())
                    return fail("signature '" + name + "' must be a string for " + platform);

                auto pattern = value->get<std::string>();
                if (!NormalizeSignature(pattern))
                    return fail("signature '" + name + "' must contain hex bytes and ? wildcards");
                gamedata.m_Signatures.emplace(name, Signature{library->get<std::string>(), std::move(pattern)});
            }
        }
    }
    *this = std::move(gamedata);
    return true;
}

int CGameData::GetOffset(std::string_view name) const
{
    const auto found = m_Offsets.find(name);
    return found == m_Offsets.end() ? -1 : found->second;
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

void* CGameData::ResolveSignature(std::string_view name, char* error, std::size_t maxlen) const
{
    const auto found = m_Signatures.find(name);
    if (found == m_Signatures.end())
    {
        utils::SetError(error, maxlen, ("Source2Rust gamedata is missing signature '" + std::string(name) + "'").c_str());
        return nullptr;
    }

#ifdef _WIN32
    constexpr auto platformDirectory = "win64";
#else
    constexpr auto platformDirectory = "linuxsteamrt64";
#endif
    const auto& signature = found->second;
    const auto directory = signature.library == "server" || signature.library == "client" ? m_GameDirectory
                                                                                          : (m_GameDirectory / "..").lexically_normal();
    const auto library = signature.library == "engine" ? "engine2" : signature.library;
    auto path = directory / "bin" / platformDirectory / (MODULE_PREFIX + library + MODULE_EXT);
    const auto modulePath = path.make_preferred().string();
    const utils::CModule module(modulePath.c_str());
    utils::SigError status;
    void* address = module.FindSignature(signature.pattern.c_str(), status);
    if (status == utils::SIG_FOUND_MULTIPLE)
        Warning("[Source2Rust] Signature '%s' occurs multiple times in '%s'; using the first match\n", found->first.c_str(),
                modulePath.c_str());
    if (!address)
    {
        const auto message = status == utils::SIG_MODULE_NOT_FOUND
                                 ? "Source2Rust could not find loaded module '" + modulePath + "'"
                                 : "Source2Rust could not find signature '" + found->first + "' in '" + modulePath + "'";
        utils::SetError(error, maxlen, message.c_str());
    }
    return address;
}

}  // namespace source2rust
