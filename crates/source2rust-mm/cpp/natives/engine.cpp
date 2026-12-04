#include "engine.hpp"
#include "sdk_abi.hpp"
#include "source2rust_ffi.hpp"

#include "../plugin.hpp"
#include "../core/engine.hpp"
#include "../core/dispatch.hpp"
#include "../core/extensions.hpp"
#include "../core/core_config.hpp"
#include "../core/memory.hpp"
#include "../core/sdk/schema_access.hpp"
#include "../core/sdk/vscript.hpp"
#include "../core/utils/module.hpp"
#include <engine2/iengineservicemgr.h>
#include <entity2/entityinstance.h>
#include <interfaces/interfaces.h>
#include <networksystem/inetworksystem.h>
#include <charconv>
#include <cstring>
#include <filesystem/ifilesystem.h>
#include <filesystem>
#include <string>
#include <string_view>

namespace source2rust
{
namespace
{
void InvokePlugin(uintptr_t owner, void (*callback)(void*), void* data)
{
    extensions::CallScope call;
    ActivePluginScope active(owner);
    callback(data);
}

void* GetGlobal(const char* name)
{
    if (!name)
        return nullptr;
    if (std::strcmp(name, "KHook::IKHook/" RS_KHOOK_ABI) == 0)
        return KHook::__exported__khook;
    if (std::strcmp(name, "RSNativePluginContextApi") == 0)
    {
        static RSNativePluginContextApi api{&rs_plugin_get_active, &rs_plugin_can_register, &InvokePlugin};
        return &api;
    }
#define RS_GLOBAL(variable)                \
    if (std::strcmp(name, #variable) == 0) \
    return variable
    RS_GLOBAL(g_pCVar);
    RS_GLOBAL(g_pSchemaSystem);
    RS_GLOBAL(g_pEngineServer);
    RS_GLOBAL(g_pNetworkServerService);
    RS_GLOBAL(g_pNetworkMessages);
    RS_GLOBAL(g_pNetworkSystem);
    RS_GLOBAL(g_pFullFileSystem);
    RS_GLOBAL(g_pResourceSystem);
    RS_GLOBAL(g_pGameResourceServiceServer);
    RS_GLOBAL(g_pSource2Server);
    RS_GLOBAL(g_pSource2GameClients);
    RS_GLOBAL(g_pSource2GameEntities);
    RS_GLOBAL(g_pEngineServiceMgr);
#undef RS_GLOBAL
    return nullptr;
}
}  // namespace

const RSNativeEngineApi* NativeEngineApi() noexcept
{
    static const RSNativeEngineApi api{RS_SDK_ABI, &GetGlobal};
    return &api;
}

const char* GetServerLanguage()
{
    return g_CoreConfig.ServerLanguage();
}

bool GetFollowCS2Guidelines()
{
    return g_CoreConfig.FollowCS2ServerGuidelines();
}

const char* GetCurrentMap()
{
    auto* globals = g_pEngineServer->GetServerGlobals();
    return globals ? globals->mapname.ToCStr() : "";
}

uint64_t CurrentMapWorkshopId()
{
    // The game loop has mounted its addons before OnMapStart, including on changelevel.
    // The network server fills its connection reply's addon string later during signon.
    if (!g_pEngineServiceMgr->GetAddonCount())
        return 0;
    const char* primary = g_pEngineServiceMgr->GetAddon(0);
    if (!primary || !*primary)
        return 0;
    const std::string_view addon(primary);
    uint64_t id = 0;
    const auto [end, error] = std::from_chars(addon.data(), addon.data() + addon.size(), id);
    return error == std::errc{} && end == addon.data() + addon.size() ? id : 0;
}

bool ReloadCurrentMap()
{
    auto* map = GetCurrentMap();
    if (!map || !*map)
        return false;
    if (const auto id = CurrentMapWorkshopId())
    {
        const auto item = std::to_string(id);
        if (!g_pFullFileSystem->IsDirectory(item.c_str(), "OFFICIAL_ADDONS"))
        {
            ServerCommand(("host_workshop_map " + item).c_str());
            return true;
        }
    }
    constexpr char allowed[] = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789/_-";
    if (map[std::strspn(map, allowed)] != '\0')
        return false;
    g_pEngineServer->ChangeLevel(map, nullptr);
    return true;
}

bool IsMapValid(const char* map)
{
    return map && *map && g_pEngineServer->IsMapValid(map) != 0;
}

float GetGameTime()
{
    auto* globals = g_pEngineServer->GetServerGlobals();
    return globals ? globals->curtime : 0;
}

int32_t GetGameTickCount()
{
    auto* globals = g_pEngineServer->GetServerGlobals();
    return globals ? globals->tickcount : 0;
}

float GetGameFrameTime()
{
    auto* globals = g_pEngineServer->GetServerGlobals();
    return globals ? globals->frametime : 0;
}

int32_t GetMaxClients()
{
    auto* globals = g_pEngineServer->GetServerGlobals();
    return globals ? globals->maxClients : 0;
}

double GetEngineTime()
{
    return Plat_FloatTime();
}

const char* GetGameDirectory()
{
    return g_SMAPI->GetBaseDir();
}

bool IsServerPaused()
{
    return g_pEngineServer->IsPaused();
}

bool PrecacheResource(const char* resource)
{
    const auto owner = rs_plugin_get_active();
    return rs_plugin_can_register(owner) && engine::PrecacheResource(resource, owner);
}

void ClearPluginResources(uintptr_t owner)
{
    engine::ClearPluginResources(owner);
}

bool IsResourcePrecached(const char* resource)
{
    return engine::IsResourcePrecached(resource);
}

// Adapted from CounterStrikeSharp. GPL-3.0-or-later; see THIRD_PARTY_NOTICES.md.
void ServerCommand(const char* command)
{
    if (!command || !*command)
        return;
    std::string text(command);
    if (text.back() != '\n')
        text.push_back('\n');
    g_pEngineServer->ServerCommand(text.c_str());
}

int32_t GetGameRulesProxy()
{
    return engine::GameRulesProxy();
}

int32_t GetGameRules()
{
    const auto rules = engine::GameRulesObject();
    return schema_access::IsValid(&rules, "CCSGameRules") ? rules.entity_handle : INVALID_EHANDLE_INDEX;
}

int32_t GetGameTeamManager(int32_t team)
{
    return engine::TeamManager(team);
}

bool GetGameTeamScore(int32_t team, int32_t* score)
{
    const RSSchemaObject object{engine::TeamManager(team), nullptr, 0};
    return schema_access::Read(&object, "CTeam", "m_iScore", SCHEMA_BUILTIN_TYPE_INT32, sizeof(*score), score);
}

bool GetGamePlayerCount(int32_t team, int32_t* count)
{
    if (!count)
        return false;
    const RSSchemaField path[]{
        {"CTeam", "m_aPlayerControllers", -1}
    };
    const RSSchemaObject object{engine::TeamManager(team), path, 1};
    uint32_t size = 0;
    if (!schema_access::CollectionCount(&object, &size))
        return false;
    *count = static_cast<int32_t>(size);
    return true;
}

bool GetGameTotalRoundsPlayed(int32_t* rounds)
{
    auto rules = engine::GameRulesObject();
    return schema_access::Read(&rules, "CCSGameRules", "m_totalRoundsPlayed", SCHEMA_BUILTIN_TYPE_INT32, sizeof(*rounds), rounds);
}

bool TerminateRound(float delay, int32_t reason)
{
    return engine::TerminateRound(delay, reason);
}

bool EmitSound(const RSSchemaObject* object, const char* soundName, int32_t pitch, float volume, float delay)
{
    if (!soundName || !*soundName)
        return false;
    auto* entity = static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, "CBaseEntity"));
    if (!entity)
        return false;
    vscript::EmitSoundParams(entity, soundName, pitch, volume, delay);
    return true;
}

bool DispatchParticle(const RSSchemaObject* object, const char* name, int32_t attachment, int8_t attachmentPoint, const char* attachmentName, uint64_t recipients)
{
    auto* entity = static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, "CBaseEntity"));
    if (!entity || !name || !*name || !attachmentName)
        return false;
    engine::DispatchParticle(entity, name, attachment, attachmentPoint, attachmentName, recipients);
    return true;
}

