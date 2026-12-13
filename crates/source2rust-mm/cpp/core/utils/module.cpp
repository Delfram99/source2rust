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
#include <charconv>
#include <cstdint>
#include <cstring>
#include <span>
#include <string>
#include <string_view>
#include <vector>

#ifdef _WIN32
#include <Windows.h>
#include <Psapi.h>
#else
#include <dlfcn.h>
#include <link.h>
#include <sys/uio.h>
#include <unistd.h>
#endif

namespace source2rust::utils
{

// A stale signature can resolve to an unreadable address. Copy through the OS
// so the caller can reject the binding before dereferencing an engine object.
bool CModule::TryRead(const void* address, void* destination, std::size_t size)
{
#ifdef _WIN32
    SIZE_T copied = 0;
    return ReadProcessMemory(GetCurrentProcess(), address, destination, size, &copied) && copied == size;
#else
    const iovec local{destination, size};
    const iovec remote{const_cast<void*>(address), size};
    const auto copied = process_vm_readv(getpid(), &local, 1, &remote, 1, 0);
    return copied >= 0 && static_cast<std::size_t>(copied) == size;
#endif
}

void* CModule::FindSymbol(const char* path, const char* name)
{
#ifdef _WIN32
    auto module = GetModuleHandleA(path);
    return module ? reinterpret_cast<void*>(GetProcAddress(module, name)) : nullptr;
#else
    void* module = dlopen(path, RTLD_NOW | RTLD_NOLOAD);
    if (!module)
        return nullptr;
    void* address = dlsym(module, name);
    dlclose(module);
    return address;
#endif
}

void* CModule::GetInterface(const char* path, const char* name)
{
    using Factory = void* (*) (const char*, int*);
#ifdef _WIN32
    auto module = GetModuleHandleA(path);
    if (!module)
        return nullptr;
    auto factory = reinterpret_cast<Factory>(GetProcAddress(module, "CreateInterface"));
    return factory ? factory(name, nullptr) : nullptr;
#else
    void* module = dlopen(path, RTLD_NOW | RTLD_NOLOAD);
    if (!module)
        return nullptr;
    auto factory = reinterpret_cast<Factory>(dlsym(module, "CreateInterface"));
    void* result = factory ? factory(name, nullptr) : nullptr;
    dlclose(module);
    return result;
#endif
}

std::string CModule::GetVirtualClassName(const void* table, std::ptrdiff_t& offsetToTop)
{
    // A readable object can still contain a stale vtable. Check each RTTI link
    // and bound the name read before constructing a string view.
    const auto address = reinterpret_cast<uintptr_t>(table);
    if (address < 2 * sizeof(void*) || address % alignof(void*) != 0)
        return {};

    uintptr_t nameAddress;
#ifdef _WIN32
    struct CompleteObjectLocator
    {
        uint32_t signature;
        uint32_t offset;
        uint32_t constructorOffset;
        uint32_t typeRva;
        uint32_t hierarchyRva;
        uint32_t selfRva;
    };

    uintptr_t location;
    CompleteObjectLocator locator;
    if (!TryRead(reinterpret_cast<const void*>(address - sizeof(void*)), &location, sizeof(location)) ||
        !TryRead(reinterpret_cast<const void*>(location), &locator, sizeof(locator)) || locator.signature != 1 || locator.constructorOffset != 0)
        return {};

    nameAddress = location - locator.selfRva + locator.typeRva + 2 * sizeof(void*);
#else
    struct
    {
        std::ptrdiff_t offset;
        uintptr_t typeInfo;
    } header;

    if (!TryRead(reinterpret_cast<const void*>(address - sizeof(header)), &header, sizeof(header)) || !header.typeInfo ||
        !TryRead(reinterpret_cast<const void*>(header.typeInfo + sizeof(void*)), &nameAddress, sizeof(nameAddress)))
        return {};
#endif

    char buffer[256];
    if (!TryRead(reinterpret_cast<const void*>(nameAddress), buffer, sizeof(buffer)))
        return {};

    const auto* end = static_cast<const char*>(std::memchr(buffer, '\0', sizeof(buffer)));
    if (!end)
        return {};

    std::string_view name(buffer, end - buffer);
#ifdef _WIN32
    if ((!name.starts_with(".?AV") && !name.starts_with(".?AU")) || !name.ends_with("@@"))
        return {};

    name.remove_prefix(4);
    name.remove_suffix(2);
    if (name.find('@') != std::string_view::npos)
        return {};

    offsetToTop = -static_cast<std::ptrdiff_t>(locator.offset);
#else
    size_t length = 0;
    const auto [start, error] = std::from_chars(name.data(), end, length);
    if (error != std::errc{} || length != static_cast<size_t>(end - start))
        return {};

    name = std::string_view(start, length);
    offsetToTop = header.offset;
#endif
    return std::string(name);
}

void* CModule::FindVirtualTable(const char* name) const
{
    return m_base ? FindVirtualTable(m_base, name) : nullptr;
}

void* CModule::FindVirtualTable(const void* address, const char* name)
{
    using Region = std::span<const uint8_t>;
    std::vector<Region> regions;
#ifdef _WIN32
    HMODULE module = nullptr;
    if (!GetModuleHandleExA(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, reinterpret_cast<LPCSTR>(address), &module))
        return nullptr;

    auto* base = reinterpret_cast<const uint8_t*>(module);
    auto* dos = reinterpret_cast<const IMAGE_DOS_HEADER*>(base);
    auto* nt = reinterpret_cast<const IMAGE_NT_HEADERS64*>(base + dos->e_lfanew);
    auto* sections = IMAGE_FIRST_SECTION(nt);
    for (unsigned i = 0; i < nt->FileHeader.NumberOfSections; ++i)
        if ((sections[i].Characteristics & IMAGE_SCN_MEM_READ) && !(sections[i].Characteristics & IMAGE_SCN_MEM_EXECUTE))
            regions.emplace_back(base + sections[i].VirtualAddress, sections[i].Misc.VirtualSize);
#else
    Dl_info info{};
    if (!dladdr(address, &info))
        return nullptr;

    auto* base = static_cast<const uint8_t*>(info.dli_fbase);
    auto* header = reinterpret_cast<const ElfW(Ehdr)*>(base);
    auto* segments = reinterpret_cast<const ElfW(Phdr)*>(base + header->e_phoff);
    for (unsigned i = 0; i < header->e_phnum; ++i)
        if (segments[i].p_type == PT_LOAD && (segments[i].p_flags & PF_R) && !(segments[i].p_flags & PF_X))
            regions.emplace_back(base + segments[i].p_vaddr, segments[i].p_memsz);
#endif

    auto find = [&](const void* bytes, std::size_t size) -> const uint8_t*
    {
        auto* pattern = static_cast<const uint8_t*>(bytes);
        for (const auto region : regions)
        {
            const auto found = std::search(region.begin(), region.end(), pattern, pattern + size);
            if (found != region.end())
                return &*found;
        }
        return nullptr;
    };

#ifdef _WIN32
    std::string decoratedName = std::string(".?AV") + name + "@@";
    auto* descriptor = find(decoratedName.c_str(), decoratedName.size() + 1);
    if (!descriptor)
    {
        decoratedName = std::string(".?AU") + name + "@@";
        descriptor = find(decoratedName.c_str(), decoratedName.size() + 1);
    }
    if (!descriptor)
        return nullptr;

    const auto typeRva = static_cast<uint32_t>(descriptor - base - 16);
    for (const auto region : regions)
    {
        for (std::size_t i = 0; i + 24 <= region.size(); i += 4)
        {
            uint32_t locator[6];
            std::memcpy(locator, region.data() + i, sizeof(locator));
            if (locator[0] != 1 || locator[1] != 0 || locator[3] != typeRva)
                continue;

            const auto* locatorAddress = region.data() + i;
            const auto* table = find(&locatorAddress, sizeof(locatorAddress));
            if (table)
                return const_cast<uint8_t*>(table + sizeof(void*));
        }
    }
#else
    const std::string decoratedName = std::to_string(std::strlen(name)) + name;
    const auto* typeName = find(decoratedName.c_str(), decoratedName.size() + 1);
    if (!typeName)
        return nullptr;

    const auto* namePointer = find(&typeName, sizeof(typeName));
    if (!namePointer)
        return nullptr;

    const auto* typeInfo = namePointer - sizeof(void*);
    for (const auto region : regions)
    {
        for (std::size_t i = sizeof(void*); i + 2 * sizeof(void*) <= region.size(); i += sizeof(void*))
        {
            const void* pointer;
            std::intptr_t offset;
            std::memcpy(&pointer, region.data() + i, sizeof(pointer));
            std::memcpy(&offset, region.data() + i - sizeof(offset), sizeof(offset));
            if (pointer == typeInfo && offset == 0)
                return const_cast<uint8_t*>(region.data() + i + sizeof(void*));
        }
    }
#endif
    return nullptr;
}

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
