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
#include <string>

namespace source2rust::utils
{

enum SigError
{
    SIG_OK,
    SIG_NOT_FOUND,
    SIG_FOUND_MULTIPLE,
    SIG_MODULE_NOT_FOUND,
};

class CModule
{
public:
    explicit CModule(const char* path);
    void* FindSignature(const char* signature, SigError& error) const;
    void* FindVirtualTable(const char* name) const;
    static void* GetInterface(const char* path, const char* name);
    static void* FindSymbol(const char* path, const char* name);
    static bool TryRead(const void* address, void* destination, std::size_t size);
    static void* FindVirtualTable(const void* address, const char* name);
    static std::string GetVirtualClassName(const void* table, std::ptrdiff_t& offsetToTop);

private:
    void* m_base = nullptr;
    std::size_t m_size = 0;
};

}  // namespace source2rust::utils
