#include "../plugin.hpp"

#include "logger.hpp"
#include "../natives/schema.hpp"

#include <cstring>

namespace source2rust
{

struct InterfaceEntry
{
    const char* name;
    const void* ptr;
};

const void* Source2RustPlugin::GetInterface(const char* name, int version) noexcept
{
    if (!name || version != static_cast<int>(API_VERSION))
        return nullptr;

    static const InterfaceEntry kInterfaces[] = {
        {"S2RSchemaApi", &gPlugin.m_schemaApi},
    };

    for (const auto& entry : kInterfaces)
        if (std::strcmp(name, entry.name) == 0)
            return entry.ptr;

    return nullptr;
}

void Source2RustPlugin::InitializeHostApi()
{
    m_hostApi.version = static_cast<int>(API_VERSION);
    m_hostApi.get_interface = &GetInterface;
    m_hostApi.log = &logger::Write;

    m_schemaApi.schema_get_int = &SchemaGetInt;
    m_schemaApi.schema_get_float = &SchemaGetFloat;
    m_schemaApi.schema_get_bool = &SchemaGetBool;
    m_schemaApi.schema_set_int = &SchemaSetInt;
    m_schemaApi.schema_set_float = &SchemaSetFloat;
    m_schemaApi.schema_set_bool = &SchemaSetBool;
}

}  // namespace source2rust