bool StopSound(const RSSchemaObject* object, const char* soundName)
{
    if (!soundName || !*soundName)
        return false;
    auto* entity = static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(object, "CBaseEntity"));
    if (!entity)
        return false;
    vscript::StopSound(entity, soundName);
    return true;
}

bool EmitSoundToClient(int32_t slot, const char* soundName, float volume, int32_t flags, int32_t pitch, float x, float y, float z, float soundTime)
{
    return engine::EmitSoundToClient(slot, soundName, volume, flags, pitch, x, y, z, soundTime);
}

const char* GetPublicAddress(bool onlyBase)
{
    static char text[64];
    g_pNetworkSystem->GetPublicAdr().ToString(text, sizeof(text), onlyBase);
    return text;
}

const char* GetLocalAddress(bool onlyBase)
{
    static char text[64];
    g_pNetworkSystem->GetLocalAdr().ToString(text, sizeof(text), onlyBase);
    return text;
}

RSCreateInterfaceFn GetInterfaceFactory(const char* moduleName, bool synthetic)
{
    if (!moduleName || !*moduleName)
        return nullptr;
    const std::string_view name(moduleName);
    if (name == "server")
        return g_SMAPI->GetServerFactory(synthetic);
    if (name == "engine" || name == "engine2")
        return g_SMAPI->GetEngineFactory(synthetic);
    if (name == "filesystem")
        return g_SMAPI->GetFileSystemFactory(synthetic);
    if (name == "physics")
        return g_SMAPI->GetPhysicsFactory(synthetic);
    try
    {
        const auto gameDirectory = std::filesystem::path(g_SMAPI->GetBaseDir());
        const auto directory = name == "client" ? gameDirectory : (gameDirectory / "..").lexically_normal();
        const auto path = (directory / MODULE_DIR / (MODULE_PREFIX + std::string(name) + MODULE_EXT)).make_preferred().string();
        return reinterpret_cast<RSCreateInterfaceFn>(utils::CModule::FindSymbol(path.c_str(), "CreateInterface"));
    }
    catch (...)
    {
        return nullptr;
    }
}

void* MatchInterface(RSCreateInterfaceFn factory, const char* name, int32_t minimum)
{
    if (!factory || !name || !*name || minimum < -1 || minimum > 999)
        return nullptr;
    const auto length = std::strlen(name);
    if (length > 252 || std::strspn(name, "0123456789") == length)
        return nullptr;
    for (size_t i = 0; i < length; ++i)
        if (static_cast<unsigned char>(name[i]) > 0x7f)
            return nullptr;
    return g_SMAPI->VInterfaceMatch(factory, name, minimum);
}

void* QueryInterface(const char* moduleName, const char* interfaceName)
{
    if (!interfaceName || !*interfaceName)
        return nullptr;
    auto factory = GetInterfaceFactory(moduleName, true);
    return factory ? factory(interfaceName, nullptr) : nullptr;
}

double GetTickInterval()
{
    return 1.0 / 64.0;
}

bool IsDedicatedServer()
{
    return g_pEngineServer->IsDedicatedServer();
}
}  // namespace source2rust
