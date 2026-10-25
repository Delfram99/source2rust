#include "bridge.hpp"
#include "adapters.hpp"
#include "core/convars.hpp"
#include <interfaces/interfaces.h>

namespace source2rust::sdk_adapters
{
uintptr_t ICvar_InstallGlobalChangeCallback(ICvar* self, ConVarChangeCallback callback, void* data, CallbackDrop release)
{
    return self && self == g_pCVar ? g_ConVars.HookGlobal(callback, data, release) : 0;
}

bool ICvar_RemoveGlobalChangeCallback(ICvar* self, uintptr_t token)
{
    return self && self == g_pCVar && g_ConVars.Unhook(token);
}
}

namespace source2rust::raw_sdk
{
thread_local unsigned call_depth = 0;
}

#ifdef _WIN32
#include "generated/windows.inc"
#else
#include "generated/linux.inc"
#endif
