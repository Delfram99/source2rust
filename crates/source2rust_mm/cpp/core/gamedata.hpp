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

#pragma once

#include <cstddef>
#include <filesystem>
#include <map>
#include <string>
#include <string_view>

namespace source2rust
{

class CGameData
{
public:
    bool Init(const char* gameDirectory, char* error, std::size_t maxlen);
    bool LoadFile(const char* gameDirectory, const std::filesystem::path& path, char* error, std::size_t maxlen);
    int GetOffset(std::string_view name) const;
    bool GetOffset(std::string_view name, int& value) const;
    const char* GetSignature(std::string_view name) const;
    const char* GetLibrary(std::string_view name) const;
    const char* GetKeyValue(std::string_view name) const;
    void* ResolveSignature(std::string_view name, char* error, std::size_t maxlen) const;

private:
    struct Signature
    {
        std::string library;
        std::string pattern;
        mutable void* address = nullptr;
    };

    std::filesystem::path m_GameDirectory;
    std::map<std::string, int, std::less<>> m_Offsets;
    std::map<std::string, Signature, std::less<>> m_Signatures;
    std::map<std::string, std::string, std::less<>> m_Keys;
};

extern CGameData g_GameData;

}  // namespace source2rust
