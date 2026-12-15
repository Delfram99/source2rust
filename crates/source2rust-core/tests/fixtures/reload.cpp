#include "rust_abi.hpp"

#ifdef NEWER_API
constexpr uint32_t apiVersion = API_VERSION + 1;
#else
constexpr uint32_t apiVersion = API_VERSION;
#endif

#if defined(PROBE_LOCAL_DEPENDENCY)
extern "C" const char* helper();
#elif defined(REJECT_LOAD)
constexpr char version[] = "bad";
#else
constexpr char version[] = "good";
#endif

static RSHostApi host;

static bool load(const RSHostApi* api, bool hot_reload)
{
    host = *api;
#ifdef PROBE_CONSOLE_API
    if (host.version != static_cast<int>(apiVersion) + 1)
        return false;

    const auto* console = static_cast<const RSConsoleApi*>(host.get_interface("RSConsoleApi", apiVersion));
    if (!console || !console->print_center_html_all)
        return false;

    console->print_center_html_all("old slot", 17);
#endif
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

#ifdef DEPENDS_ON_FIXTURE
constexpr char pluginName[] = "Module";

extern "C" EXPORT const char* rs_get_plugin_dependency(uintptr_t index)
{
    return index == 0 ? "Fixture" : nullptr;
}
#elif defined(SECOND_FIXTURE)
constexpr char pluginName[] = "Another";
#else
constexpr char pluginName[] = "Fixture";
#endif

extern "C" EXPORT const RSPluginApi* rs_plugin_entry()
{
#ifdef PROBE_LOCAL_DEPENDENCY
    const char* version = helper();
#endif
    static const RSPluginApi api{
        apiVersion, sizeof(RSPluginApi), {pluginName, version, nullptr, nullptr},
          load, unload, finalize
    };
    return &api;
}
