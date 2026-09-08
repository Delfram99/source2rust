/**
 * =============================================================================
 * CS2Fixes
 * Copyright (C) 2023-2026 Source2ZE
 *
 * DynLibUtils
 * Copyright (C) 2023 komashchenko (Phoenix)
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

#include "module.hpp"

#include <khook.hpp>

#include <algorithm>
#include <cstdint>
#include <cstring>

#ifdef _WIN32
#include <Windows.h>
#include <Psapi.h>
#else
#include <dlfcn.h>
#include <link.h>
#endif

namespace source2rust::utils
{

CModule::CModule(const char* path)
{
#ifdef _WIN32
    const auto module = GetModuleHandleA(path);
    MODULEINFO info;
    if (!module || !GetModuleInformation(GetCurrentProcess(), module, &info, sizeof(info)))
        return;

    m_base = info.lpBaseOfDll;
    m_size = info.SizeOfImage;
#else
    auto* module = dlopen(path, RTLD_NOW | RTLD_NOLOAD);
    if (!module)
        return;

    link_map* map = nullptr;
    if (dlinfo(module, RTLD_DI_LINKMAP, &map) == 0)
    {
        const auto* header = reinterpret_cast<const ElfW(Ehdr)*>(map->l_addr);
        const auto* segments = reinterpret_cast<const ElfW(Phdr)*>(map->l_addr + header->e_phoff);
        for (unsigned i = 0; i < header->e_phnum; ++i)
        {
            const auto& segment = segments[i];
            if (segment.p_type == PT_LOAD && (segment.p_flags & PF_X))
            {
                m_base = reinterpret_cast<void*>(map->l_addr + segment.p_vaddr);
                m_size = segment.p_filesz;
                break;
            }
        }
    }
    dlclose(module);
#endif
}

void* CModule::FindSignature(const char* signature, SigError& error) const
{
    error = SIG_MODULE_NOT_FOUND;
    if (!m_base)
        return nullptr;

    error = SIG_NOT_FOUND;
    if (!signature || !*signature)
        return nullptr;

    const auto length = static_cast<std::size_t>(std::count(signature, signature + std::strlen(signature), ' ') + 1);
    if (m_size < length)
        return nullptr;

    const auto candidates = m_size - length + 1;
    auto* address = static_cast<uint8_t*>(KHook::LookupSignature(m_base, candidates, signature));
    if (!address)
        return nullptr;

    const auto next = static_cast<std::size_t>(address + 1 - static_cast<uint8_t*>(m_base));
    error = KHook::LookupSignature(address + 1, candidates - next, signature) ? SIG_FOUND_MULTIPLE : SIG_OK;
    return address;
}

}  // namespace source2rust::utils
