#include "rust_abi.hpp"

#ifdef REJECT_LOAD
constexpr char version[] = "bad";
#else
constexpr char version[] = "good";
#endif

static RSHostApi host;

static bool load(const RSHostApi* api, bool hot_reload)
{
    host = *api;
#ifdef REJECT_LOAD
    host.log(1, "rejected load");
    return false;
#else
    host.log(1, hot_reload ? "hot load" : "cold load");
    return true;
#endif
}

static void unload(bool hot_reload)
{
    host.log(1, hot_reload ? "hot unload" : "shutdown");
}

static void finalize()
{
    host.log(1, "finalize");
}

#ifdef _WIN32
#define EXPORT __declspec(dllexport)
#else
#define EXPORT __attribute__((visibility("default")))
#endif

extern "C" EXPORT const RSPluginApi* rs_get_plugin_api(uint32_t requested_version)
{
    static const RSPluginApi api{API_VERSION, sizeof(RSPluginApi), {"Fixture", version, nullptr, nullptr}, load, unload, finalize};
    return requested_version == API_VERSION ? &api : nullptr;
}
