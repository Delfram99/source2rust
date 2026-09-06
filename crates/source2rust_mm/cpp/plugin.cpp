#include "plugin.hpp"

#include "core/logger.hpp"
#include "core/utils/utils.hpp"
#include "rust_abi_layout.inl"
#include "source2rust_ffi.hpp"
#include "interfaces/interfaces.h"
#include "entity2/entitysystem.h"

#include <cstdint>

// Adapted from CS2Fixes. Copyright (C) 2023-2026 Source2ZE.
// GPL-3.0-only; see LICENSE.
CGameEntitySystem* GameEntitySystem()
{
#ifdef _WIN32
    constexpr std::uintptr_t offset = 88;
#else
    constexpr std::uintptr_t offset = 80;
#endif
    return *reinterpret_cast<CGameEntitySystem**>(reinterpret_cast<std::uintptr_t>(g_pGameResourceServiceServer) + offset);
}

namespace source2rust
{

Source2RustPlugin gPlugin;

Source2RustPlugin::Source2RustPlugin()
{
    InitializeHostApi();
}

const void* Source2RustPlugin::GetInterface(const char*, int) noexcept
{
    return nullptr;
}

bool Source2RustPlugin::Load(PluginId id, ISmmAPI* ismm, char* error, size_t maxlen, bool /*late*/)
{
    PLUGIN_SAVEVARS();
    g_SMAPI->AddListener(this, this);
    logger::EnableConsoleColors();

    const std::uint64_t abi_fingerprint = (static_cast<std::uint64_t>(ABI_MAGIC) << 32u) | API_VERSION;
    if (s2r_abi_fingerprint() != abi_fingerprint)
    {
        utils::SetError(error, maxlen, "Source2Rust ABI mismatch");
        return false;
    }

    GET_V_IFACE_CURRENT(GetEngineFactory, g_pGameResourceServiceServer, IGameResourceService, GAMERESOURCESERVICESERVER_INTERFACE_VERSION);
    GET_V_IFACE_CURRENT(GetEngineFactory, g_pSchemaSystem, ISchemaSystem, SCHEMASYSTEM_INTERFACE_VERSION);

    if (!s2r_core_start(&m_hostApi))
    {
        s2r_core_stop();
        utils::SetError(error, maxlen, "Source2Rust Rust core failed to start");
        return false;
    }

    return true;
}

bool Source2RustPlugin::Unload(char* /*error*/, size_t /*max_length*/)
{
    s2r_core_stop();

    return true;
}

}  // namespace source2rust

PLUGIN_EXPOSE(Source2RustPlugin, source2rust::gPlugin);
