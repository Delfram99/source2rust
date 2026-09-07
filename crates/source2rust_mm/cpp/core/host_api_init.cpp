#include "../plugin.hpp"

#include "logger.hpp"
#include "../natives/players.hpp"
#include "../natives/schema.hpp"
#include "source2rust_ffi.hpp"

#include <cstring>

namespace source2rust
{

static bool RegisterListener(int32_t listenerId, const void* callback)
{
    return s2r_listener_register(listenerId, callback);
}

static bool UnregisterListener(int32_t listenerId, const void* callback)
{
    return s2r_listener_unregister(listenerId, callback);
}

static bool RegisterListenerWithPriority(int32_t listenerId, const void* callback, int32_t priority)
{
    return s2r_listener_register_with_priority(listenerId, callback, priority);
}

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
        {"S2RPlayerApi", &gPlugin.m_PlayerApi},
        {"S2RListenerApi", &gPlugin.m_ListenerApi},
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

    m_PlayerApi.get_player_controller_handle = &GetPlayerControllerHandle;

    m_ListenerApi.register_listener = &RegisterListener;
    m_ListenerApi.unregister_listener = &UnregisterListener;
    m_ListenerApi.register_listener_with_priority = &RegisterListenerWithPriority;

    m_schemaApi.schema_get_int = &SchemaGetInt;
    m_schemaApi.schema_get_float = &SchemaGetFloat;
    m_schemaApi.schema_get_bool = &SchemaGetBool;
    m_schemaApi.schema_set_int = &SchemaSetInt;
    m_schemaApi.schema_set_float = &SchemaSetFloat;
    m_schemaApi.schema_set_bool = &SchemaSetBool;
    m_schemaApi.schema_get_handle = &SchemaGetHandle;
    m_schemaApi.schema_set_handle = &SchemaSetHandle;
    m_schemaApi.schema_is_valid = &SchemaIsValid;
    m_schemaApi.schema_read = &SchemaRead;
    m_schemaApi.schema_write = &SchemaWrite;
    m_schemaApi.schema_read_string = &SchemaReadString;
    m_schemaApi.schema_write_string = &SchemaWriteString;
    m_schemaApi.schema_collection_count = &SchemaCollectionCount;
    m_schemaApi.schema_collection_edit = &SchemaCollectionEdit;
    m_schemaApi.schema_state_changed = &SchemaStateChanged;
    m_schemaApi.schema_get_offset = &SchemaGetOffset;
    m_schemaApi.schema_get_class_size = &SchemaGetClassSize;
    m_schemaApi.schema_get_field_size = &SchemaGetFieldSize;
    m_schemaApi.schema_class_exists = &SchemaClassExists;
    m_schemaApi.schema_has_field = &SchemaHasField;
    m_schemaApi.schema_is_networked = &SchemaIsNetworked;
}

}  // namespace source2rust
