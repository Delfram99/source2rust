#include "gamedata.hpp"

#include "../plugin.hpp"
#include "../core/gamedata.hpp"
#include "../core/utils/utils.hpp"
#include "source2rust_ffi.hpp"

#include <memory>
#include <unordered_map>

namespace source2rust
{
namespace
{
struct Entry
{
    size_t owner;
    std::unique_ptr<CGameData> data;
};

std::unordered_map<uint64_t, Entry> g_PluginGameData;
uint64_t g_NextGameDataHandle = 0;

CGameData* Get(uint64_t handle)
{
    const auto entry = g_PluginGameData.find(handle);
    return entry != g_PluginGameData.end() && entry->second.owner == s2r_plugin_get_active() ? entry->second.data.get() : nullptr;
}
}  // namespace

uint64_t GameDataLoad(const char* file, char* error, size_t maxlen)
{
    const auto owner = s2r_plugin_get_active();
    if (!s2r_plugin_can_register(owner))
    {
        utils::SetError(error, maxlen, "gamedata requires an active plugin");
        return 0;
    }
    try
    {
        const auto path = std::filesystem::path(g_SMAPI->GetBaseDir()) / "addons/source2rust/gamedata" / std::filesystem::u8path(file);
        auto data = std::make_unique<CGameData>();
        if (!data->LoadFile(g_SMAPI->GetBaseDir(), path, error, maxlen))
            return 0;
        const auto handle = ++g_NextGameDataHandle;
        g_PluginGameData.emplace(handle, Entry{owner, std::move(data)});
        return handle;
    }
    catch (const std::exception& exception)
    {
        utils::SetError(error, maxlen, exception.what());
        return 0;
    }
}

void GameDataClose(uint64_t handle)
{
    if (Get(handle))
        g_PluginGameData.erase(handle);
}

bool GameDataGetOffset(uint64_t handle, const char* name, int32_t* value)
{
    auto* data = Get(handle);
    return data && data->GetOffset(name, *value);
}

const char* GameDataGetSignature(uint64_t handle, const char* name)
{
    auto* data = Get(handle);
    return data ? data->GetSignature(name) : nullptr;
}

const char* GameDataGetLibrary(uint64_t handle, const char* name)
{
    auto* data = Get(handle);
    return data ? data->GetLibrary(name) : nullptr;
}

const char* GameDataGetKeyValue(uint64_t handle, const char* name)
{
    auto* data = Get(handle);
    return data ? data->GetKeyValue(name) : nullptr;
}

void* GameDataResolveSignature(uint64_t handle, const char* name, char* error, size_t maxlen)
{
    auto* data = Get(handle);
    if (!data)
    {
        utils::SetError(error, maxlen, "gamedata handle is closed or belongs to another plugin");
        return nullptr;
    }
    try
    {
        return data->ResolveSignature(name, error, maxlen);
    }
    catch (const std::exception& exception)
    {
        utils::SetError(error, maxlen, exception.what());
        return nullptr;
    }
}

void GameDataClearPlugin(size_t plugin)
{
    std::erase_if(g_PluginGameData,
                  [plugin](const auto& entry)
                  {
                      return entry.second.owner == plugin;
                  });
}
}  // namespace source2rust
