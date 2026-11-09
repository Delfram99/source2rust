#include "native_functions.hpp"

#include "../core/native_functions.hpp"
#include "../core/utils/module.hpp"

namespace source2rust
{
namespace
{
void* FindVtable(const char* module, const char* name)
{
    if (!module || !*module || !name || !*name)
        return nullptr;
    return utils::CModule(module).FindVirtualTable(name);
}
}  // namespace

void InitializeNativeFunctionApi(S2RNativeFunctionApi& api)
{
    native_functions::Initialize();
    api.create = &native_functions::Create;
    api.create_virtual = &native_functions::CreateVirtual;
    api.close = &native_functions::Close;
    api.invoke = &native_functions::Invoke;
    api.hook = &native_functions::Hook;
    api.unhook = &native_functions::Unhook;
    api.clear_plugin = &native_functions::ClearPlugin;
    api.find_vtable = &FindVtable;
}
}  // namespace source2rust
